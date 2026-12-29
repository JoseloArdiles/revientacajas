<script lang="ts">
	// Una insignia de solapa esmaltada (ART-I01, plan 5.6.4): aro de metal, campo de esmalte, dibujo grabado y un
	// único brillo. La forma dice la categoría y la marca del aro, el metal (canon K104): liso el hierro, un filete
	// el latón, moleteada la plata y doble filete con una estrella el pan de oro. La que falta es un hueco hundido
	// con su dibujo apenas marcado en el fondo; la secreta, un hueco con «?», que no delata nada.
	import '#lib/caja/materiales.css';
	import { ICONOS } from '#lib/interfaz/iconos.ts';
	import type { VistaInsignia } from '#lib/nucleo/motor.ts';
	import { EMBLEMAS } from './emblemas.ts';
	import { generico } from './insignias.ts';

	interface Props {
		insignia: Pick<VistaInsignia, 'id' | 'categoria' | 'metal' | 'texto' | 'conseguida'>;
		tam?: number;
		/** Recién ganada: al aparecer, el brillo cruza el esmalte una vez. */
		nueva?: boolean;
	}
	let { insignia, tam = 64, nueva = false }: Props = $props();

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
	/** Con poco sitio, el aro es más fino y el dibujo, más grande: es lo que se reconoce. */
	const chica = $derived(tam < 44);
	const campo = $derived(chica ? 0.84 : 0.77);
	const dibujo = $derived(EMBLEMAS[insignia.id]);
	/** El centro del escudo queda algo por encima del medio. */
	const centro = $derived(
		`translate(32 ${forma === 'escudo' ? 30 : 32}) scale(${!tenida ? 0.92 : chica ? 1.1 : 1})`
	);
	/** El filete y las estrías siguen el borde: son la misma forma, más pequeña. */
	const menor = (k: number) => `translate(${32 * (1 - k)} ${32 * (1 - k)}) scale(${k})`;
</script>

