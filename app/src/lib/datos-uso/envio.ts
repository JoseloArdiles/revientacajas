// La cola de los datos de uso y su envío (plan 6.11.6, «El cliente: cola, lotes y envío»).
//
// Solo existe mientras una partida comparte. Los hechos esperan aquí, en este equipo, y salen de vez en
// cuando en lotes pequeños. El juego nunca espera por ellos ni enseña un error si no hay conexión.
//
// De cada sesión que ha podido salir queda apuntado su número y una copia exacta de lo enviado: con eso se
// puede ver y borrar (`enviado.ts`).
import type { Diario, Oyente, Sesion } from '#lib/diario/diario.ts';
import type { Entrada } from '#lib/diario/apuntes.ts';
import type { HechoEnSesion, Lote, VersionEsquema } from '#lib/nucleo/generado/hechos.d.ts';
import { COLA, ENVIADOS, type Cajon, type Enviada } from './cajon.ts';
import { anotarCierre, CONSENTIMIENTO } from './consentimiento.ts';
import type { Destino } from './destino.ts';
import { LIMITES, Proyeccion } from './proyeccion.ts';

const ESQUEMA: VersionEsquema = 1;
const MINUTO = 60_000;
const DIA = 24 * 60 * MINUTO;
/** Lo que se espera tras cada fallo. Después del último, hasta la sesión siguiente. */
const REINTENTOS = [MINUTO, 5 * MINUTO, 30 * MINUTO];
const ENTRE_LOTES = MINUTO;
const REPASO = 5 * MINUTO;
/** Con menos, no vale la pena un envío: ya saldrán al terminar la caja. */
const BASTANTES = 20;
const MAXIMO_EN_COLA = 2000;
const DIAS_EN_COLA = 14;

/** Los hechos de una sesión que aún no han salido. */
export interface Tanda {
	sobre: Omit<Lote, 'lote' | 'hechos'>;
	empieza: string;
	/** El número del próximo lote. */
	siguiente: number;
	hechos: HechoEnSesion[];
}

export class Envio implements Oyente {
	/** Se llama cuando cambia algo de lo que se enseña. */
	alCambiar: (() => void) | undefined;
	/** El servidor ha dicho que ya no recoge nada. */
	alCerrarse: (() => void) | undefined;

	readonly #diario: Diario;
	readonly #cajon: Cajon;
	readonly #destino: Destino;
	readonly #ahora: () => number;
	/** De la sesión más antigua a la de ahora, que es siempre la última. */
	#tandas: Tanda[];
	#proyeccion = new Proyeccion();
	/** El envío que está en marcha: solo hay uno. */
	#enCurso: Promise<void> | undefined;
	/** Ya no se comparte: ni se guarda ni sale nada más. */
	#parado = false;
	/** La partida se ha cerrado: lo pendiente se queda en el equipo. */
	#suelto = false;
	#fallos = 0;
	#noAntes = 0;
	#reloj: ReturnType<typeof setTimeout> | undefined;
	readonly #repaso: ReturnType<typeof setInterval>;

	/** Empieza a compartir: lo que quedó pendiente de otras veces y, desde ahora, lo que se juegue. */
	static async empezar(
		diario: Diario,
		cajon: Cajon,
		destino: Destino,
		ahora: () => number = Date.now
	): Promise<Envio> {
		const pendientes = await cajon.todas<Tanda>(`${COLA}${diario.partida}/`);
		const tandas = pendientes
			.map(([, tanda]) => tanda)
			.sort((a, b) => a.empieza.localeCompare(b.empieza));
		const envio = new Envio(diario, cajon, destino, ahora, tandas);
		envio.#aligerar();
		const quedaba = envio.pendientes > 0;
		diario.escuchar(envio);
		if (quedaba) void envio.mandar();
		return envio;
	}

