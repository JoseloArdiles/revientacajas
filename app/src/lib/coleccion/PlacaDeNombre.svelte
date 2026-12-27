<script lang="ts">
	// La placa de nombre (plan 3.11.2): el alias y el rango, grabados en una chapa con su material y su dibujo. Crece
	// con lo que lleva: un alias largo pasa a otra línea antes que salirse.
	import type { Snippet } from 'svelte';
	import { PLACA_DE_SERIE, PLACAS } from './piezas.ts';
	import { puesto } from './puesto.svelte.ts';

	interface Props {
		id: string;
		alias?: string;
		/** Lo que va debajo del alias, más pequeño: el rango. */
		children?: Snippet;
		/** De su color, aunque los ajustes de accesibilidad pidan otro: así se ve qué se compra. */
		talCual?: boolean;
	}

	/** Sin alias, es la muestra que cuelga en el puesto: dos renglones sin nada escrito. */
	let { id, alias, children, talCual = false }: Props = $props();

	const cual = $derived((puesto.accesible && !talCual) || !PLACAS[id] ? PLACA_DE_SERIE : id);
	const placa = $derived(PLACAS[cual]!);
</script>

<!-- Los dibujos salen de una lista fija nuestra. -->
{#snippet adorno()}
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	<svg viewBox="0 0 24 24" aria-hidden="true" focusable="false">{@html placa.adorno}</svg>
{/snippet}

<div class={['sitio', { muestra: alias === undefined }]}>
	<div
		class={['placa', placa.corte]}
		data-placa={cual}
		style:--chapa-de-nombre={placa.color}
		style:--encima={placa.encima ?? 'none'}
		style:--canto-de-placa={placa.canto}
		style:--filete={placa.filete ?? 'transparent'}
		style:color={placa.tinta}
	>
		<span class="fondo" aria-hidden="true"></span>
		{@render adorno()}
		<div class="letras">
			{#if alias === undefined}
				<span class="renglon"></span><span class="renglon corto"></span>
			{:else}
				<p class="alias">{alias}</p>
				{#if children}<p class="debajo">{@render children()}</p>{/if}
			{/if}
		</div>
		{@render adorno()}
	</div>
</div>

<style>
	.sitio {
		container-type: inline-size;
		width: 100%;
	}
	.placa {
		position: relative;
		isolation: isolate;
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--esp-2);
		min-height: 4rem;
		padding: 12px;
		filter: drop-shadow(0 2px 0 var(--canto-de-placa)) drop-shadow(0 6px 6px var(--sombra-hueco));
	}
	/* El recorte va en el fondo: en la placa, se llevaría por delante el grueso y la sombra. */
	.fondo {
		position: absolute;
		z-index: -1;
		inset: 0;
		background: var(--encima), var(--chapa-de-nombre);
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.5),
			inset 0 -1px 0 rgb(0 0 0 / 0.3);
	}
	/* La línea grabada. */
	.fondo::before {
		content: '';
		position: absolute;
		inset: 5px;
		border: 1px solid var(--filete);
		border-radius: inherit;
	}
	.recto .fondo {
		border-radius: 5px;
	}
	.recto .fondo::before {
		border-radius: 2px;
	}
	.redondo .fondo {
		border-radius: 1.75rem;
	}
	.chaflan .fondo {
		clip-path: polygon(8px 0, calc(100% - 8px) 0, 100% 8px, 100% calc(100% - 8px), calc(100% - 8px) 100%, 8px 100%, 0 calc(100% - 8px), 0 8px);
	}
	.chaflan .fondo::before {
		clip-path: polygon(5px 0, calc(100% - 5px) 0, 100% 5px, 100% calc(100% - 5px), calc(100% - 5px) 100%, 5px 100%, 0 calc(100% - 5px), 0 5px);
	}
	/* Un cuarto de círculo menos en cada esquina. */
	.mordido .fondo {
		mask:
			radial-gradient(circle at 0 0, transparent 8px, #000 8.5px) 0 0 / 51% 51%,
			radial-gradient(circle at 100% 0, transparent 8px, #000 8.5px) 100% 0 / 51% 51%,
			radial-gradient(circle at 0 100%, transparent 8px, #000 8.5px) 0 100% / 51% 51%,
			radial-gradient(circle at 100% 100%, transparent 8px, #000 8.5px) 100% 100% / 51% 51%;
		mask-repeat: no-repeat;
	}
	.mordido .fondo::before {
		inset: 5px 11px;
		border-width: 1px 0;
		box-shadow:
			0 2.5px 0 -1.5px var(--filete),
			0 -2.5px 0 -1.5px var(--filete);
	}
	.mordido .fondo::after {
		content: '';
		position: absolute;
		inset: 11px 5px;
		border-inline: 1px solid var(--filete);
	}
	svg {
		width: 1.625rem;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.75;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.redondo > svg {
		margin-inline: 4px;
	}
	.letras {
		display: grid;
		gap: 2px;
		min-width: 0;
		text-align: center;
	}
	p {
		margin: 0;
	}
	/* La letra se ajusta al ancho de la placa: con una corta, grande; en el móvil, la que quepa. */
	.alias {
		overflow-wrap: anywhere;
		font-family: var(--fuente-titulos);
		font-size: clamp(1.125rem, 7.5cqi, 1.5rem);
		font-weight: 700;
		line-height: 1.15;
		text-wrap: balance;
	}
	.debajo {
		font-size: 1rem;
		font-weight: 600;
		line-height: 1.25;
		text-wrap: balance;
		hyphens: manual;
	}
	/* Donde no cabe un dibujo a cada lado, se quedan las letras. */
	@container (max-width: 15rem) {
		.sitio:not(.muestra) svg {
			display: none;
		}
		.sitio:not(.muestra) .placa {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	/* La muestra del puesto: pequeña y sin escribir. */
	.muestra .placa {
		gap: 5px;
		min-height: 3rem;
		padding: 9px 10px;
	}
	.muestra svg {
		width: 1.25rem;
		margin: 0;
	}
	.muestra .letras {
		gap: 5px;
		justify-items: center;
	}
	.renglon {
		width: 100%;
		height: 4px;
		border-radius: 2px;
		background: currentColor;
	}
	.corto {
		width: 62%;
		height: 3px;
		opacity: 0.7;
	}
	@media (forced-colors: active) {
		.placa {
			border: 1px solid CanvasText;
		}
	}
</style>
