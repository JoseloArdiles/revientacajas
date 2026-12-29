// Hasta dónde llegan los textos de «Lectura fácil» (plan 3.12.10). El índice dice qué paradas los tienen: aquí no se
// descarga ninguno.
import { leerIndice, type Indice } from '#lib/nucleo/indice.ts';

let indice = $state.raw<Indice>();

/** « Hay textos fáciles en 2 de las 17 paradas.», para detrás de otra frase. Nada, mientras no se sepa. */
export function hastaDondeLlegan(): string {
	if (!indice) {
		// En Ajustes se puede entrar sin haber empezado ninguna partida. Si falla, se queda sin la frase.
		leerIndice().then(
			(leido) => (indice = leido),
			() => {}
		);
		return '';
	}
	const cuantas = Object.keys(indice.textos_faciles ?? {}).length;
	const todas = indice.distritos.length;
	if (cuantas === 0) return '';
	return ` Hay textos fáciles en ${cuantas === todas ? '' : `${cuantas} de `}las ${todas} paradas.`;
}
