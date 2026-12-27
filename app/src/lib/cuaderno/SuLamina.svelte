<script lang="ts">
	// El enlace a la lámina de una llave tallada, desde el llavero. En una parada a medias puede que todavía no se pueda
	// volver a ver: lo dice su distrito, que se descarga si no estaba.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { distritosDescargados, type VistaLlave } from '#lib/nucleo/motor.ts';
	import { laminasVistas, type DistritoLeido } from './cuaderno.ts';

	let { llave }: { llave: VistaLlave } = $props();

	async function buscar({ concepto, parada }: VistaLlave): Promise<string | undefined> {
		const guion = juego.indice?.conceptos.find((c) => c.id === concepto)?.guion;
		if (!guion || juego.vista?.paradas.find((p) => p.parada === parada)?.estado !== 'abierta') return guion;
		await juego.cargarParada(parada);
		const rutas = juego.indice?.distritos.find((d) => d.parada === parada)?.archivos ?? [];
		const seVe = rutas.some(({ ruta }) => {
			const datos = distritosDescargados.get(ruta);
			if (!datos) return false;
			return laminasVistas(false, JSON.parse(datos) as DistritoLeido, new Set([guion])).some((l) => l.id === guion);
		});
		return seVe ? guion : undefined;
	}
</script>

{#await buscar(llave) then guion}
	{#if guion}<a class="boton boton--texto" href="/cuaderno/laminas/{guion}">Ver la lámina paso a paso</a>{/if}
{:catch}
	<!-- Sin conexión, el apunte del Cuaderno sigue estando al lado. -->
{/await}
