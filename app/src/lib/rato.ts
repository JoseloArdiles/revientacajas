/**
 * Espera a que lo que hay en la página esté pintado y el navegador no tenga nada que hacer: es el momento de traer lo
 * que hará falta después. `margen` son los milisegundos que se dejan, además, para que se termine de pintar: en un
 * móvil, una pantalla nueva puede tardar unas décimas. Dos segundos como mucho, también con la ventana escondida, que
 * no pinta nada.
 */
export const cuandoHayaUnRato = (margen = 0): Promise<unknown> =>
	new Promise((ya) => {
		setTimeout(ya, 2000);
		const libre = () => {
			// Safari todavía no tiene `requestIdleCallback`.
			if ('requestIdleCallback' in globalThis) requestIdleCallback(ya);
			else ya(undefined);
		};
		// El segundo cuadro no empieza hasta que el primero está hecho.
		requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(libre, margen)));
	});
