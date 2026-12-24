// Descargar lo que hace falta para jugar, en una conexión que va y viene.

/**
 * Una función que hace el trabajo la primera vez que se la llama, y a las demás les da el mismo resultado. Si falla, no
 * lo recuerda: la siguiente vuelve a intentarlo.
 */
export function unaVez<T>(hacer: () => Promise<T>): () => Promise<T> {
	let hecho: Promise<T> | undefined;
	return () => {
		hecho ??= hacer().catch((e: unknown) => {
			hecho = undefined;
			throw e;
		});
		return hecho;
	};
}

/** Espera a una descarga. Si se corta, lo dice en español: el navegador lo diría a su manera, y en inglés. */
export async function conRed<T>(descarga: Promise<T>): Promise<T> {
	try {
		return await descarga;
	} catch (e) {
		// Todos los navegadores avisan de los cortes así, también a media descarga.
		if (!(e instanceof TypeError)) throw e;
		throw new Error('No se ha podido descargar una parte del juego. Comprueba tu conexión.', { cause: e });
	}
}
