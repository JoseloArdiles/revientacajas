// Ayudas puras de la lámina (spike S3). No deciden nada sobre la memoria: eso lo hace el motor en
// Rust (`crates/memoria`). Aquí solo se traduce lo que llega a texto y a caminos SVG.
import type { Conector, PasoGuion } from '#lib/nucleo/laminas.ts';

/** El camino SVG de un conector: una curva de Bézier cúbica con los puntos que calculó Rust. */
export function rutaConector(c: Conector): string {
	const { desde: a, control1: b, control2: d, hasta: h } = c;
	return `M ${a.x} ${a.y} C ${b.x} ${b.y}, ${d.x} ${d.y}, ${h.x} ${h.y}`;
}

/**
 * Lo que se anuncia al cambiar de paso, en la región `aria-live`: primero dónde está («Paso 3 de
 * 5, línea 3») y luego lo que pasa, con la voz del autor (plan 4.7 y 6.9.7). La descripción
 * completa y exacta va en el `<desc>` del dibujo.
 */
export function anuncioDelPaso(paso: PasoGuion, total: number): string {
	const despues = paso.despues_del_error ? ' Lo que vendría después.' : '';
	return `Paso ${paso.numero} de ${total}, línea ${paso.linea}.${despues} ${quitarComillas(paso.narracion)}`;
}

/** Las comillas invertidas de Markdown (`botin`) no se leen bien en voz alta: se quitan. */
export function quitarComillas(texto: string): string {
	return texto.replaceAll('`', '');
}

/**
 * El ancho de la disposición para un hueco de `px` píxeles: 480 (lado a lado) o 320 (una zona
 * encima de otra). Por debajo de 420 px, el texto del SVG a 480 unidades quedaría por debajo de
 * 14 px (canon d.13).
 */
export function anchoDeLamina(px: number): number {
	return px >= 420 ? 480 : 320;
}
