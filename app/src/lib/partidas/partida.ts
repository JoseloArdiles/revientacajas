// Abrir una partida y todo lo que se hace con ella entera: crearla, sustituirla o importarla.
import type { DatosDeUso } from '#lib/datos-uso/compartir.ts';
import { olvidarAjustesSin } from '#lib/estado/documento.ts';
import { Diario, olvidarDiariosSin, type Equipo } from '#lib/diario/diario.ts';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import {
	cargarMotor,
	cargarWasm,
	descargarContenido,
	importar_partida,
	jugar,
	minutosAhora,
	semillaNueva,
	type Accion,
	type Motor,
	type PartidaImportada,
	type Resultado
} from '#lib/nucleo/motor.ts';
import { alOcultarse, antesDeCerrar, esEscritorio } from '#lib/plataforma.ts';
import { almacen, MAXIMO_PARTIDAS, type Almacen } from './almacen.ts';
import { Guardado } from './guardado.ts';

/** Una partida en juego. */
export interface PartidaAbierta {
	readonly motor: Motor;
	readonly guardado: Guardado;
	/** Lo que va pasando. La interfaz apunta ahí lo que solo sabe ella: una lámina cerrada, un error... */
	readonly diario: Diario;
	/** Compartir datos de uso. No está si esta compilación no los trae o el navegador no deja guardar. */
	readonly datosDeUso: DatosDeUso | undefined;
	/** Hace una acción y guarda si hace falta. */
	jugar(accion: Accion): Promise<Resultado>;
	/** Guarda lo pendiente y la suelta: otra pestaña ya puede abrirla. */
	cerrar(): Promise<void>;
}

/**
 * Abre una partida guardada. Falla si no está, si no se puede leer (entonces se ofrecen sus copias) o si
 * ya está abierta en otra pestaña.
 */
export async function abrirPartida(id: string): Promise<PartidaAbierta> {
	const soltar = await reservar(id);
	try {
		const guardada = await (await almacen()).cargar(id);
		if (guardada === null) throw new Error('No encontramos tu partida en este equipo.');
		const indice = await descargarContenido('indice.json');
		const { motor, version } = await cargarMotor(indice, guardada);
		const abierta = await enJuego(motor, await equipo(version, indice), soltar);
		// En el formato nuevo desde ya: el almacén aparta antes la que había.
		if (motor.migrada) await abierta.guardado.entera();
		return abierta;
	} catch (e) {
		soltar();
		throw e;
	}
}

/** Una partida nueva. No se guarda hasta la primera acción: quien se arrepiente no deja nada. */
export async function nuevaPartida(): Promise<PartidaAbierta> {
	if ((await (await almacen()).lista()).length >= MAXIMO_PARTIDAS) {
		throw new Error(`Ya hay ${MAXIMO_PARTIDAS} partidas: borra una para crear otra.`);
	}
	const indice = await descargarContenido('indice.json');
	const { motor, version } = await cargarMotor(indice);
	return enJuego(motor, await equipo(version, indice), await reservar(motor.id));
}

async function enJuego(
	motor: Motor,
	equipo: Equipo,
	soltar: () => void
): Promise<PartidaAbierta> {
	const casa = await almacen();
	const guardado = new Guardado(motor, (id, partida) => casa.guardar(id, partida));
	ajustes.activar(motor.id);
	const diario = new Diario(motor, equipo);
	const datosDeUso = await conDatosDeUso(diario);
	void limpiar(casa, motor.id, datosDeUso).catch(() => {});

	const irse = () => {
		datosDeUso?.alIrse();
		return diario.guardar().catch(() => {});
	};
	const cerrarDiario = async () => {
		await diario.cerrar();
		datosDeUso?.soltar();
	};
	const parar = [
		guardado.vigilar(),
		alOcultarse(irse),
		await antesDeCerrar(() => Promise.all([guardado.ya(), cerrarDiario()])),
		soltar
	];
	return {
		motor,
		guardado,
		diario,
		datosDeUso,
		async jugar(accion) {
			diario.seguir();
			const minuto = minutosAhora();
			try {
				const resultado = diario.hecha(accion, minuto, await jugar(motor, accion, minuto));
				return guardado.tras(resultado);
			} catch (e) {
				diario.rechazada(accion, minuto, e);
				throw e;
			}
		},
		async cerrar() {
			await guardado.ya();
			await cerrarDiario();
			for (const fin of parar) fin();
		}
	};
}

