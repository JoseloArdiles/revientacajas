// Las cuentas del dial: en qué ángulo va cada opción y cuánto hay que girar. El 0 está arriba y se cuenta en
// el sentido de las agujas del reloj.

/** Las posiciones van en un arco centrado arriba. Con 4 opciones: -67,5°, -22,5°, 22,5° y 67,5°. */
export function angulos(posiciones: number, deCompila?: number): number[] {
	if (deCompila === undefined) return enArco(posiciones, 0, 180);
	// Dos sectores: «compila» a la izquierda y «no compila» a la derecha, sin mezclarse.
	return [...enArco(deCompila, -45, 90), ...enArco(posiciones - deCompila, 45, 90)];
}

/** Las cifras del 0 al 9, cada una en su número de la esfera: el 4 va en el 40. */
export const DE_CIFRAS: readonly number[] = Array.from({ length: 10 }, (_, i) => i * 36);

/** Reparte `cuantas` en un arco de `ancho` grados. Nunca a más de 45° una de otra. */
function enArco(cuantas: number, centro: number, ancho: number): number[] {
	const paso = Math.min(45, ancho / Math.max(1, cuantas));
	return Array.from({ length: cuantas }, (_, i) => centro + (i - (cuantas - 1) / 2) * paso);
}

/** El ángulo al que hay que girar para acabar en `hasta` por el camino corto. Puede pasar de 360. */
export function caminoCorto(desde: number, hasta: number): number {
	const giro = ((((hasta - desde) % 360) + 540) % 360) - 180;
	return desde + giro;
}

/** Los dientes del trinquete que se recorren: uno por cada marca de la esfera, que tiene 100. */
export const dientes = (giro: number): number => Math.max(1, Math.round(Math.abs(giro) / 3.6));

/** Un punto a `radio` del centro. */
export function polar(radio: number, grados: number): [x: number, y: number] {
	const a = ((grados - 90) * Math.PI) / 180;
	return [redondo(radio * Math.cos(a)), redondo(radio * Math.sin(a))];
}

const redondo = (n: number) => Math.round(n * 100) / 100;
