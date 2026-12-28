// Ver, descargar y borrar lo que se ha enviado desde una partida (P38 y P27-11, plan 4.11.8).
//
// Se puede hacer aunque ya no se comparta, y aunque la partida se haya borrado.
import type { PeticionBorrar } from '#lib/nucleo/generado/hechos.d.ts';
import { COLA, ENVIADOS, type Cajon, type Enviada } from './cajon.ts';
import type { Destino } from './destino.ts';
import { LIMITES } from './proyeccion.ts';

/** De un destino, aquí solo hace falta esto. */
export type AdondeSeBorra = Pick<Destino, 'borrar'>;

const DIA = 24 * 60 * 60_000;
/** Los mismos que en el servidor: después ya no hay nada allí. */
const DIAS_GUARDADO = 180;

/** Las sesiones de las que ha salido algo, la última primero. */
export async function loEnviado(cajon: Cajon, partida: string): Promise<Enviada[]> {
	const suyas = await cajon.todas<Enviada>(`${ENVIADOS}${partida}/`);
	return suyas
		.map(([, enviada]) => enviada)
		.filter((e) => e.lotes.length > 0 || e.perdidos > 0)
		.sort((a, b) => b.empieza.localeCompare(a.empieza));
}

/** «Descargar lo enviado»: los lotes tal cual salieron. */
export function archivoDeLoEnviado(enviadas: readonly Enviada[]): string {
	const sesiones = enviadas.map(({ sesion, empieza, prueba, estado, lotes }) => ({
		sesion,
		empieza,
		prueba,
		estado,
		lotes: lotes.map((lote) => JSON.parse(lote) as unknown)
	}));
	return JSON.stringify({ sesiones }, null, '\t');
}

/**
 * «Borrar lo enviado». Devuelve cuántas sesiones se han borrado, o `null` si no se ha podido: entonces
 * quedan señaladas y `borrarPendientes` lo vuelve a intentar la próxima vez que se abra el juego.
 */
export async function borrarLoEnviado(
	cajon: Cajon,
	destino: AdondeSeBorra,
	partida: string
): Promise<number | null> {
	const prefijo = `${ENVIADOS}${partida}/`;
	const deAntes = await cajon.todas<Enviada>(prefijo);
	const pide = deAntes.filter(([, e]) => e.estado !== 'borrada');
	const sinSalir = pide.filter(([, e]) => e.prueba);
	const deVerdad = pide.filter(([, e]) => !e.prueba);
	for (const [clave] of sinSalir) await yaBorrada(cajon, prefijo + clave);
	for (const [clave] of deVerdad) {
		await cajon.cambiar<Enviada>(prefijo + clave, (e) => (e.estado = 'por_borrar'));
	}
	const claves = deVerdad.map(([clave]) => prefijo + clave);
	const todas = await pedirQueSeBorren(cajon, destino, claves);
	return todas ? pide.filter(([, e]) => e.lotes.length > 0).length : null;
}

/** Al abrir el juego: lo que se pidió borrar y no se pudo, y las copias que ya han caducado. */
export async function borrarPendientes(
	cajon: Cajon,
	destino: AdondeSeBorra,
	ahora = Date.now()
): Promise<void> {
	const caducan = new Date(ahora - DIAS_GUARDADO * DIA).toISOString();
	const porBorrar: string[] = [];
	for (const [clave, enviada] of await cajon.todas<Enviada>(ENVIADOS)) {
		if (enviada.empieza < caducan) await cajon.quitar(ENVIADOS + clave);
		else if (enviada.estado === 'por_borrar') porBorrar.push(ENVIADOS + clave);
	}
	await pedirQueSeBorren(cajon, destino, porBorrar);
}

/** Cada clave acaba con el número de la sesión. `false` si se queda alguna sin borrar. */
async function pedirQueSeBorren(
	cajon: Cajon,
	destino: AdondeSeBorra,
	claves: readonly string[]
): Promise<boolean> {
	for (let i = 0; i < claves.length; i += LIMITES.sesiones_por_borrado) {
		const estas = claves.slice(i, i + LIMITES.sesiones_por_borrado);
		const sesiones = estas.map((clave) => clave.slice(clave.lastIndexOf('/') + 1));
		const peticion: PeticionBorrar = { sesiones };
		const hecho = await destino.borrar(JSON.stringify(peticion)).catch(() => false);
		if (!hecho) return false;
		for (const clave of estas) await yaBorrada(cajon, clave);
	}
	return true;
}

/** Se queda la copia, para poder ver qué era, salvo que la partida ya no exista. */
async function yaBorrada(cajon: Cajon, clave: string): Promise<void> {
	let huerfana = false;
	await cajon.cambiar<Enviada>(clave, (e) => {
		e.estado = 'borrada';
		huerfana = e.huerfana === true;
	});
	if (huerfana) await cajon.quitar(clave);
}

/**
 * Lo que quede de las partidas que ya no están ni entre las borradas: se va con ellas. Solo se quedan los
 * números de lo que falta por borrar del servidor, hasta que conteste.
 */
export async function olvidarHuerfanas(cajon: Cajon, partidas: ReadonlySet<string>): Promise<void> {
	const esDeOtra = ([clave]: [string, unknown]) => !partidas.has(clave.split('/')[0]!);
	for (const [clave] of (await cajon.todas(COLA)).filter(esDeOtra)) await cajon.quitar(COLA + clave);
	for (const [clave, { estado }] of (await cajon.todas<Enviada>(ENVIADOS)).filter(esDeOtra)) {
		if (estado !== 'por_borrar') await cajon.quitar(ENVIADOS + clave);
		else {
			await cajon.cambiar<Enviada>(ENVIADOS + clave, (e) => {
				e.huerfana = true;
				e.lotes = [];
			});
		}
	}
}