/** Con qué se está jugando: va en el diario, para saber después de qué versión era cada cosa. */
async function equipo(juego: string, indice: string): Promise<Equipo> {
	return {
		plataforma: esEscritorio() ? 'escritorio' : 'web',
		juego,
		contenido: await huella(indice)
	};
}

/** El principio de la huella (SHA-256) de un texto: cambia si cambia una sola letra. */
async function huella(texto: string): Promise<string> {
	// Solo la hay en páginas seguras: no, por ejemplo, al abrir el juego desde otro equipo de la red.
	if (!globalThis.crypto?.subtle) return '0000000';
	const bytes = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(texto));
	const cifras = Array.from(new Uint8Array(bytes), (b) => b.toString(16).padStart(2, '0'));
	return cifras.join('').slice(0, 12);
}

/**
 * Los datos de uso, si esta compilación los trae (`PUBLIC_DATOS_USO`, plan 6.11.6). La comparación va
 * escrita aquí para que, sin la bandera, ni siquiera exista el archivo que los envía.
 */
async function conDatosDeUso(diario: Diario): Promise<DatosDeUso | undefined> {
	if (import.meta.env.PUBLIC_DATOS_USO) {
		const { DatosDeUso } = await import('#lib/datos-uso/compartir.ts');
		return DatosDeUso.de(diario);
	}
	return undefined;
}

/** Borra lo que quede en este equipo de partidas que ya no existen. */
async function limpiar(casa: Almacen, abierta: string, datosDeUso?: DatosDeUso): Promise<void> {
	const [lista, borradas] = await Promise.all([casa.lista(), casa.borradas()]);
	const quedan = new Set([abierta, ...lista.map((p) => p.id), ...borradas.map((p) => p.id)]);
	await olvidarDiariosSin(quedan);
	await datosDeUso?.limpiar(quedan);
	olvidarAjustesSin(quedan);
}

/**
 * Reserva una partida para esta pestaña: con dos a la vez, la última en guardar borraría lo que hizo la
 * otra. El navegador la suelta solo si se cierra la pestaña.
 */
async function reservar(id: string): Promise<() => void> {
	if (!navigator.locks) return () => {};
	return new Promise((listo, falla) => {
		const reserva = navigator.locks.request(
			`revientacajas/${id}`,
			{ ifAvailable: true },
			(cerrojo) => {
				if (!cerrojo) throw new Error('Esta partida ya está abierta en otra pestaña.');
				// Se tiene mientras esta promesa no termine.
				return new Promise<void>((soltar) => listo(soltar));
			}
		);
		reserva.catch(falla);
	});
}

/** «Crear una partida nueva con él». Devuelve su identificador. */
export async function crearImportada(importada: PartidaImportada): Promise<string> {
	const nueva = await conOtroId(importada);
	await (await almacen()).guardar(nueva.resumen.id, nueva.partida);
	return nueva.resumen.id;
}

/**
 * «Sustituir esta partida». La de antes se va a las borradas: se puede recuperar durante 30 días.
 * Devuelve el identificador de la importada.
 */
export async function sustituir(id: string, importada: PartidaImportada): Promise<string> {
	const casa = await almacen();
	const suya = importada.resumen.id;
	// Si el archivo es de otra partida de este equipo, no se le pasa por encima: entra con otro nombre.
	const esDeOtra = suya !== id && (await casa.lista()).some((p) => p.id === suya);
	const nueva = esDeOtra ? await conOtroId(importada) : importada;
	await casa.borrar(id);
	try {
		await casa.guardar(nueva.resumen.id, nueva.partida);
	} catch (e) {
		await casa.recuperar(id);
		throw e;
	}
	return nueva.resumen.id;
}

async function conOtroId(importada: PartidaImportada): Promise<PartidaImportada> {
	await cargarWasm();
	return importar_partida(importada.partida, semillaNueva());
}
