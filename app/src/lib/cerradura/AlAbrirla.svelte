<script lang="ts">
	// La caja fuerte que se abre al girar la manivela (P13). Se pone en cuanto la caja está lista, sin que se
	// vea: así los fotogramas se descargan mientras se lee el resultado, y se abre al momento.
	import Apertura from '#lib/caja/Apertura.svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';

	interface Props {
		abriendo: boolean;
		/** La apertura completa, la de la caja del distrito. Las demás tienen la corta. */
		entera?: boolean;
		alSaltar: () => void;
	}

	let { abriendo, entera = false, alSaltar }: Props = $props();

	// También se salta con Escape o tocando en cualquier sitio. Se empieza a escuchar un momento después: si no,
	// la propia pulsación de «Girar la manivela» llegaría aquí y se la saltaría.
	$effect(() => {
		if (!abriendo) return;
		const oyentes = new AbortController();
		const { signal } = oyentes;
		const espera = setTimeout(() => {
			addEventListener('click', () => alSaltar(), { signal });
			addEventListener('keydown', (e) => e.key === 'Escape' && alSaltar(), { signal });
		});
		return () => {
			clearTimeout(espera);
			oyentes.abort();
		};
	});
</script>

<div hidden={!abriendo}>
	<Apertura
		modo={ajustes.resuelto?.tema ?? 'noche'}
		movimiento={ajustes.resuelto?.movimiento ?? 'completo'}
		version={entera ? 'completa' : 'corta'}
		{abriendo}
	/>
</div>
{#if abriendo}
	<p>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--secundario">Saltar la animación</button>
	</p>
{/if}

<style>
	p {
		display: flex;
		justify-content: center;
		max-width: none;
		margin: var(--esp-4) 0 0;
	}
</style>
