// Casi todos los programas de los retos se ejecutan, como con `cargo run`. Los de La Maqueta se prueban, como con
// `cargo test`: cambia cómo se llama lo que sale en la terminal.
import { getContext, setContext } from 'svelte';

const CLAVE = Symbol('ensayo');

/** Lo pone quien enseña el reto. Es una función porque el reto cambia sin que cambie la pantalla. */
export function ponEnsayo(esEnsayo: () => boolean) {
	setContext(CLAVE, esEnsayo);
}

/** ¿Es un reto de los que se prueban? */
export function conEnsayo(): () => boolean {
	return getContext<(() => boolean) | undefined>(CLAVE) ?? (() => false);
}

/** Lo que dice `cargo test`, partido para dar color a cómo acaba cada prueba. */
export function trozosDeEnsayo(texto: string): { texto: string; como?: 'ok' | 'FAILED' }[] {
	return texto
		.split(/(?<=^test .+ \.\.\. )(ok|FAILED)$/m)
		.map((trozo) => (trozo === 'ok' || trozo === 'FAILED' ? { texto: trozo, como: trozo } : { texto: trozo }));
}
