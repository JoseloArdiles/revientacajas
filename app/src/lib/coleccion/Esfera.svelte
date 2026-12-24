<script lang="ts">
	// El dial en pequeño, para ver un esmalte colgado en el puesto o elegir el que se lleva. Es el mismo del reto
	// (`Dial.svelte`) sin nada que marcar. Decorativo: el nombre del esmalte va siempre al lado.
	import '#lib/caja/materiales.css';
	import { esmalteDe } from './puesto.svelte.ts';

	interface Props {
		esmalte: string;
		/** De su color, aunque los ajustes de accesibilidad pidan otro. */
		talCual?: boolean;
	}

	let { esmalte, talCual = true }: Props = $props();

	const pintura = $derived(esmalteDe(esmalte, talCual));
</script>

<span class="esfera" aria-hidden="true">
	<span class="anillo" style:background-color={pintura.color} style:--encima={pintura.encima ?? 'none'}></span>
	<svg viewBox="-50 -50 100 100" focusable="false">
		<circle class="labio" r="30" /><circle class="cara" r="28" />
		<circle class="marcas" r="24.5" pathLength="100" stroke-dasharray=".7 1.3" stroke-width="3" />
		<circle class="marcas" r="23" pathLength="100" stroke-dasharray="1.2 8.8" stroke-width="6" />
		<path class="sombra" d="M2-22 8-5A10 10 0 1 1-4-5Z" transform="translate(1 3)" />
		<path class="aguja" d="M0-25 5.4-8.4A10 10 0 1 1-5.4-8.4Z" />
		<circle class="pomo" r="6" /><circle class="brillo" cx="-1.8" cy="-2" r="1.9" />
	</svg>
</span>

<style>
	.esfera {
		position: relative;
		display: block;
		width: 100%;
		aspect-ratio: 1;
		border-radius: 50%;
		background: conic-gradient(
			from -45deg,
			var(--metal-luz),
			var(--metal) 8%,
			var(--metal-medio) 20%,
			var(--metal-claro) 32%,
			color-mix(in oklab, var(--metal-medio), var(--metal-sombra) 55%) 50%,
			var(--metal-claro) 68%,
			var(--metal-medio) 84%,
			var(--metal-luz)
		);
		box-shadow:
			inset 0 0 0 1px var(--metal-sombra),
			0 2px 0 var(--metal-sombra),
			0 9px 12px -4px rgb(0 0 0 / 0.55);
	}
	/* El anillo es lo que se compra: aquí es más ancho que en el dial grande, para verlo bien. */
	.anillo {
		position: absolute;
		inset: 4.5%;
		border-radius: 50%;
		background:
			conic-gradient(
				from -45deg,
				rgb(255 255 255 / 0.48),
				rgb(255 255 255 / 0.05) 10%,
				rgb(0 0 0 / 0.14) 30%,
				rgb(255 255 255 / 0.16) 50%,
				rgb(0 0 0 / 0.14) 78%,
				rgb(255 255 255 / 0.05) 91%,
				rgb(255 255 255 / 0.48)
			),
			var(--encima);
		box-shadow:
			inset 0 0 0 1px rgb(0 0 0 / 0.5),
			inset 0 2px 3px rgb(0 0 0 / 0.4);
	}
	svg {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
	}
	.labio {
		fill: var(--metal);
		stroke: var(--metal-sombra);
	}
	.cara {
		fill: var(--marfil-esfera);
	}
	.marcas {
		fill: none;
		stroke: var(--tinta-esfera);
	}
	.sombra {
		fill: rgb(0 0 0 / 0.24);
	}
	.aguja {
		fill: var(--bronce);
		stroke: var(--metal);
	}
	.pomo {
		fill: var(--metal);
		stroke: var(--metal-sombra);
	}
	.brillo {
		fill: rgb(255 255 255 / 0.65);
	}
</style>
