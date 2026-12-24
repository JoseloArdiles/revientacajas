<script lang="ts">
	// Un pañuelo tendido en la varilla del puesto con dos pinzas. Es un dibujo: su nombre va siempre al lado.
	import Estampado from './Estampado.svelte';
	import { telaDe } from './puesto.svelte.ts';

	let { cual }: { cual: string } = $props();

	const id = $props.id();
	const TELA = 'M8 11C22 17 35 8 50 12S79 16 92 10C89 36 93 62 90 88 76 83 64 92 50 88S23 84 10 90C13 63 7 37 8 11Z';
	/** El dobladillo sigue el borde, un poco más adentro. */
	const DOBLADILLO = 'translate(5 5) scale(.9)';
</script>

<svg viewBox="0 0 100 100" aria-hidden="true" focusable="false">
	<defs>
		<Estampado id="{id}-tela" tela={telaDe(cual, true)} />
		<linearGradient id="{id}-pliegues">
			<stop offset="0" stop-color="#000" stop-opacity=".3" />
			<stop offset=".11" stop-color="#fff" stop-opacity=".14" />
			<stop offset=".27" stop-color="#000" stop-opacity=".2" />
			<stop offset=".42" stop-color="#fff" stop-opacity=".2" />
			<stop offset=".6" stop-color="#000" stop-opacity=".22" />
			<stop offset=".76" stop-color="#fff" stop-opacity=".16" />
			<stop offset="1" stop-color="#000" stop-opacity=".34" />
		</linearGradient>
	</defs>
	<path class="sombra" d={TELA} transform="translate(2.5 4)" />
	<path d={TELA} fill="url(#{id}-tela)" />
	<path d={TELA} fill="url(#{id}-pliegues)" />
	<path class="dobladillo" d={TELA} transform={DOBLADILLO} />
	{#each [13, 87] as x (x)}
		<g class="pinza"><rect x={x - 3} y="1" width="6" height="19" rx="1.5" /><path d="M{x - 3} 9.5h6" /></g>
	{/each}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
		overflow: visible;
	}
	.sombra {
		fill: rgb(0 0 0 / 0.34);
	}
	.dobladillo {
		fill: none;
		stroke: rgb(255 255 255 / 0.4);
		stroke-width: 0.9;
		stroke-dasharray: 3 2.2;
	}
	.pinza rect {
		fill: var(--placa);
		stroke: var(--placa-canto);
	}
	.pinza path {
		stroke: var(--placa-canto);
		stroke-width: 1.4;
	}
</style>
