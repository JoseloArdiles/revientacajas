<script lang="ts">
	// El edificio de una parada. De adorno: lo que dice está escrito en su rótulo. Encendido, tiene su color, sus
	// filetes de oro y luz en las ventanas; apagado, es una silueta en la niebla.
	import '#lib/caja/materiales.css';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { edificioDe } from './edificios.ts';

	let { parada, encendido = false }: { parada: Parada; encendido?: boolean } = $props();
</script>

<svg
	class={['edificio', { encendido, banco: parada === 'banco' }]}
	viewBox={parada === 'banco' ? '0 0 160 120' : '0 0 80 60'}
	aria-hidden="true"
	focusable="false"
>
	{#each edificioDe(parada) as [material, d], i (i)}<path class={material} {d} />{/each}
</svg>

<style>
	.edificio {
		/* En la niebla: el esmalte del plano con un poco de tinta. */
		--muro: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 26%);
		--claro: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 38%);
		--tejado: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 54%);
		--ventana: var(--esmalte-alto);
		--filete: transparent;
		display: block;
		overflow: visible;
	}
	/* El Banco se ve desde cualquier parada: es la promesa del juego, y su filete brilla siempre. */
	.banco {
		--filete: color-mix(in oklab, var(--pan-de-oro), var(--esmalte-alto) 25%);
	}
	.encendido {
		--muro: var(--chapa);
		--claro: var(--chapa-luz);
		--tejado: var(--hueco);
		--ventana: var(--luz-sodio);
		--filete: var(--pan-de-oro);
	}
	.muro {
		fill: var(--muro);
	}
	.claro {
		fill: var(--claro);
	}
	.tejado {
		fill: var(--tejado);
	}
	.luz {
		fill: var(--ventana);
	}
	.raya,
	.oro {
		fill: none;
		stroke: var(--tejado);
		stroke-width: 1.4;
	}
	.oro {
		stroke: var(--filete);
		stroke-width: 1.6;
	}
</style>
