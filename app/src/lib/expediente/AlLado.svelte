<script lang="ts">
	// El detalle de lo que se elige en una lista: al lado si cabe y, en una pantalla estrecha, delante.
	import type { Snippet } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';

	interface Props {
		/** Lo que se ha elegido. Sin nada, al lado va `vacio`. */
		titulo: string | undefined;
		lista: Snippet;
		detalle: Snippet;
		vacio: Snippet;
		alCerrar: () => void;
		/** El detalle se lleva casi todo el sitio: para leer código (`medio`) o una lámina, que ya lleva su título. */
		ancho?: 'medio' | 'lamina';
		/** Si no cabe al lado, ocupa el sitio de la lista en vez de ponerse delante. */
		enSitio?: boolean;
	}
	let { titulo, lista, detalle, vacio, alCerrar, ancho, enSitio = false }: Props = $props();

	const CABE = 800;
	const pantalla = new MediaQuery(`min-width: ${CABE + 48}px`, true);
	// Se mira lo que mide su hueco y no la pantalla: el Cuaderno también se abre en un panel estrecho.
	let mide = $state(0);
	const cabe = $derived(mide === 0 ? pantalla.current : mide >= CABE);
	const id = $props.id();
</script>

<div class={['sitio', ancho, { cabe }]} bind:clientWidth={mide}>
	{#if cabe || !enSitio || !titulo}<div class="lista">{@render lista()}</div>{/if}
	{#if cabe}
		<section class="detalle" aria-labelledby={titulo ? id : undefined}>
			{#if titulo}
				<!-- La lámina ya lleva su título escrito. -->
				<h2 {id} class={{ 'solo-lector': ancho === 'lamina' }}>{titulo}</h2>
				{@render detalle()}
			{:else}
				{@render vacio()}
			{/if}
		</section>
	{:else if enSitio}
		{#if titulo}
			<section class="suelta" aria-labelledby={id}>
				<!-- svelte-ignore a11y_autofocus -->
				<button class="boton boton--secundario" autofocus onclick={alCerrar}>
					<Icono nombre="atras" tam={20} />Volver a la lista
				</button>
				<h2 {id} class={{ 'solo-lector': ancho === 'lamina' }}>{titulo}</h2>
				{@render detalle()}
			</section>
		{/if}
	{:else}
		<Dialogo abierto={!!titulo} titulo={titulo ?? ''} ancho={ancho === 'lamina' ? 'largo' : 'corto'} {alCerrar}>
			{@render detalle()}
			{#snippet botones()}
				<!-- svelte-ignore a11y_autofocus -->
				<button class="boton boton--secundario" autofocus onclick={alCerrar}>Volver a la lista</button>
			{/snippet}
		</Dialogo>
	{/if}
</div>

<style>
	.sitio {
		display: grid;
		gap: var(--esp-5);
		align-items: start;
	}
	.lista {
		min-width: 0;
	}
	.detalle {
		position: sticky;
		top: var(--esp-4);
		max-height: calc(100dvh - 2 * var(--esp-4));
		padding: var(--esp-5);
		overflow: auto;
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	.suelta {
		min-width: 0;
	}
	.suelta .boton {
		margin-bottom: var(--esp-4);
	}
	.cabe {
		grid-template-columns: minmax(0, 1fr) minmax(22rem, 0.5fr);
	}
	.cabe.medio {
		grid-template-columns: minmax(0, 24rem) minmax(0, 1fr);
	}
	.cabe.lamina {
		grid-template-columns: 16rem minmax(0, 1fr);
	}
</style>
