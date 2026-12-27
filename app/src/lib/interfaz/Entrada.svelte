<script lang="ts">
	// Una entrada del menú de la portada: su icono, adónde lleva y una línea que dice qué hay allí. La principal es la
	// chapa de latón, y no lleva icono.
	import Icono from './Icono.svelte';
	import type { NombreIcono } from './iconos.ts';

	interface Props {
		href: string;
		icono: NombreIcono;
		titulo: string;
		nota?: string;
		principal?: boolean;
	}
	let { href, icono, titulo, nota, principal = false }: Props = $props();
</script>

{#if principal}
	<a class="golpe" {href}>
		<strong>{titulo}</strong>
		{#if nota}<span>{nota}</span>{/if}
	</a>
{:else}
	<a class="entrada" {href}>
		<Icono nombre={icono} />
		<span>
			<strong>{titulo}</strong>
			{#if nota}<small>{nota}</small>{/if}
		</span>
	</a>
{/if}

<style>
	a {
		display: grid;
		border-radius: var(--radio-puerta);
		text-decoration: none;
		transition:
			filter var(--dur-rapida) var(--curva-salida),
			transform var(--dur-instante) linear;
	}
	.golpe {
		padding: var(--esp-4) var(--esp-5);
		background: var(--chapa-laton);
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.42),
			0 3px 0 var(--laton-canto),
			0 14px 24px -14px var(--sombra-puerta);
		color: var(--sobre-laton);
	}
	.golpe strong {
		font-family: var(--fuente-titulos);
		font-size: 1.625rem;
		line-height: 1.2;
	}
	.entrada {
		grid-template-columns: auto minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-4);
		min-height: 3.5rem;
		padding: var(--esp-3) var(--esp-4);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
		color: var(--texto);
	}
	.entrada :global(svg) {
		color: var(--laton);
	}
	a:hover {
		filter: brightness(1.06);
	}
	a:active {
		transform: translateY(1px);
	}
	:global(:root[data-contraste='alto']) .golpe {
		box-shadow: var(--relieve-1);
	}
	small {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