<!-- Los dibujos salen de listas fijas nuestras. -->
{#snippet grabado()}
	{#if dibujo}
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		<g class="dibujo" transform={centro}>{@html dibujo}</g>
	{:else}
		<g class="generico" transform="{centro} translate(-14.4 -14.4) scale(1.2)">
			<!-- eslint-disable-next-line svelte/no-at-html-tags -->
			{@html ICONOS[generico(insignia.categoria)]}
		</g>
	{/if}
{/snippet}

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
			<clipPath id="{id}-campo"><path d={FORMAS[forma]} transform={menor(campo)} /></clipPath>
		</defs>
		<path class="sombra" d={FORMAS[forma]} transform="translate(0 2)" />
		<path class="aro" d={FORMAS[forma]} fill="url(#{id}-aro)" />
		{#if insignia.metal === 'plata'}
			<path class="estrias" pathLength="170" d={FORMAS[forma]} transform={menor(chica ? 0.92 : 0.885)} />
		{:else if insignia.metal !== 'hierro'}
			<path class="filete" d={FORMAS[forma]} transform={menor(chica || insignia.metal === 'pan_de_oro' ? 0.92 : 0.885)} />
			{#if insignia.metal === 'pan_de_oro' && !chica}
				<path class="filete" d={FORMAS[forma]} transform={menor(0.84)} />
			{/if}
		{/if}
		<path class="campo" d={FORMAS[forma]} transform={menor(campo)} />
		<g class="luces" clip-path="url(#{id}-campo)">
			<path class="borde" d={FORMAS[forma]} transform="{menor(campo)} translate(0 2.4)" />
			<path class="brillo" d="M4 4H30L14 60H4Z" />
		</g>
		{@render grabado()}
		{#if nueva}
			<g class="luces" clip-path="url(#{id}-campo)"><path class="destello" d="M-6 0H8L-8 64H-22Z" /></g>
		{/if}
		{#if insignia.metal === 'pan_de_oro'}
			<path class="estrella" d="M32 1l1.8 3.7 4.1.5-3 2.8.8 4L32 10l-3.7 2 .8-4-3-2.8 4.1-.5Z" />
		{/if}
	{:else}
		<path class="hueco" d={FORMAS[forma]} />
		{#if insignia.texto}
			<path class="silueta" d={FORMAS[forma]} transform={menor(0.86)} />
			{@render grabado()}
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
		--esmaltado: #7a1f2b;
		--marfil: #f6ead0;
		/* El segundo tono del dibujo: el metal del aro, que en el hierro se aclara para que se distinga. */
		--segundo: var(--medio);
	}
	.hierro {
		--claro: var(--hierro-luz);
		--medio: var(--hierro);
		--oscuro: var(--hierro-sombra);
		--segundo: var(--hierro-luz);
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
	.aro {
		stroke: var(--oscuro);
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
		/* Sesenta y ocho, en cualquier forma: así no se juntan dos donde se cierra. */
		stroke-dasharray: 1.1 1.4;
	}
	.campo {
		fill: var(--esmaltado);
		stroke: var(--oscuro);
		stroke-width: 1.4;
	}
	/* El esmalte queda hundido en su aro: el canto de arriba le hace sombra. */
	.borde {
		fill: none;
		stroke: rgb(0 0 0 / 0.28);
		stroke-width: 5;
	}
	.brillo {
		fill: rgb(255 255 255 / 0.1);
	}
	.dibujo {
		--tono: var(--marfil);
		filter: drop-shadow(0 1px 0 rgb(0 0 0 / 0.3));
	}
	/* Los dibujos de `emblemas.ts`: manchas con las puntas suavizadas, y las letras que las cambian. */
	.dibujo :global(:is(path, circle)) {
		fill: var(--tono);
		stroke: var(--tono);
		stroke-width: 0.8;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.dibujo :global(.b) {
		--tono: var(--segundo);
	}
	.dibujo :global(.c) {
		--tono: var(--esmaltado);
	}
	.dibujo :global(.r) {
		paint-order: stroke;
		stroke: var(--esmaltado);
		stroke-width: 3;
	}
	.dibujo :global(.l) {
		fill: none;
		stroke-width: 2.5;
	}
	.dibujo :global(.d) {
		fill: none;
		stroke-width: 3.6;
		stroke-linecap: butt;
	}
	.dibujo :global(.f) {
		stroke-width: 1.6;
	}
	.dibujo :global(.g) {
		stroke-width: 3.6;
	}
	.dibujo :global(.m) {
		stroke-width: 4.2;
	}
	.dibujo :global(.x) {
		stroke-width: 5.2;
	}
	.dibujo :global(.y) {
		stroke-width: 7.4;
	}
	.generico {
		fill: none;
		stroke: var(--marfil);
		stroke-width: 1.75;
		stroke-linejoin: round;
		color: var(--marfil);
	}
	.estrella {
		fill: var(--claro);
		stroke: var(--oscuro);
		stroke-width: 0.8;
	}
	.hueco {
		fill: var(--esmaltado);
		stroke: rgb(255 255 255 / 0.1);
	}
	.silueta {
		fill: none;
		stroke: var(--terciopelo-hueco);
		stroke-width: 1.6;
		stroke-dasharray: 4 3.4;
		opacity: 0.75;
	}
	svg:not(.tenida) {
		--marfil: color-mix(in oklab, var(--terciopelo-hueco), var(--terciopelo) 30%);
		--segundo: color-mix(in oklab, var(--terciopelo-hueco), var(--terciopelo) 58%);
		--esmaltado: color-mix(in oklab, var(--terciopelo), black 32%);
	}
	svg:not(.tenida) .dibujo {
		filter: none;
	}
	text {
		fill: var(--terciopelo-hueco);
		font: 700 26px var(--fuente-titulos);
		text-anchor: middle;
	}
	.destello {
		fill: rgb(255 255 255 / 0.55);
		translate: 100px;
		animation: cruzar 900ms 350ms ease-in-out backwards;
	}
	@keyframes cruzar {
		from {
			translate: 0;
		}
	}
	:global(:root[data-movimiento='reducido']) .destello {
		animation: none;
	}
	/* Con contraste alto, colores planos y los bordes del color del texto. */
	:global(:root[data-contraste='alto']) svg {
		--marfil: #fff;
		--segundo: #fff;
	}
	:global(:root[data-contraste='alto']) :is(.luces, .sombra) {
		display: none;
	}
	:global(:root[data-contraste='alto']) :is(.hueco, .silueta) {
		stroke: currentColor;
		opacity: 1;
	}
	@media (forced-colors: active) {
		.hueco {
			stroke: CanvasText;
		}
	}
</style>
