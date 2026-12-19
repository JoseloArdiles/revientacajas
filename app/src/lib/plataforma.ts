// Lo que cambia entre la web y la app de escritorio (Tauri).

/** ¿Estamos dentro de la app de escritorio? */
export function esEscritorio(): boolean {
	return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Avisa a la app de escritorio de que el núcleo ya está cargado (sirve para medir el arranque). */
export async function avisarListo(version: string): Promise<void> {
	if (!esEscritorio()) return;
	const { invoke } = await import('@tauri-apps/api/core');
	await invoke('nucleo_listo', { version });
}
