// El diario de sesión: todo lo que pasa en una partida abierta, para estudiar después cómo ha ido o para
// repetir un fallo (plan 7.6.8, canon K111).
//
// Una sesión va desde que se abre la partida hasta que se cierra, o hasta que se pasa media hora sin
// hacer nada. La de ahora está siempre en memoria. Las de antes solo se guardan si se activa en Ajustes,
// porque llevan todo, también lo tecleado: no salen de este equipo.
//
// Los datos de uso, si alguien los comparte, no salen de aquí tal cual: los saca `datos-uso/proyeccion.ts`.
import { bajo, pedir, transaccion } from '#lib/base.ts';
import { cambiarSeccion, seccion } from '#lib/estado/documento.ts';
import type { Accion, Motor, Resultado } from '#lib/nucleo/motor.ts';
import { minutosAhora } from '#lib/nucleo/reloj.ts';
import { comienzo, deAccion, fotografiar, type Apunte, type Entrada } from './apuntes.ts';

const ENTRE_GUARDADOS = 5000;
const SIN_ACTIVIDAD = 30 * 60_000;
/** Las sesiones que se conservan de cada partida. */
const SESIONES = 10;
const DIARIO = 'diario/';

/** Con qué se jugó. */
export interface Equipo {
	plataforma: 'web' | 'escritorio';
	/** La versión del juego. */
	juego: string;
	/** La del contenido: el principio de la huella de su índice. */
	contenido: string;
}

export interface Sesion extends Equipo {
	/** Con su hora: `2027-05-10T18:03:00.000Z`. */
	empieza: string;
	/** La partida al empezar. Con ella y las acciones se puede repetir la sesión entera. */
	partida: string;
	entradas: Entrada[];
}

/** Quien quiere enterarse de lo que se apunta: los datos de uso, si se comparten. */
export interface Oyente {
	/** Empieza una sesión: su primera entrada llega enseguida. */
	empieza(sesion: Sesion): void;
	apunta(entrada: Entrada): void;
	termina(): void;
}

/** Lo que hace falta del motor: así las pruebas pueden poner otro. */
type MotorDelDiario = Pick<Motor, 'id' | 'vista' | 'expediente' | 'exportar'>;

export class Diario {
	/** La sesión de ahora. */
	sesion: Sesion;
	readonly #motor: MotorDelDiario;
	readonly #equipo: Equipo;
	readonly #ahora: () => number;
	#oyente: Oyente | undefined;
	#desde = 0;
	#ultima = 0;
	#reloj: ReturnType<typeof setTimeout> | undefined;
	/** Cómo se cierra cada cosa que se está mirando (ver `mirar`). */
	readonly #mirando = new Set<() => void>();
	#cerrado = false;

	constructor(motor: MotorDelDiario, equipo: Equipo, ahora: () => number = Date.now) {
		this.#motor = motor;
		this.#equipo = equipo;
		this.#ahora = ahora;
		this.sesion = this.#empezar();
	}

	get partida(): string {
		return this.#motor.id;
	}

	/** Uno como mucho. Se entera de la sesión de ahora desde el principio de una nueva. */
	escuchar(oyente: Oyente | undefined): void {
		this.#oyente?.termina();
		this.#oyente = oyente;
		if (oyente) this.otraSesion();
	}

