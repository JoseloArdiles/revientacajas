// Lo que cambia entre la web y la app de escritorio (Tauri).

/** ¿Estamos dentro de la app de escritorio? */
export function esEscritorio(): boolean {
	return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Llama a un comando de la app de escritorio. Si falla, el error lleva el mensaje en español. */
export async function llamar<T>(
	comando: string,
	argumentos?: Record<string, unknown>
): Promise<T> {
	const { invoke } = await import('@tauri-apps/api/core');
	try {
		return await invoke<T>(comando, argumentos);
	} catch (e) {
		// Tauri rechaza la promesa con el texto suelto del `Err` de Rust.
		throw e instanceof Error ? e : new Error(String(e));
	}
}

/** Avisa a la app de escritorio de que el núcleo ya está cargado (sirve para medir el arranque). */
export async function avisarListo(version: string): Promise<void> {
	if (esEscritorio()) await llamar('nucleo_listo', { version });
}

/**
 * Hace `trabajo` antes de que se cierre la ventana de la app: guardar lo pendiente, por ejemplo. Si
 * tarda más de `maximo` milisegundos, se cierra igual: una app que no se deja cerrar es peor. Devuelve
 * la función que deja de hacerlo. En la web no hace nada: allí está `pagehide`.
 */
export async function antesDeCerrar(
	trabajo: () => Promise<unknown>,
	maximo = 3000
): Promise<() => void> {
	if (!esEscritorio()) return () => {};
	const { getCurrentWindow } = await import('@tauri-apps/api/window');
	return getCurrentWindow().onCloseRequested(async () => {
		const tope = new Promise((listo) => setTimeout(listo, maximo));
		await Promise.race([trabajo().catch(() => {}), tope]);
	});
}

/** «Salir del juego», en la app de escritorio. Es como cerrar la ventana: antes se guarda lo pendiente. */
export async function cerrarElJuego(): Promise<void> {
	const { getCurrentWindow } = await import('@tauri-apps/api/window');
	await getCurrentWindow().close();
}

/**
 * Hace `trabajo` cada vez que la página deja de verse. En el móvil es el último aviso antes de que el
 * sistema la cierre. Devuelve la función que deja de hacerlo.
 */
export function alOcultarse(trabajo: () => unknown): () => void {
	const mirar = () => {
		if (document.visibilityState === 'hidden') void trabajo();
	};
	document.addEventListener('visibilitychange', mirar);
	addEventListener('pagehide', mirar);
	return () => {
		document.removeEventListener('visibilitychange', mirar);
		removeEventListener('pagehide', mirar);
	};
}

// ---------------------------------------------------------------------------------------------
// Enlaces externos en la app de escritorio (plan maestro 6.10.3, spike S9).
//
// En el escritorio, un `<a href="https://...">` normal intentaría cargar esa página DENTRO de la
// ventana del juego. El backend lo impide (`on_navigation`), pero entonces el clic no haría nada.
// Así que la interfaz intercepta esos clics y pide al plugin opener que abra la dirección en el
// navegador del sistema. El backend solo acepta las direcciones de la capacidad
// (`escritorio/capabilities/predeterminada.json`): el Libro, la documentación, el Playground, el
// repositorio y rustup.rs.
// ---------------------------------------------------------------------------------------------

/**
 * Si `href` lleva fuera de la app, devuelve la dirección completa y normalizada (la que se pasa
 * al plugin opener); si es un enlace interno, `null`.
 *
 * Normalizar importa: el plugin compara el texto tal cual con patrones como
 * `https://rustup.rs/*`, y `https://rustup.rs` (sin la barra) no encajaría.
 */
export function enlaceExterno(href: string, origenDeLaApp: string): string | null {
	let url: URL;
	try {
		url = new URL(href, origenDeLaApp);
	} catch {
		return null;
	}
	if (url.protocol !== 'https:' && url.protocol !== 'http:') return null;
	return url.origin === new URL(origenDeLaApp).origin ? null : url.href;
}

/** Abre una dirección en el navegador del sistema (solo escritorio). */
export async function abrirFuera(url: string): Promise<void> {
	const { openUrl } = await import('@tauri-apps/plugin-opener');
	await openUrl(url);
}

/**
 * Empieza a interceptar los clics en enlaces externos. Devuelve la función que deja de hacerlo.
 * En la web no hace nada: allí un enlace externo es un enlace normal.
 */
export function interceptarEnlacesExternos(): () => void {
	if (!esEscritorio()) return () => {};

	function alPulsar(evento: MouseEvent) {
		// Clic principal o con la rueda (que intentaría abrir otra ventana).
		if (evento.defaultPrevented || (evento.button !== 0 && evento.button !== 1)) return;
		const enlace = (evento.target as Element | null)?.closest?.('a[href]');
		if (!(enlace instanceof HTMLAnchorElement)) return;
		const destino = enlaceExterno(enlace.getAttribute('href') ?? '', location.origin);
		if (!destino) return;
		evento.preventDefault();
		abrirFuera(destino).catch((e: unknown) => {
			// Una dirección fuera de la lista: el backend la rechaza. Es un fallo nuestro (un
			// enlace que falta en la capacidad), no del jugador.
			console.error(`No se pudo abrir ${destino} en el navegador:`, e);
		});
	}

	// En la fase de captura, antes de que SvelteKit decida si es una navegación suya.
	document.addEventListener('click', alPulsar, true);
	document.addEventListener('auxclick', alPulsar, true);
	return () => {
		document.removeEventListener('click', alPulsar, true);
		document.removeEventListener('auxclick', alPulsar, true);
	};
}
