<script lang="ts">
	// La cinta transportadora de la Conservera (lámina L19): un iterador, de donde salen las latas a quien las recoge.
	//
	// Arriba, montados sobre los rodillos, el estante de donde salen (con el pase o la llave que pone en la cinta cada manera
	// de recorrer), las estaciones y quien recoge. Mientras no recoge nadie, su sitio va a trazos y la cinta está parada; en
	// marcha, lleva flechas. Debajo, una fila por lata, cada una en la columna de la estación de la que sale: con ✓ si llega al
	// final, y rayada, con una ✕ y «fuera», en la de la operaria que la retira.
	import type { Nodo } from '#lib/nucleo/laminas.ts';
	import { apretado } from './medidas.ts';

	let { nodo, prefijo }: { nodo: Nodo; prefijo: string } = $props();
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
	const p = $derived(nodo.pieza.clase === 'tarjeta' ? nodo.pieza : undefined);
	const detalle = $derived(p?.detalle.join(' ') ?? '');
	/** Lo que se sube a la cinta, con el mismo dibujo que en la memoria. */
	const SALEN: Partial<Record<string, string>> = { 'pases de visita': 'ojo', 'pases de obra': 'llave-inglesa', 'con su llave': 'llave' };
	const sube = $derived(SALEN[detalle]);
	const origen = $derived(sube !== undefined || detalle === 'de aquí salen');
	const resultado = $derived(detalle === 'resultado');
	/** Hasta dónde llega el cuerpo de la máquina: debajo van las patas y los rodillos. */
	const pie = $derived(h - 22);
	const banda = $derived(h - 11);
	const rodillos = $derived(Array.from({ length: Math.floor(w / 18) }, (_, i) => 9 + 18 * i + (w % 18) / 2));
	/** La lata no ocupa toda la columna: lo que pida su etiqueta. */
	const largo = $derived(Math.max(...(p?.titulo ?? ['']).map((t) => t.length)));
	const lata = $derived(Math.min(w, Math.max(44, largo * 8 + 22)));
</script>

