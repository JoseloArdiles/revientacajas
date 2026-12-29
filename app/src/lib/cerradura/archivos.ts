// Los demás archivos de un programa, debajo del código del reto. En las fases del proyecto final son hasta cinco, y ya
// están hechos: enteros, taparían lo que se pregunta.
import type { VistaReto } from '#lib/nucleo/motor.ts';

type Archivo = VistaReto['archivos'][number];

/** Entre todos, con más líneas que estas se pliegan. Dos o tres archivos pequeños se leen de un vistazo. */
const LINEAS_A_LA_VISTA = 20;

export const lineasDe = (codigo: string): number => codigo.trimEnd().split('\n').length;

/** Lo que lee el programa mientras se ejecuta: es un texto, no código. */
export const esTexto = ({ ruta }: Pick<Archivo, 'ruta'>): boolean => ruta.endsWith('.txt');

/** Si los de código van plegados, cada uno con su ruta y cuántas líneas tiene. */
export function vanPlegados(archivos: readonly Archivo[]): boolean {
	const deCodigo = archivos.filter((a) => !esTexto(a));
	const lineas = deCodigo.reduce((suma, a) => suma + lineasDe(a.codigo), 0);
	return deCodigo.length > 1 && lineas > LINEAS_A_LA_VISTA;
}
