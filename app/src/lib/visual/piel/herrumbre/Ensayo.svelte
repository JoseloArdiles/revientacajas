<script lang="ts">
	// Un ensayo de La Maqueta (lámina L18): una prueba `#[test]`, con su luz.
	//
	// Cada estado tiene color, forma y texto: en marcha, la luz de latón a medias; verde, con ✓ y «ok»; roja, con ✕
	// y «FAILED», como en `cargo test`. Debajo, lo que dice la prueba: lo distinto entre `left` y `right` va subrayado
	// letra a letra, y en un `should_panic`, el trozo del mensaje que se esperaba.
	import type { Nodo } from '#lib/nucleo/laminas.ts';
	import { renglonesDeEnsayo } from './ensayo.ts';

	let { nodo }: { nodo: Nodo } = $props();
	const w = $derived(nodo.ancho);
	const h = $derived(nodo.alto);
	const p = $derived(nodo.pieza.clase === 'tarjeta' ? nodo.pieza : undefined);
	const como = $derived(p?.estado === 'bien' ? 'ok' : p?.estado === 'mal' ? 'FAILED' : '…');
	/** Cabe al lado del nombre. */
	const cabe = $derived(p?.titulo.length === 1 && 34 + 7.8 * ((p.titulo[0]?.length ?? 0) + como.length + 2) <= w);
</script>

{#if p}
	<g class={p.estado}>
		<rect class="letrero" width={w} height={h} rx="5" />
		<path class="tornillo" d="M{w - 6} {h - 6}h.1" />
		<circle class="luz" cx="16" cy="15" r="8.5" />
		{#if p.estado === 'bien'}
			<path class="signo" d="M12 15l3 3.6l5 -7" />
		{:else if p.estado === 'mal'}
			<path class="signo" d="M12.6 11.6l6.8 6.8m0 -6.8l-6.8 6.8" />
		{:else}
			<path class="signo" d="M11.5 15h.1M16 15h.1M20.5 15h.1" />
		{/if}
		{#each p.titulo as renglon, i (i)}
			<text class="nombre" x="32" y={19 + 18 * i}>{renglon}</text>
		{/each}
		{#if cabe}<text class="como" x={w - 10} y="19" text-anchor="end">{como}</text>{/if}
		{#each renglonesDeEnsayo(p.detalle) as trozos, i (i)}
			<text class="dice" x="32" y={17 + 18 * p.titulo.length + 15 * i}
				>{#each trozos as { texto, distinto }, j (j)}<tspan class={{ distinto }}>{texto}</tspan>{/each}</text
			>
		{/each}
	</g>
{/if}

<style>
	text {
		font-family: var(--fuente-codigo);
		white-space: pre;
	}
	.nombre {
		font-size: 13px;
		font-weight: 500;
		fill: var(--texto);
	}
	.como {
		font-size: 12px;
		font-weight: 700;
		fill: var(--texto-tenue);
	}
	.dice {
		font-size: 11px;
		fill: var(--texto);
	}
	.distinto {
		font-weight: 700;
		text-decoration: underline;
		text-decoration-thickness: 2px;
		text-underline-offset: 2px;
	}
	.letrero {
		fill: var(--esmalte-alto);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.tornillo {
		stroke: var(--borde);
		stroke-width: 3;
		stroke-linecap: round;
	}
	.luz {
		fill: var(--laton);
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.signo {
		fill: none;
		stroke: var(--esmalte-alto);
		stroke-width: 2.4;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.activa .letrero {
		stroke: var(--laton);
		stroke-width: 2.5;
	}
	.bien .luz {
		fill: var(--exito);
	}
	.bien .como {
		fill: var(--exito);
	}
	.mal .letrero {
		stroke: var(--error);
		stroke-width: 2.5;
	}
	.mal .luz {
		fill: var(--error);
	}
	.mal :is(.como, .distinto) {
		fill: var(--error);
	}
</style>
