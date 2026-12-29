<script lang="ts">
	// Una ficha de papel (CMP-13), encima de todo lo demás. Hay cuatro:
	// - `escribano`: la ficha del autómata, con su banda de «conforme» o de «no compila» y el sello del artículo;
	// - `parte`: la hoja de libreta de la inspectora, con su banda gris azulada;
	// - `nota`: una nota al margen, a lápiz, con la esquina doblada;
	// - `chuleta`: un papel que ha ido doblado en cuatro en un bolsillo.
	// Con `etiqueta`, el lector de pantalla la encuentra como una región.
	import type { Snippet } from 'svelte';
	import Sello from './Sello.svelte';

	interface Props {
		tipo?: 'escribano' | 'parte' | 'nota' | 'chuleta';
		/** Solo la del Escribano: de qué color es la banda. El sello o el texto dicen siempre lo mismo. */
		conforme?: boolean;
		/** Lo que pone el sello: «Artículo E0382». */
		sello?: string;
		etiqueta?: string;
		children: Snippet;
	}

	let { tipo = 'escribano', conforme = false, sello, etiqueta, children }: Props = $props();
</script>

<div
	class={['papel', tipo, { conforme }]}
	role={etiqueta ? 'region' : undefined}
	aria-label={etiqueta}
>
	{#if sello}
		<div class="sello"><Sello texto={sello} tono={conforme ? 'exito' : 'granate'} /></div>
	{/if}
	{@render children()}
</div>

<style>
	.papel {
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
		border-radius: var(--radio-ficha);
		background: var(--hoja);
		box-shadow: var(--ficha);
	}
	.papel::after {
		content: '';
		display: block;
		clear: both;
	}
	.papel > :global(:last-child) {
		margin-bottom: 0;
	}
	.papel > :global(:is(h2, h3, p):first-child) {
		margin-top: 0;
	}
	/* Un título que no cabe junto al sello baja entero, en vez de partirse. */
	.papel > :global(:is(h2, h3)) {
		display: flow-root;
		min-width: min-content;
		overflow-wrap: break-word;
	}
	.sello {
		float: right;
		margin: 2px 0 var(--esp-2) var(--esp-4);
	}
	.escribano {
		border-top: 6px solid var(--error);
	}
	.escribano.conforme {
		border-top-color: var(--exito);
	}
	/* El margen de una libreta: la raya doble de la izquierda. */
	.parte {
		padding-left: 2.25rem;
		border-top: 6px solid var(--info);
		background:
			linear-gradient(var(--info) 0 0) 14px 0 / 1px 100% no-repeat,
			linear-gradient(var(--info) 0 0) 18px 0 / 1px 100% no-repeat,
			var(--hoja);
	}
	/* La letra a lápiz: la del código, con su eje informal. */
	.nota {
		position: relative;
		padding: var(--esp-3) var(--esp-5) var(--esp-4) var(--esp-4);
		border-left: 6px solid var(--aviso);
		clip-path: polygon(0 0, 100% 0, 100% calc(100% - 20px), calc(100% - 20px) 100%, 0 100%);
		font-family: var(--fuente-codigo);
		font-variation-settings: 'CASL' 1;
	}
	/* La esquina doblada enseña el revés de la hoja. */
	.nota::before {
		content: '';
		position: absolute;
		right: 0;
		bottom: 0;
		width: 20px;
		height: 20px;
		background: linear-gradient(135deg, var(--luz-canto), var(--sombra-chapa) 50%);
	}
	/* Los cuatro cuartos de una hoja doblada: a cada uno le da la luz de una manera. */
	.chuleta {
		background:
			linear-gradient(90deg, transparent calc(50% - 1px), rgb(0 0 0 / 0.1) 50%, transparent calc(50% + 2px)),
			linear-gradient(transparent calc(50% - 1px), rgb(0 0 0 / 0.1) 50%, transparent calc(50% + 2px)),
			conic-gradient(
				rgb(255 255 255 / 0.035) 25%,
				rgb(0 0 0 / 0.03) 0 50%,
				transparent 0 75%,
				rgb(0 0 0 / 0.015) 0
			),
			var(--hoja);
	}
	:global(:root[data-contraste='alto']) .chuleta {
		background: var(--papel);
	}
	:global(:root[data-contraste='alto']) .nota {
		clip-path: none;
	}
	:global(:root[data-contraste='alto']) .nota::before {
		content: none;
	}
	@media (max-width: 599px) {
		.papel {
			padding-inline: var(--esp-4);
		}
		.papel.parte {
			padding-left: 2rem;
		}
	}
</style>
