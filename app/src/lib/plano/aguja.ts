// La aguja del dial de la portada (plan 4.4.1): hacia dónde tiene que mirar para apuntar a una opción del menú. Gira
// como el trinquete de una caja: de marca en marca de la esfera, nunca entre dos.

/** Una de las 100 marcas de la esfera, en grados. */
export const DIENTE = 3.6;
/** Donde está dibujada: a la izquierda y un poco arriba, hacia «Seguir el golpe». */
export const DE_ENTRADA = -66;
/** Lo que tarda en ir de una opción a otra, en milisegundos. */
export const TARDA = 150;

/** Lo que ocupa una opción, como lo da `getBoundingClientRect`. */
export type Caja = Pick<DOMRect, 'left' | 'right' | 'top' | 'bottom'>;

const entre = (n: number, minimo: number, maximo: number) => Math.min(Math.max(n, minimo), maximo);

/** El ángulo desde el centro del dial hasta el punto más cercano de la caja. 0 es arriba, y a la izquierda, negativo. */
export function haciaDonde([x, y]: readonly [number, number], caja: Caja): number {
	const dx = entre(x, caja.left, caja.right) - x;
	const dy = entre(y, caja.top, caja.bottom) - y;
	const grados = (Math.atan2(dx, -dy) * 180) / Math.PI;
	return Math.round(grados / DIENTE) * DIENTE;
}

/** Las marcas que hay de un ángulo a otro: al menos una, si se mueve. */
export const saltos = (antes: number, ahora: number): number =>
	antes === ahora ? 0 : Math.max(1, Math.round(Math.abs(ahora - antes) / DIENTE));
