// Abrir una partida y todo lo que se hace con ella entera: crearla, sustituirla o importarla.
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import {
	cargarMotor,
	cargarWasm,
	descargarContenido,
	importar_partida,
	jugar,
	semillaNueva,
	type Accion,
	type Motor,
	type PartidaImportada,
	type Resultado
} from '#lib/nucleo/motor.ts';
import { antesDeCerrar } from '#lib/plataforma.ts';
import { almacen, MAXIMO_PARTIDAS } from './almacen.ts';
import { Guardado } from './guardado.ts';

/** Una partida en juego. */
export interface PartidaAbierta {
	readonly motor: Motor;
	readonly guardado: Guardado;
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
		const { motor } = await cargarMotor(await descargarContenido('indice.json'), guardada);
		const abierta = await enJuego(motor, soltar);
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
	const { motor } = await cargarMotor(await descargarContenido('indice.json'));
	return enJuego(motor, await reservar(motor.id));
}

async function enJuego(motor: Motor, soltar: () => void): Promise<PartidaAbierta> {
	const casa = await almacen();
	const guardado = new Guardado(motor, (id, partida) => casa.guardar(id, partida));
	const parar = [guardado.vigilar(), await antesDeCerrar(() => guardado.ya()), soltar];
	ajustes.activar(motor.id);
	return {
		motor,
		guardado,
		jugar: async (accion) => guardado.tras(await jugar(motor, accion)),
		async cerrar() {
			await guardado.ya();
			for (const fin of parar) fin();
		}
	};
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
