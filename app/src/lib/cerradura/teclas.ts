// Los atajos de una sola tecla de la cerradura (plan 4.15.5): `1` a `6` eligen, `N` no lo sé, `P` pista...

/**
 * ¿Es esta tecla un atajo? No lo es si se está escribiendo, con Ctrl o Alt (esas son del navegador) ni con un
 * diálogo delante.
 */
export function esAtajo(e: KeyboardEvent): boolean {
	if (e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey) return false;
	const donde = e.target instanceof Element ? e.target : null;
	if (donde?.closest('textarea, select, [contenteditable], dialog')) return false;
	const campo = donde?.closest('input');
	if (campo && !['radio', 'checkbox'].includes(campo.type)) return false;
	return !document.querySelector('dialog[open]');
}