	/**
	 * Antes de cada acción: si hace media hora que no se hacía nada, empieza otra sesión. Tiene que ser
	 * antes para que la nueva se apunte con la partida como estaba.
	 */
	seguir(): void {
		if (this.#ahora() - this.#ultima > SIN_ACTIVIDAD) this.otraSesion();
	}

	/** Lo que solo sabe la interfaz: una lámina cerrada, un error enseñado, el plan leído... */
	apuntar(apunte: Apunte): void {
		this.seguir();
		this.#anotar(apunte);
	}

	/**
	 * Algo que se empieza a mirar: una lámina, el resultado de una rueda, el plan... Se apunta una sola vez, al llamar
	 * a lo que devuelve. Si antes se contesta a la rueda o se cierra la partida, se apunta en ese momento: así, la lámina
	 * que se miró para pensar va delante de su respuesta. `alCerrar` puede decir que no hay nada que apuntar.
	 */
	mirar(alCerrar: () => Apunte | undefined): () => void {
		const cerrar = () => {
			if (!this.#mirando.delete(cerrar)) return;
			const apunte = alCerrar();
			if (apunte) this.apuntar(apunte);
		};
		this.#mirando.add(cerrar);
		return cerrar;
	}

	/** Una acción que ha salido bien. Devuelve el mismo resultado, para poder encadenarla. */
	hecha(accion: Accion, minuto: number, resultado: Resultado): Resultado {
		if (accion.tipo === 'Responder' || accion.tipo === 'NoLoSe') this.#dejarDeMirar();
		this.#anotar(deAccion(accion, minuto, resultado));
		return resultado;
	}

	/** Una que el motor no ha querido hacer. */
	rechazada(accion: Accion, minuto: number, error: unknown): void {
		const motivo = error instanceof Error ? error.message : String(error);
		this.#anotar({ que: 'rechazo', accion, minuto, motivo });
	}

	/** Cierra la sesión de ahora y empieza otra. */
	otraSesion(): void {
		this.#terminar();
		this.sesion = this.#empezar();
	}

	/** Al cerrar la partida. */
	async cerrar(): Promise<void> {
		this.#dejarDeMirar();
		this.#terminar();
		this.#oyente = undefined;
		// Lo que avise tarde ya no se apunta: guardarlo devolvería el diario de una partida que puede haberse borrado.
		this.#cerrado = true;
		await this.guardar().catch(() => {});
	}

	/** Guarda la sesión de ahora, si está activado. Lo hace solo cada pocos segundos. */
	async guardar(): Promise<void> {
		clearTimeout(this.#reloj);
		this.#reloj = undefined;
		if (seGuarda(this.partida)) await guardarSesion(this.partida, this.sesion);
	}

	#empezar(): Sesion {
		const ahora = this.#ahora();
		this.#desde = ahora;
		this.#ultima = ahora;
		this.sesion = {
			empieza: new Date(ahora).toISOString(),
			...this.#equipo,
			partida: this.#motor.exportar(),
			entradas: []
		};
		this.#oyente?.empieza(this.sesion);
		const vista = this.#motor.vista();
		const minuto = minutosAhora(new Date(ahora));
		const ancho = typeof innerWidth === 'number' ? innerWidth : 0;
		this.#anotar({
			que: 'inicio',
			comienzo: comienzo(vista, this.#motor.expediente(), minuto, ancho),
			foto: fotografiar(vista)
		});
		return this.sesion;
	}

	#dejarDeMirar(): void {
		for (const cerrar of [...this.#mirando]) cerrar();
	}

	#anotar(apunte: Apunte): void {
		if (this.#cerrado) return;
		this.#ultima = this.#ahora();
		const entrada: Entrada = { t: this.#ultima - this.#desde, ...apunte };
		this.sesion.entradas.push(entrada);
		this.#oyente?.apunta(entrada);
		// Que no se pueda guardar el diario no es motivo para molestar a quien juega.
		this.#reloj ??= setTimeout(() => void this.guardar().catch(() => {}), ENTRE_GUARDADOS);
	}

	#terminar(): void {
		this.#oyente?.termina();
		// La que acaba se guarda ya: `this.sesion` va a ser otra.
		void this.guardar().catch(() => {});
	}
}

// -------------------------------------------------------------------------------------------------
// Las sesiones guardadas
// -------------------------------------------------------------------------------------------------

/** ¿Se guardan las sesiones de esta partida? Hay que activarlo en Ajustes, Tus datos. */
export const seGuarda = (partida: string): boolean => seccion(partida, 'datos').diario === 'si';

/** Al apagarlo se borran las que hubiera. `false` si el navegador no deja guardar. */
export async function guardarSesiones(partida: string, si: boolean): Promise<boolean> {
	if (!cambiarSeccion(partida, 'datos', { diario: si ? 'si' : 'no' })) return false;
	if (!si) await olvidarDiario(partida);
	return true;
}

const deLaPartida = (partida: string) => `${DIARIO}${partida}/`;

async function guardarSesion(partida: string, sesion: Sesion): Promise<void> {
	const prefijo = deLaPartida(partida);
	await transaccion('readwrite', async (cajon) => {
		cajon.put(sesion, prefijo + sesion.empieza);
		// Las claves van por fecha: sobran las primeras.
		const guardadas = await bajo<Sesion>(cajon, prefijo);
		for (const [clave] of guardadas.slice(0, -SESIONES)) cajon.delete(prefijo + clave);
	});
}

/** Las que hay guardadas, de la más antigua a la más nueva. */
export async function sesionesGuardadas(partida: string): Promise<Sesion[]> {
	const guardadas = await transaccion('readonly', (cajon) =>
		bajo<Sesion>(cajon, deLaPartida(partida))
	);
	return guardadas.map(([, sesion]) => sesion);
}

/** Quita los de las partidas que ya no están ni entre las borradas. */
export async function olvidarDiariosSin(partidas: ReadonlySet<string>): Promise<void> {
	const todas = await transaccion('readonly', (cajon) =>
		pedir(cajon.getAllKeys(IDBKeyRange.bound(DIARIO, `${DIARIO}\uffff`)))
	);
	const duenas = new Set(todas.map((clave) => String(clave).split('/')[1]!));
	for (const partida of duenas) if (!partidas.has(partida)) await olvidarDiario(partida);
}

export async function olvidarDiario(partida: string): Promise<void> {
	const prefijo = deLaPartida(partida);
	await transaccion('readwrite', (cajon) =>
		cajon.delete(IDBKeyRange.bound(prefijo, `${prefijo}\uffff`))
	);
}
