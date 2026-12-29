// «Exportar diario de sesión» (canon K111): un archivo con todo lo que se ha jugado, para
// `cargo xtask diario analizar`. De cada sesión van los hechos, que son lo que se cuenta, y las entradas
// completas, para repetirla paso a paso.
import type { Hecho } from '#lib/nucleo/generado/hechos.d.ts';
import { Proyeccion } from '#lib/datos-uso/proyeccion.ts';
import { sesionesGuardadas, type Diario, type Sesion } from './diario.ts';

/** La versión del archivo: la misma que lee `xtask/src/datos/diario.rs`. */
const FORMATO = 1;

/** Todas las sesiones que hay: las que se hayan guardado y la de ahora, que es la última. */
export async function diarioEntero(diario: Diario): Promise<string> {
	// Si el navegador no deja guardar, tampoco hay nada de antes.
	const guardadas = await sesionesGuardadas(diario.partida).catch(() => []);
	const deAntes = guardadas.filter((s) => s.empieza !== diario.sesion.empieza);
	return archivoDelDiario([...deAntes, diario.sesion]);
}

export function archivoDelDiario(sesiones: readonly Sesion[], hoy = new Date()): string {
	const archivo = {
		formato: FORMATO,
		exportado: hoy.toISOString().slice(0, 10),
		sesiones: sesiones.map(({ empieza, contenido, partida, entradas, ...equipo }) => ({
			empieza,
			datos: { plataforma: equipo.plataforma, juego: equipo.juego, ...hechosDe(entradas) },
			contenido,
			partida,
			entradas
		}))
	};
	return JSON.stringify(archivo);
}

function hechosDe(entradas: Sesion['entradas']) {
	const proyeccion = new Proyeccion();
	const todos = entradas.flatMap((e) => proyeccion.tras(e)).concat(proyeccion.terminar());
	// El primero dice cómo se empezó y va aparte, como en la base de datos.
	const primero = todos[0];
	if (primero?.tipo !== 'inicio') return { hechos: todos };
	const { n: _, t: _t, tipo: _tipo, ...inicio }: Extract<Hecho, { tipo: 'inicio' }> & {
		n: number;
		t: number;
	} = primero;
	return { inicio, hechos: todos.slice(1) };
}
