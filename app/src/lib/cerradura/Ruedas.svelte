<script lang="ts">
	// Las ruedas de la caja tras su cristal (CMP-03). Cada una tiene una muesca: la que está alineada la tiene
	// arriba, justo debajo de la cerca de latón. Cuando lo están todas, la cerca cae y la caja se abre.
	//
	// Lo que dice el dibujo está escrito debajo, así que para el lector de pantalla el dibujo no cuenta.
	import Mecanismo from '#lib/caja/Mecanismo.svelte';
	import { consejo } from '#lib/ferro/consejos.svelte.ts';
	import type { VistaRueda } from '#lib/nucleo/motor.ts';
	import * as textos from '#lib/textos.ts';

	let { ruedas }: { ruedas: VistaRueda[] } = $props();

	const alineadas = $derived(ruedas.filter((r) => r.estado === 'Alineada').length);
	const enEspera = $derived(
		ruedas.flatMap((r, i) =>
			r.estado === 'EnEspera' ? [textos.ruedaEnEspera(i + 1, r.vuelve_tras)] : []
		)
	);
</script>

<div class="ruedas" data-testid="ruedas" style:--cuantas={ruedas.length} {@attach consejo('ruedas')}>
	<Mecanismo ruedas={ruedas.map((r) => r.estado)} cae={alineadas === ruedas.length} />
	<div class={['rotulos', ruedas.length > 6 && 'muchas']} aria-hidden="true">
		{#each ruedas as rueda, i (i)}
			<span class={rueda.estado}>{rueda.estado === 'EnJuego' ? 'ahora' : i + 1}</span>
		{/each}
	</div>
	<p>{textos.ruedasAlineadas(alineadas, ruedas.length)}</p>
	{#each enEspera as frase (frase)}<p class="espera">{frase}</p>{/each}
</div>

<style>
	.ruedas {
		display: grid;
		justify-items: var(--al-lado, start);
	}
	/* Fuera del SVG, para que se lean igual de bien cuando el dibujo encoge. */
	.rotulos {
		display: grid;
		grid-template-columns: repeat(var(--cuantas), minmax(0, 1fr));
		width: 100%;
		max-width: calc(var(--cuantas) * 3.375rem + 0.75rem);
		margin-top: 2px;
		padding-inline: 0.375rem;
		color: var(--texto-tenue);
		font-size: 0.875rem;
		font-weight: 500;
		font-variant-numeric: tabular-nums;
		line-height: 1.4;
	}
	.rotulos span {
		display: flex;
		justify-content: center;
		white-space: nowrap;
	}
	.muchas {
		font-size: 0.75rem;
	}
	.rotulos .EnJuego {
		color: var(--texto);
		font-weight: 700;
	}
	p {
		margin: var(--esp-1) 0 0;
		font-size: 1rem;
	}
	.espera {
		color: var(--texto-tenue);
	}
</style>