	private constructor(
		diario: Diario,
		cajon: Cajon,
		destino: Destino,
		ahora: () => number,
		tandas: Tanda[]
	) {
		this.#diario = diario;
		this.#cajon = cajon;
		this.#destino = destino;
		this.#ahora = ahora;
		this.#tandas = tandas;
		this.#repaso = setInterval(() => {
			if (this.pendientes >= BASTANTES) void this.mandar();
		}, REPASO);
	}

	/** Los hechos que esperan. */
	get pendientes(): number {
		return this.#tandas.reduce((suma, tanda) => suma + tanda.hechos.length, 0);
	}

	// ---------------------------------------------------------------------------------------------
	// Lo que cuenta el diario
	// ---------------------------------------------------------------------------------------------

	empieza(sesion: Sesion): void {
		this.#proyeccion = new Proyeccion();
		// Otra sesión, otra oportunidad para lo que no hubo forma de enviar.
		this.#fallos = 0;
		this.#noAntes = Math.min(this.#noAntes, this.#ahora() + ENTRE_LOTES);
		const { plataforma, juego, contenido, empieza } = sesion;
		const numero = numeroDeSesion();
		const sobre = {
			esquema: ESQUEMA,
			consentimiento: CONSENTIMIENTO,
			sesion: numero,
			plataforma,
			juego,
			contenido
		};
		this.#tandas.push({ sobre, empieza, siguiente: 1, hechos: [] });
		// El número se apunta antes de que salga nada: aunque se pierda la respuesta, se podrá borrar.
		const { prueba } = this.#destino;
		this.#apuntar({ sesion: numero, empieza, prueba, estado: 'enviada', lotes: [], perdidos: 0 });
	}

	apunta(entrada: Entrada): void {
		const hechos = this.#proyeccion.tras(entrada);
		this.#encolar(hechos);
		const acaba = (h: HechoEnSesion) =>
			h.tipo === 'caja_termina' || h.tipo === 'distrito_termina';
		if (hechos.some(acaba)) void this.mandar();
	}

	termina(): void {
		if (this.#parado) return;
		this.#encolar(this.#proyeccion.terminar());
		void this.mandar();
	}

	#encolar(hechos: HechoEnSesion[]): void {
		const tanda = this.#tandas.at(-1);
		if (this.#parado || !tanda || !hechos.length) return;
		tanda.hechos.push(...hechos);
		this.#aligerar();
		this.#guardar(tanda);
	}

	/** Descarta lo más viejo: lo de hace dos semanas y lo que pase del tope. */
	#aligerar(): void {
		const desde = new Date(this.#ahora() - DIAS_EN_COLA * DIA).toISOString();
		let sobran = this.pendientes - MAXIMO_EN_COLA;
		for (const tanda of this.#tandas) {
			const quita = tanda.empieza < desde ? tanda.hechos.length : Math.max(0, sobran);
			if (!quita) continue;
			const quitados = tanda.hechos.splice(0, quita).length;
			sobran -= quitados;
			this.#guardar(tanda);
		}
	}

	// ---------------------------------------------------------------------------------------------
	// Enviar
	// ---------------------------------------------------------------------------------------------

	/**
	 * Envía un lote, si hay algo y toca. Al irse la página (`alCerrar`) no se espera el minuto que va de
	 * uno a otro. No falla nunca: lo que no sale, se queda.
	 */
	async mandar(alCerrar = false): Promise<void> {
		if (this.#enCurso || this.#parado || this.#suelto) return;
		const falta = this.#noAntes - this.#ahora();
		if (falta > 0 && !(alCerrar && this.#fallos === 0)) return this.#programar(falta);
		const tanda = this.#tandas.find((t) => t.hechos.length > 0);
		if (!tanda) return;

		this.#enCurso = this.#unLote(tanda, alCerrar).finally(() => (this.#enCurso = undefined));
		await this.#enCurso;
		this.alCambiar?.();
	}

	async #unLote(tanda: Tanda, alCerrar: boolean): Promise<void> {
		const { cuerpo, cuantos, hasta } = cortar(tanda);
		// Nada de esperar antes de aquí: al irse la página, lo que quede para después no llega a hacerse.
		const contestacion = await this.#destino
			.lote(cuerpo, alCerrar)
			.catch(() => ({ que: 'luego', esperar: 0 }) as const);
		switch (contestacion.que) {
			case 'recibido':
				// Aunque se haya apagado mientras: ha llegado, y se tiene que poder ver y borrar.
				await this.#copiar(tanda, (enviada) => enviada.lotes.push(cuerpo));
				this.#salio(tanda, hasta);
				break;
			case 'no_vale':
				await this.#copiar(tanda, (enviada) => (enviada.perdidos += cuantos));
				this.#salio(tanda, hasta);
				break;
			case 'cerrada':
				anotarCierre(this.#diario.partida, tanda.sobre.juego);
				this.#parado = true;
				await this.#vaciar();
				this.alCerrarse?.();
				break;
			case 'luego': {
				const espera = REINTENTOS[this.#fallos] ?? Infinity;
				this.#fallos += 1;
				this.#noAntes = this.#ahora() + Math.max(espera, contestacion.esperar * 1000);
				this.#programar(espera);
				break;
			}
		}
	}

	/** Los hechos de ese lote, hasta el número `hasta`, ya no esperan. */
	#salio(tanda: Tanda, hasta: number): void {
		if (this.#parado) return;
		tanda.hechos = tanda.hechos.filter((h) => h.n > hasta);
		tanda.siguiente += 1;
		// El servidor no quiere más de estos por sesión: lo que falte, se pierde.
		if (tanda.siguiente > LIMITES.lotes) tanda.hechos = [];
		this.#guardar(tanda);
		this.#fallos = 0;
		this.#noAntes = this.#ahora() + ENTRE_LOTES;
		const deOtraSesion = this.#tandas.slice(0, -1).some((t) => t.hechos.length > 0);
		if (deOtraSesion || this.pendientes >= BASTANTES) this.#programar(ENTRE_LOTES);
	}

	#programar(espera: number): void {
		clearTimeout(this.#reloj);
		if (this.#parado || this.#suelto || !Number.isFinite(espera)) return;
		this.#reloj = setTimeout(() => void this.mandar(), espera);
	}

	/** Deja de compartir. La cola se borra sin enviarse. */
	async parar(): Promise<void> {
		this.#parado = true;
		this.soltar();
		await this.#vaciar();
		// Lo que ya estaba saliendo ha podido llegar: que quede su copia antes de dar esto por hecho.
		await this.#enCurso;
	}

	/**
	 * Antes de borrar lo enviado: lo pendiente se tira y se sigue con otro número. Así no vuelve a salir
	 * nada de las sesiones que se van a borrar.
	 */
	async cambiarDeNumero(): Promise<void> {
		this.#parado = true;
		await this.#enCurso;
		await this.#vaciar();
		this.#parado = false;
		this.#diario.otraSesion();
	}

	async #vaciar(): Promise<void> {
		this.#tandas = [];
		await this.#cajon.quitar(`${COLA}${this.#diario.partida}/`);
	}

	/** Al cerrar la partida: lo pendiente se queda para la próxima vez. */
	soltar(): void {
		this.#suelto = true;
		clearTimeout(this.#reloj);
		clearInterval(this.#repaso);
	}

	// ---------------------------------------------------------------------------------------------
	// Lo que se guarda en el equipo
	// ---------------------------------------------------------------------------------------------

	#guardar(tanda: Tanda): void {
		const clave = `${COLA}${this.#diario.partida}/${tanda.sobre.sesion}`;
		if (tanda.hechos.length > 0) {
			this.#sinFallar(this.#cajon.poner(clave, tanda));
			return;
		}
		this.#sinFallar(this.#cajon.quitar(clave));
		if (tanda !== this.#tandas.at(-1)) this.#tandas = this.#tandas.filter((t) => t !== tanda);
	}

	#apuntar(enviada: Enviada): void {
		const clave = `${ENVIADOS}${this.#diario.partida}/${enviada.sesion}`;
		// Sin copia de lo que sale no se puede enseñar ni borrar: entonces no sale nada.
		this.#cajon.poner(clave, enviada).catch(() => this.soltar());
	}

	async #copiar(tanda: Tanda, cambio: (enviada: Enviada) => unknown): Promise<void> {
		const clave = `${ENVIADOS}${this.#diario.partida}/${tanda.sobre.sesion}`;
		await this.#cajon.cambiar<Enviada>(clave, cambio).catch(() => this.soltar());
	}

	#sinFallar(trabajo: Promise<unknown>): void {
		trabajo.catch(() => {});
	}
}

/** El próximo lote de una sesión: lo que quepa, por número de hechos y por bytes. */
export function cortar({ sobre, siguiente, hechos }: Tanda): {
	cuerpo: string;
	cuantos: number;
	/** El número del último hecho que lleva. */
	hasta: number;
} {
	const lote = (cuales: readonly HechoEnSesion[]) =>
		JSON.stringify({ ...sobre, lote: siguiente, hechos: cuales });
	// En un hecho no hay más que nombres del juego y números: cada letra es un byte.
	let bytes = lote([]).length;
	let cuantos = 0;
	for (const hecho of hechos.slice(0, LIMITES.hechos)) {
		bytes += JSON.stringify(hecho).length + 1;
		if (bytes > LIMITES.bytes) break;
		cuantos += 1;
	}
	const caben = hechos.slice(0, cuantos);
	return { cuerpo: lote(caben), cuantos, hasta: caben.at(-1)?.n ?? 0 };
}

/** 128 bits al azar: no dicen nada de quién juega ni se repiten de una sesión a otra. */
function numeroDeSesion(): string {
	const bytes = crypto.getRandomValues(new Uint8Array(16));
	return Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}
