// Lo que une el mensaje de `rustc` con la ventanilla de código: al pasar por una nota se ilumina la línea de la que
// habla, y la flecha `-->` lleva a la suya. Lo pone la mesa de trabajo, que es quien tiene las ventanillas; donde no la
// hay, las notas se leen igual, pero no señalan nada.
import { getContext, setContext } from 'svelte';

/** Una línea del programa, contando desde 1. */
export interface Donde {
	archivo: string;
	linea: number;
}

export interface Senales {
	/** Ilumina esa línea en su ventanilla. Sin nada, ninguna. */
	senalar(donde?: Donde): void;
	/** Lleva la ventanilla, y el foco, a esa línea. */
	irA(donde: Donde): void;
	/** ¿Se ve ese archivo? */
	seVe(archivo: string): boolean;
}

const CLAVE = Symbol('señales');

export function ponSenales(senales: Senales) {
	setContext(CLAVE, senales);
}

export const lasSenales = (): Senales | undefined => getContext<Senales | undefined>(CLAVE);

/** ` --> src/main.rs:6:16`: qué línea señala la flecha de un mensaje. */
export function flecha(linea: string): Donde | undefined {
	const [, archivo, numero] = /^\s*-->\s(.+?):(\d+):\d+\s*$/.exec(linea) ?? [];
	return archivo && numero ? { archivo: archivo.replaceAll('\\', '/'), linea: Number(numero) } : undefined;
}