{#snippet renglones(x: number, sitio: number)}
	{#each p?.titulo ?? [] as renglon, i (i)}
		<text class="titulo" {x} y={18 + 18 * i} textLength={apretado(renglon, 7.8, sitio)} lengthAdjust="spacingAndGlyphs">{renglon}</text>
	{/each}
{/snippet}

{#if p && p.tarjeta === 'lata'}
	<g class="lata {p.estado}" transform="translate({(w - lata) / 2} 0)">
		<rect class="bote" width={lata} height="30" rx="5" />
		{#if p.estado === 'mal'}<rect width={lata} height="30" rx="5" fill="url(#{prefijo}-rayado)" />{/if}
		<path class="canto" d="M3 5h{lata - 6}M3 25h{lata - 6}" />
		{#each p.titulo as renglon, i (i)}
			<text class="titulo" x={lata / 2} y={20 + 18 * i} text-anchor="middle" textLength={apretado(renglon, 7.8, lata - 10)} lengthAdjust="spacingAndGlyphs"
				>{renglon}</text
			>
		{/each}
		{#if p.estado === 'bien'}
			<g class="chapa" transform="translate({lata - 2} 4)"><circle r="8" /><path d="M-3.6 0l2.8 3l4.4 -5.6" /></g>
		{:else if p.estado === 'mal'}
			<g class="chapa" transform="translate({lata - 2} 4)"><circle r="8" /><path d="M-3 -3l6 6m0 -6l-6 6" /></g>
			<text class="dice" x={lata / 2} y="42" text-anchor="middle">{detalle}</text>
		{/if}
	</g>
{:else if p && resultado}
	<g class="caja">
		<rect class="cuerpo" width={w} height={h} rx="3" />
		{@render renglones(9, w - 16)}
		<text class="dice" x="9" y={h - 9}>{detalle}</text>
	</g>
{:else if p}
	<g class="{p.tarjeta} {p.estado}">
		<path class="patas" d="M10 {pie}V{banda}M{w - 10} {pie}V{banda}" />
		<rect class="cuerpo" width={w} height={pie} rx="4" />
		{#if p.tarjeta === 'estacion'}<path class="techo" d="M8 0h{w - 16}" />{/if}
		{@render renglones(7, w - 12)}
		{#each p.detalle as renglon, i (i)}
			<text class="dice" x={sube ? 28 : 8} y={17 + 18 * p.titulo.length + 15 * i} textLength={apretado(renglon, 6, w - (sube ? 32 : 12))} lengthAdjust="spacingAndGlyphs"
				>{renglon}</text
			>
		{/each}
		{#if sube}
			<use class="sube {sube}" href="#{prefijo}-{sube}" x="7" y={6 + 18 * p.titulo.length} width="17" height="17" />
		{/if}
		<!-- La banda sigue hasta la pieza de al lado; en los extremos, da la vuelta. -->
		<path class="banda" d={origen ? `M${w + 4} ${banda}H9a5 5 0 0 0 0 10H${w + 4}` : p.tarjeta === 'estacion' ? `M-4 ${banda}H${w + 4}M-4 ${banda + 10}H${w + 4}` : `M-4 ${banda}H${w - 9}a5 5 0 0 1 0 10H-4`} />
		{#each rodillos as x (x)}<circle class="rodillo" cx={x} cy={banda + 5} r="2.6" />{/each}
		{#if p.tarjeta === 'estacion' && p.estado === 'bien'}
			<path class="marcha" d="M{w / 2 - 12} {banda - 8}l5 4l-5 4M{w / 2 - 2} {banda - 8}l5 4l-5 4M{w / 2 + 8} {banda - 8}l5 4l-5 4" />
		{/if}
	</g>
{/if}

<style>
	text {
		white-space: pre;
	}
	.titulo {
		font-family: var(--fuente-codigo);
		font-size: 13px;
		font-weight: 500;
		fill: var(--texto);
	}
	.dice {
		font-family: var(--fuente-texto);
		font-size: 11px;
		fill: var(--texto-tenue);
	}
	.cuerpo {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.techo {
		stroke: var(--laton);
		stroke-width: 4;
		stroke-linecap: round;
	}
	.patas {
		fill: none;
		stroke: var(--borde);
		stroke-width: 3;
	}
	.banda {
		fill: var(--pizarra);
		stroke: var(--texto-tenue);
		stroke-width: 2;
	}
	.rodillo {
		fill: var(--texto-tenue);
	}
	.marcha,
	.sube {
		fill: none;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.marcha {
		stroke: var(--laton);
		stroke-width: 2.2;
	}
	.sube {
		stroke: var(--mem-compartido);
		stroke-width: 2.4;
	}
	.sube.llave-inglesa {
		stroke: var(--mem-mutable);
	}
	.sube.llave {
		stroke: var(--mem-dueno);
	}
	.extremo.falta .cuerpo {
		fill: none;
		stroke: var(--texto-tenue);
		stroke-dasharray: 5 4;
	}
	.extremo.mal .cuerpo {
		stroke: var(--error);
		stroke-width: 2.5;
	}
	.extremo.activa .cuerpo {
		stroke: var(--laton);
		stroke-width: 2.5;
	}
	.caja .cuerpo {
		stroke: var(--laton);
		stroke-width: 2.5;
	}
	.bote {
		fill: var(--esmalte-alto);
		stroke: var(--texto-tenue);
		stroke-width: 1.8;
	}
	.canto {
		stroke: color-mix(in srgb, var(--texto-tenue) 60%, transparent);
	}
	.lata.activa .bote {
		stroke: var(--laton);
		stroke-width: 3;
	}
	.lata.bien .bote {
		stroke: var(--exito);
		stroke-width: 2.5;
	}
	.lata.mal .bote {
		stroke: var(--error);
		stroke-width: 2;
		stroke-dasharray: 5 4;
	}
	/* Encima del rayado, un cerco del color del fondo para que se lea. */
	.lata.mal .titulo {
		paint-order: stroke;
		stroke: var(--pizarra);
		stroke-width: 5px;
		stroke-linejoin: round;
	}
	.chapa circle {
		fill: var(--exito);
		stroke: var(--pizarra);
		stroke-width: 1.5;
	}
	.lata.mal .chapa circle {
		fill: var(--error);
	}
	.chapa path {
		fill: none;
		stroke: var(--esmalte-alto);
		stroke-width: 2.2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
</style>
