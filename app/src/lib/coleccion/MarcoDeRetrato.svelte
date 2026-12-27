<script lang="ts">
	// Un retrato con su marco (plan 3.11.2). Sin ninguno puesto, la foto lleva solo un filo. Es un adorno: el nombre del
	// marco va siempre al lado.
	import type { Snippet } from 'svelte';
	import { MARCOS } from './marcos.ts';

	interface Props {
		id?: string;
		/** El retrato. Sin él, se ve la pared de detrás. */
		children?: Snippet;
	}

	let { id, children }: Props = $props();

	const dibujo = $derived(id === undefined ? undefined : MARCOS[id]);
</script>

<div class={['retrato', { enmarcado: dibujo !== undefined }]} data-marco={dibujo && id}>
	<div class="foto"><div class="busto">{@render children?.()}</div></div>
	{#if dibujo !== undefined}
		<svg viewBox="0 0 120 120" aria-hidden="true" focusable="false">
			<!-- Los dibujos salen de una lista fija nuestra. -->
			<!-- eslint-disable-next-line svelte/no-at-html-tags -->
			{@html dibujo}
		</svg>
	{/if}
</div>

<style>
	.retrato {
		position: relative;
		width: 100%;
		aspect-ratio: 1;
	}
	.foto {
		position: absolute;
		inset: 3px;
		display: grid;
		align-items: end;
		overflow: hidden;
		background: linear-gradient(160deg, rgb(255 255 255 / 0.22), transparent 55%), var(--cardenillo);
		box-shadow:
			0 0 0 3px var(--esmalte),
			0 0 0 4px var(--borde);
		color: var(--tinta-esfera);
	}
	/* La silueta deja aire por abajo: aquí, los hombros llegan hasta el borde. */
	.busto {
		translate: 0 6.5%;
	}
	/* La ventana, y un pelo por debajo del marco para que no asome la pared. */
	.enmarcado .foto {
		inset: 17.5%;
		box-shadow: none;
	}
	svg {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		overflow: visible;
		filter: drop-shadow(0 2px 1px rgb(0 0 0 / 0.35)) drop-shadow(0 5px 6px rgb(0 0 0 / 0.3));
	}
</style>
