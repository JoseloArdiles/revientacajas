// El reloj del juego. El núcleo no tiene: recibe minutos locales contados desde aquí.

/** Época fija del juego. */
const EPOCA = new Date(2026, 0, 1).getTime();

/** Minutos locales desde la época, como los espera `despachar(accion, ahora)`. */
export function minutosAhora(ahora = new Date()): number {
	const local = ahora.getTime() - ahora.getTimezoneOffset() * 60_000;
	const epocaLocal = EPOCA - new Date(EPOCA).getTimezoneOffset() * 60_000;
	return Math.floor((local - epocaLocal) / 60_000);
}

/** La fecha de un día de juego, que es como el núcleo cuenta los días. */
export function fechaDelDia(dia: number): Date {
	return new Date(2026, 0, 1 + dia);
}
