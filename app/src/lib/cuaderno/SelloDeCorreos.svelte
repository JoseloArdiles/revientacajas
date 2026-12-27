<script lang="ts" module>
	/** El papel con sus dientes: diez por lado corto y doce por el largo, mordidos en redondo. */
	const lado = (n: number, dientes: string) => dientes.repeat(n);
	const PAPEL = `M0 0${lado(10, 'h2a3 3 0 0 0 6 0h2')}${lado(12, 'v2a3 3 0 0 0 0 6v2')}${lado(10, 'h-2a3 3 0 0 0-6 0h-2')}${lado(12, 'v-2a3 3 0 0 0 0-6v-2')}Z`;
	/** Las rayas finas del cielo de un grabado. */
	const CIELO = Array.from({ length: 24 }, (_, i) => `M11 ${24.5 + i * 3}H89`).join('');
	/** La ventana del dibujo: con las esquinas cortadas, en arco o en óvalo. */
	const VENTANAS = [
		'M17 22H83L89 28V88L83 94H17L11 88V28Z',
		'M11 94V56A39 34 0 0 1 89 56V94Z',
		'M50 22A39 36 0 0 1 50 94 39 36 0 0 1 50 22Z'
	];
	/** Las tintas de la imprenta. La segunda tirada cambia de tinta: va tres más allá, así que nunca repite la suya. */
	const TINTAS = ['granate', 'verde', 'sepia', 'azul', 'oxido', 'oliva'];
	const DE_SEGUNDA = 3;
</script>

<script lang="ts">
	// Un sello del golpe del día, como los de los años cuarenta: papel dentado, grabado de una sola tinta, el nombre de la
	// ciudad y lo que vale. Es un dibujo: quien lo enseña dice al lado qué sello es.
	import type { Sello } from './sellos.ts';

	interface Props {
		/** Del 1 al 40. */
		numero: number;
		sello: Sello;
		/** Los de la segunda tirada van en otra tinta y con su marca encima, como los sellos habilitados. */
		segunda?: boolean;
	}

	let { numero, sello, segunda = false }: Props = $props();

	const id = $props.id();
	const tinta = $derived(TINTAS[(numero + (segunda ? DE_SEGUNDA : 0)) % TINTAS.length]);
	/** Hay dibujos que no caben en el óvalo. */
	const ventana = $derived(VENTANAS[numero % VENTANAS.length]);
</script>

<svg class={tinta} viewBox="-1 -1 102 122" aria-hidden="true" focusable="false">
	<defs><clipPath id="{id}-v"><path d={ventana} /></clipPath></defs>
	<path class="papel" d={PAPEL} />
	<path d="M6 6H94V114H6Z" />
	<path class="orla" d="M8.5 8.5H91.5V111.5H8.5Z" />
	<g clip-path="url(#{id}-v)">
		<path class="s" d="M11 22H89V94H11Z" />
		<path class="cielo" d={CIELO} />
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		<g transform="translate(50 58)">{@html sello.dibujo}</g>
	</g>
	<path class="orla" d={ventana} />
	<text x="50" y="18.5" textLength="62">CORREOS</text>
	<text x="12" y="106.5" textLength="49" class="ciudad">HERRUMBRE</text>
	<text x="88" y="108" class="valor">{sello.valor}<tspan class="cts">c</tspan></text>
	{#if segunda}
		<g class="marca" transform="translate(50 93.5) rotate(-3)">
			<path d="M-24-5.5H24V5.5H-24Z" />
			<text y="2.6" textLength="42">2.ª TIRADA</text>
		</g>
	{/if}
</svg>

<style>
	svg {
		--papel-del-sello: #fbf7e9;
		--tinta: #842b39;
		display: block;
		width: 100%;
		height: auto;
		fill: var(--tinta);
		filter: drop-shadow(0 1px 1.5px rgb(0 0 0 / 0.4));
	}
	.verde {
		--tinta: #1d5743;
	}
	.sepia {
		--tinta: #5f3d22;
	}
	.azul {
		--tinta: #1d4a72;
	}
	.oxido {
		--tinta: #8f4119;
	}
	.oliva {
		--tinta: #55501c;
	}
	.papel {
		fill: var(--papel-del-sello);
	}
	.orla,
	.cielo {
		fill: none;
		stroke: var(--papel-del-sello);
		stroke-width: 0.8;
	}
	.cielo {
		stroke: var(--tinta);
		opacity: 0.3;
	}
	text {
		fill: var(--papel-del-sello);
		font: 700 10px var(--fuente-titulos);
		text-anchor: middle;
	}
	.ciudad {
		font-size: 7.2px;
		text-anchor: start;
	}
	.valor {
		font-size: 13px;
		text-anchor: end;
	}
	.cts {
		font-size: 9px;
	}
	.marca path {
		fill: var(--papel-del-sello);
		stroke: #1b1a17;
		stroke-width: 0.9;
	}
	.marca text {
		fill: #1b1a17;
		font-size: 7px;
	}
	/* Los tonos del grabado: `sellos.ts` dice cuál es cada letra. */
	svg :global(.c) {
		fill: var(--papel-del-sello);
	}
	svg :global(.m) {
		fill: color-mix(in srgb, var(--tinta) 58%, var(--papel-del-sello));
	}
	svg :global(.s) {
		fill: color-mix(in srgb, var(--tinta) 20%, var(--papel-del-sello));
	}
	svg :global(.l) {
		fill: none;
		stroke: var(--tinta);
		stroke-width: 2.2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	svg :global(.l.c) {
		stroke: var(--papel-del-sello);
	}
	svg :global(.l.m) {
		stroke: color-mix(in srgb, var(--tinta) 58%, var(--papel-del-sello));
	}
	svg :global(.l.s) {
		stroke: color-mix(in srgb, var(--tinta) 20%, var(--papel-del-sello));
	}
	svg :global(.l.f) {
		stroke-width: 1.2;
	}
	svg :global(.l.g) {
		stroke-width: 3.6;
	}
	svg :global(.l.x) {
		stroke-width: 6.5;
	}
</style>
