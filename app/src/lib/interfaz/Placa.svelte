<script lang="ts">
	// La placa de latón atornillada (CMP-22): el título de cada pantalla, que es su `<h1>`.
	//
	// Al llegar desde otra pantalla, el foco va al título: así el lector de pantalla dice dónde se está y la
	// tecla Tab sigue desde arriba. Al abrir el juego no se toca: el navegador ya empieza por el principio.
	import { afterNavigate } from '$app/navigation';
	import Chapa from './Chapa.svelte';

	let { titulo, detalle }: { titulo: string; detalle?: string } = $props();

	let encabezado: HTMLHeadingElement;

	afterNavigate(({ from, to, type, shallow }) => {
		if (type !== 'enter' && !shallow && from?.route.id !== to?.route.id) encabezado.focus();
	});
</script>

<div class="placa">
	<Chapa />
	<h1 bind:this={encabezado} tabindex="-1">{titulo}</h1>
	{#if detalle}<p>{detalle}</p>{/if}
</div>

<style>
	.placa {
		position: relative;
		/* Para que la chapa, que va detrás con `z-index: -1`, no se meta detrás de la página. */
		isolation: isolate;
		display: inline-flex;
		flex-direction: column;
		justify-content: center;
		min-width: 0;
		padding: 11px 40px 13px;
		color: var(--sobre-placa);
	}
	/* El anillo, alrededor de la placa entera: pegado al título taparía el detalle. */
	.placa:has(h1:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: var(--foco-separacion);
	}
	h1:focus-visible {
		outline: none;
	}
	h1 {
		margin: 0;
		font-size: 1.5rem;
		font-weight: 700;
		line-height: 1.25;
	}
	p {
		margin: 0;
		font-size: 1rem;
		font-weight: 500;
		line-height: 1.25;
	}
	@media (max-width: 599px) {
		.placa {
			padding-inline: 34px;
		}
		h1 {
			font-size: 1.25rem;
		}
	}
</style>
