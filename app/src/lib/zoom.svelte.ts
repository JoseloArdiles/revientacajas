// El zoom de la ventana en la app de escritorio (plan 3.12.9): Ctrl con la rueda, + o - agranda todo, además del tamaño
// del texto, y con Ctrl y 0 vuelve a su sitio. En la web no hace falta: eso ya lo hace el navegador. Aquí hay que
// hacerlo a mano porque la ventana, de serie, no trae el suyo, y así se puede apagar.
import { ajustes } from './estado/ajustes.svelte.ts';
import { otroNivel, queZoom } from './zoom.ts';

/** Cuánto hay que girar para pasar de uno a otro. Una muesca del ratón son unos 100; un panel táctil va de poco en poco. */
const UNA_MUESCA = 60;

async function poner(nivel: number): Promise<void> {
	const { getCurrentWebview } = await import('@tauri-apps/api/webview');
	await getCurrentWebview().setZoom(nivel);
}

/** Atiende a Ctrl mientras lo diga el ajuste. Si se apaga, la ventana vuelve a su tamaño. */
export function seguirElZoom(): () => void {
	return $effect.root(() => {
		$effect(() => {
			const { zoomVentana, nivelZoom } = ajustes.valores;
			poner(zoomVentana ? nivelZoom : 1).catch(console.error);
		});
		$effect(() => {
			if (!ajustes.valores.zoomVentana) return;
			let girado = 0;
			const cambiar = (hacia: 1 | -1 | 0) => {
				const nivelZoom = otroNivel(ajustes.valores.nivelZoom, hacia);
				if (nivelZoom !== ajustes.valores.nivelZoom) ajustes.cambiar({ nivelZoom });
			};
			const teclas = (e: KeyboardEvent) => {
				const hacia = queZoom(e);
				if (hacia === undefined) return;
				e.preventDefault();
				cambiar(hacia);
			};
			const rueda = (e: WheelEvent) => {
				if (!e.ctrlKey) return;
				e.preventDefault();
				girado += e.deltaY;
				if (Math.abs(girado) < UNA_MUESCA) return;
				cambiar(girado < 0 ? 1 : -1);
				girado = 0;
			};
			addEventListener('keydown', teclas);
			addEventListener('wheel', rueda, { passive: false });
			return () => {
				removeEventListener('keydown', teclas);
				removeEventListener('wheel', rueda);
			};
		});
	});
}
