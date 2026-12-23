<script lang="ts">
	// La placa de latón atornillada (CMP-22): el título de cada pantalla, que es su `<h1>`.
	//
	// Al llegar desde otra pantalla, el foco va al título: así el lector de pantalla dice dónde se está y la
	// tecla Tab sigue desde arriba. Al abrir el juego no se toca: el navegador ya empieza por el principio.
	import { afterNavigate } from '$app/navigation';

	let { titulo, detalle }: { titulo: string; detalle?: string } = $props();

	let encabezado: HTMLHeadingElement;

	afterNavigate(({ from, to, type }) => {
		if (type !== 'enter' && from?.route.id !== to?.route.id) encabezado.focus();
	});
</script>

<div class="placa">
	<h1 bind:this={encabezado} tabindex="-1">{titulo}</h1>
	{#if detalle}<p>{detalle}</p>{/if}
</div>

<style>
	.placa {
		position: relative;
		/* Para que el latón, que va en `::before` con `z-index: -1`, no se meta detrás de la página. */
		isolation: isolate;
		display: inline-flex;
		flex-direction: column;
		justify-content: center;
		min-width: 0;
		padding: 10px 44px 12px;
		color: var(--sobre-placa);
		filter: drop-shadow(0 2px 0 var(--sombra-chapa)) drop-shadow(0 8px 10px var(--sombra-hueco));
	}
	/* El latón va aparte porque se recorta con las esquinas achaflanadas, y eso cortaría el anillo de foco. */
	.placa::before {
		content: '';
		position: absolute;
		inset: 0;
		z-index: -1;
		background:
			radial-gradient(circle at 18px 50%, var(--sobre-placa) 0 3px, transparent 3.5px),
			radial-gradient(circle at calc(100% - 18px) 50%, var(--sobre-placa) 0 3px, transparent 3.5px),
			linear-gradient(180deg, rgb(255 255 255 / 0.28), transparent 46%, rgb(90 64 10 / 0.22)),
			var(--placa);
		clip-path: polygon(
			6px 0,
			calc(100% - 6px) 0,
			100% 6px,
			100% calc(100% - 6px),
			calc(100% - 6px) 100%,
			6px 100%,
			0 calc(100% - 6px),
			0 6px
		);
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
	:global(:root[data-contraste='alto']) .placa::before {
		background: var(--placa);
	}
	@media (max-width: 599px) {
		.placa {
			padding-inline: 32px;
		}
		h1 {
			font-size: 1.25rem;
		}
	}
</style>
