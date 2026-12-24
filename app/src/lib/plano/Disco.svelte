<script lang="ts">
	// El disco de una parada (ART-U15): el número y, alrededor, un anillo con una muesca por caja. Cada estado se
	// distingue por la forma y no solo por el color (plan 4.5.1):
	// - terminada: el anillo entero y un filete de latón alrededor del número;
	// - la actual: relleno de latón;
	// - abierta: contorno firme y las muescas vacías;
	// - convalidada: como abierta, con un sello redondo al lado;
	// - cerrada: a trazos;
	// - sin servicio: a trazos y con una tablilla colgada, que lleva una raya.
	// Es solo el dibujo: quien lo usa escribe al lado lo que significa.
	import type { Parada, VistaParada } from '#lib/nucleo/motor.ts';

	interface Props {
		parada: Parada;
		estado: VistaParada['estado'];
		/** Es donde se está. */
		actual?: boolean;
		/** Las cajas de la parada y cuántas están abiertas. */
		cajas?: number;
		abiertas?: number;
	}

	let { parada, estado, actual = false, cajas = 4, abiertas = 0 }: Props = $props();

	const cerrada = $derived(estado === 'bloqueada' || estado === 'sin_servicio');
	/** Las muescas de las cajas abiertas: el anillo mide 10 por caja, 8 de latón y 2 de hueco. */
	const llenas = $derived('8 2 '.repeat(abiertas) + '0 999');
</script>

<svg class={['disco', estado, { actual, cerrada }]} viewBox="0 0 64 64" aria-hidden="true" focusable="false">
	<circle class="base" cx="32" cy="32" r="31" />
	{#if cerrada}
		<circle class="trazos" cx="32" cy="32" r="27" pathLength="48" stroke-dasharray="1.6 2.4" />
	{:else}
		<g transform="rotate(-81 32 32)">
			<circle class="muescas" cx="32" cy="32" r="27" pathLength={cajas * 10} stroke-dasharray="8 2" />
			<circle class="llenas" cx="32" cy="32" r="27" pathLength={cajas * 10} stroke-dasharray={llenas} />
		</g>
	{/if}
	<circle class="esfera" cx="32" cy="32" r="20" />
	{#if parada === 'banco'}
		<path class="estrella" d="M32 19.5L35.7 27.6 44.5 28.6 38 34.5 39.7 43.2 32 38.9 24.3 43.2 26 34.5 19.5 28.6 28.3 27.6Z" />
	{:else}
		<text x="32" y="39.3">{parada}</text>
	{/if}
	{#if estado === 'convalidada'}
		<circle class="sello" cx="53" cy="12" r="10" /><path class="visto" d="M48.5 12L52 15.5L58 8.5" />
	{:else if estado === 'sin_servicio'}
		<path class="cordel" d="M41 53L51 44L61 53" />
		<path class="tablilla" d="M38 52H64V64H38Z" /><path class="raya" d="M44 58H58" />
	{/if}
</svg>

<style>
	.disco {
		display: block;
		width: 3rem;
		height: 3rem;
		overflow: visible;
	}
	/* Tapa la vía, que pasa por debajo. */
	.base {
		fill: var(--fondo-del-disco, var(--esmalte-alto));
	}
	circle,
	path {
		fill: none;
		stroke: var(--laton);
	}
	.base {
		stroke: none;
	}
	.muescas {
		stroke: var(--borde);
		stroke-width: 1.8;
	}
	.llenas {
		stroke-width: 6;
	}
	.trazos {
		stroke: var(--borde);
		stroke-width: 1.8;
	}
	.esfera {
		fill: var(--esmalte);
		stroke: var(--texto);
		stroke-width: 2.4;
	}
	text {
		fill: var(--texto);
		font-family: var(--fuente-titulos);
		font-size: 21px;
		font-weight: 700;
		text-anchor: middle;
	}
	.estrella {
		fill: var(--texto);
		stroke: none;
	}
	.terminada .esfera {
		stroke: var(--laton);
		stroke-width: 3;
	}
	.actual .esfera {
		fill: var(--laton);
		stroke: var(--laton);
	}
	.actual text {
		fill: var(--sobre-laton);
	}
	.actual .estrella {
		fill: var(--sobre-laton);
	}
	.cerrada .esfera {
		fill: none;
		stroke: var(--borde);
		stroke-width: 1.8;
		stroke-dasharray: 4 3;
	}
	.cerrada text {
		fill: var(--texto-tenue);
	}
	.cerrada .estrella {
		fill: var(--texto-tenue);
	}
	.sello {
		fill: var(--laton);
		stroke: var(--fondo-del-disco, var(--esmalte-alto));
		stroke-width: 2;
	}
	.visto {
		stroke: var(--sobre-laton);
		stroke-width: 3;
	}
	.cordel {
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.tablilla {
		fill: var(--papel);
		stroke: var(--borde);
		stroke-width: 1.8;
	}
	.raya {
		stroke: var(--texto-tenue);
		stroke-width: 3;
	}
</style>
