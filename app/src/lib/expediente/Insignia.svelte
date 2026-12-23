<script lang="ts">
	// Una insignia de solapa esmaltada (ART-I01, plan 5.6.4): aro de metal, campo de esmalte, dibujo grabado y un
	// único brillo. La forma dice la categoría y la marca del aro, el metal (canon K104): liso el hierro, un filete
	// el latón, moleteada la plata y doble filete con una estrella el pan de oro. La que falta es un hueco hundido.
	import '#lib/caja/materiales.css';
	import { ICONOS } from '#lib/interfaz/iconos.ts';
	import type { VistaInsignia } from '#lib/nucleo/motor.ts';
	import { emblema } from './insignias.ts';

	let { insignia, tam = 64 }: { insignia: VistaInsignia; tam?: number } = $props();

	const id = $props.id();
	const FORMAS = {
		escudo: 'M32 4 56 11V32C56 46 46 56 32 61 18 56 8 46 8 32V11Z',
		circulo: 'M32 4A28 28 0 1 1 32 60 28 28 0 1 1 32 4Z',
		rombo: 'M32 2 62 32 32 62 2 32Z'
	};
	const forma = $derived(
		insignia.categoria === 'distritos'
			? 'escudo'
			: insignia.categoria === 'secretos'
				? 'rombo'
				: 'circulo'
	);
	const tenida = $derived(insignia.conseguida !== null);
	/** El dibujo se encoge en el rombo, que tiene menos sitio. */
	const escala = $derived(forma === 'rombo' ? 1 : 1.2);
	/** El filete y las estrías siguen el borde: son la misma forma, más pequeña. */
	const menor = (k: number) => `translate(${32 * (1 - k)} ${32 * (1 - k)}) scale(${k})`;
</script>

<svg
	class={[insignia.metal, insignia.categoria, { tenida }]}
	viewBox="0 0 64 64"
	style:width={`${tam / 16}rem`}
	aria-hidden="true"
	focusable="false"
>
	{#if tenida}
		<defs>
			<linearGradient id="{id}-aro" x1="0" y1="0" x2=".3" y2="1">
				<stop offset="0" stop-color="var(--claro)" />
				<stop offset=".5" stop-color="var(--medio)" />
				<stop offset="1" stop-color="var(--oscuro)" />
			</linearGradient>
			<clipPath id="{id}-campo"><path d={FORMAS[forma]} transform={menor(0.76)} /></clipPath>
		</defs>
		<path class="sombra" d={FORMAS[forma]} transform="translate(0 2)" />
		<path d={FORMAS[forma]} fill="url(#{id}-aro)" stroke="var(--oscuro)" />
		{#if insignia.metal === 'plata'}
			<path class="estrias" d={FORMAS[forma]} transform={menor(0.88)} />
		{:else if insignia.metal !== 'hierro'}
			<path class="filete" d={FORMAS[forma]} transform={menor(insignia.metal === 'laton' ? 0.88 : 0.92)} />
			{#if insignia.metal === 'pan_de_oro'}
				<path class="filete" d={FORMAS[forma]} transform={menor(0.83)} />
			{/if}
		{/if}
		<path class="campo" d={FORMAS[forma]} transform={menor(0.76)} />
		<g clip-path="url(#{id}-campo)"><path class="brillo" d="M4 4H30L14 60H4Z" /></g>
		<g class="dibujo" transform="translate({32 - 12 * escala} {32 - 12 * escala}) scale({escala})">
			<!-- eslint-disable-next-line svelte/no-at-html-tags -->
			{@html ICONOS[emblema(insignia)]}
		</g>
		{#if insignia.metal === 'pan_de_oro'}
			<path class="estrella" d="M32 1l1.8 3.7 4.1.5-3 2.8.8 4L32 10l-3.7 2 .8-4-3-2.8 4.1-.5Z" />
		{/if}
	{:else}
		<path class="hueco" d={FORMAS[forma]} />
		{#if insignia.texto}
			<path class="silueta" d={FORMAS[forma]} transform={menor(0.84)} />
		{:else}
			<text x="32" y="41">?</text>
		{/if}
	{/if}
</svg>

<style>
	svg {
		display: block;
		flex: none;
		height: auto;
		--claro: var(--metal-claro);
		--medio: var(--metal);
		--oscuro: var(--metal-sombra);
		--esmaltado: var(--granate);
	}
	.hierro {
		--claro: var(--hierro-luz);
		--medio: var(--hierro);
		--oscuro: var(--hierro-sombra);
	}
	.plata {
		--claro: #f4f7f6;
		--medio: #b9c4c1;
		--oscuro: #6c7a77;
	}
	.pan_de_oro {
		--claro: color-mix(in oklab, var(--pan-de-oro), white 45%);
		--medio: var(--pan-de-oro);
		--oscuro: color-mix(in oklab, var(--pan-de-oro), black 45%);
	}
	.distritos {
		--esmaltado: #1f6b52;
	}
	.maestria,
	.exploracion,
	.curiosidad {
		--esmaltado: #1f4e79;
	}
	.sombra {
		fill: rgb(0 0 0 / 0.4);
	}
	.filete {
		fill: none;
		stroke: var(--oscuro);
		stroke-width: 1.2;
	}
	.estrias {
		fill: none;
		stroke: var(--oscuro);
		stroke-width: 4.5;
		stroke-dasharray: 1.1 1.5;
	}
	.campo {
		fill: var(--esmaltado);
		stroke: var(--oscuro);
		stroke-width: 1.4;
	}
	.brillo {
		fill: rgb(255 255 255 / 0.13);
	}
	.dibujo {
		fill: none;
		stroke: #f6ead0;
		stroke-width: 1.75;
		stroke-linecap: round;
		stroke-linejoin: round;
		color: #f6ead0;
	}
	.estrella {
		fill: var(--claro);
		stroke: var(--oscuro);
		stroke-width: 0.8;
	}
	.hueco {
		fill: rgb(0 0 0 / 0.32);
		stroke: rgb(255 255 255 / 0.1);
	}
	.silueta {
		fill: none;
		stroke: var(--terciopelo-hueco);
		stroke-width: 2.2;
		stroke-dasharray: 5 4;
	}
	text {
		fill: var(--terciopelo-hueco);
		font: 700 26px var(--fuente-titulos);
		text-anchor: middle;
	}
</style>
