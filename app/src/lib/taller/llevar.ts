// «Probarlo en el taller»: el programa de una rueda que se lleva a la práctica libre. Va de una pantalla a otra y no se
// guarda: si se cierra el juego por el camino, no se pierde nada de quien juega.

export interface Llevado {
	codigo: string;
	/** El reto del que sale. */
	titulo: string;
	/** A dónde se vuelve. */
	volver: string;
}

let esperando: Llevado | undefined;

export const llevar = (programa: Llevado) => {
	esperando = programa;
};

/** Lo que ha llegado, una sola vez. */
export function recoger(): Llevado | undefined {
	const llega = esperando;
	esperando = undefined;
	return llega;
}
