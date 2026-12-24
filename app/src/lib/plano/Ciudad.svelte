<script lang="ts">
	// La ciudad del plano (ART-U16): el río, el mar con sus muelles, las vías del tren, las manzanas y la Línea 1.
	// Es solo el fondo: las paradas, que son enlaces, van encima con su texto de verdad. Se estira al tamaño de su
	// caja, y por eso las líneas finas no se escalan.
	import '#lib/caja/materiales.css';
	import { ALTO, ANCHO, ARBOLES, MANZANAS, MAR, PARQUES, RIO, TRAMOS } from './ciudad.ts';

	/** Los tramos ya recorridos: cuántos, desde la estación. */
	let { recorridos }: { recorridos: number } = $props();

	const id = $props.id();
	const hechos = $derived(TRAMOS.slice(0, recorridos).join(''));
	const pendientes = $derived(TRAMOS.slice(recorridos).join(''));
	/** Los tres puentes: el del tren, el de la avenida del Puerto y el del Banco Central. */
	const PUENTES = 'M672 31h70v18h-70zM706 418h66v24h-66zM668 608h80v24h-80z';
</script>

<svg viewBox="0 0 {ANCHO} {ALTO}" preserveAspectRatio="none" aria-hidden="true" focusable="false">
	<clipPath id="{id}-mar"><path d={MAR} /></clipPath>
	<path class="manzanas" d={MANZANAS} />
	<path class="parque" d={PARQUES} />
	<path class="arboles" d={ARBOLES} stroke-dasharray="0 18" />

	<!-- El agua, con las líneas de la orilla que llevan los mapas grabados: cada una es la misma, más estrecha. -->
	<path class="orilla" d={MAR} stroke-width="4" />
	<path class="orilla rio" d={RIO} stroke-width="46" />
	<path class="mar" d={MAR} />
	<path class="agua" d={RIO} stroke-width="42" />
	<g clip-path="url(#{id}-mar)">
		<path class="onda" d={MAR} stroke-width="15" /><path class="agua" d={MAR} stroke-width="12.6" />
		<path class="agua" d="M688 722H728" stroke-width="22" />
	</g>
	<path class="onda" d={RIO} stroke-width="29" /><path class="agua" d={RIO} stroke-width="26.6" />
	<path class="onda" d={RIO} stroke-width="12" /><path class="agua" d={RIO} stroke-width="9.6" />

	<!-- Tres barcos en la mar, con su vela o su humo. -->
	<path class="barco" d="M262 756h34l-6 8h-22zM278 752v-26l14 26zM274 752v-20l-10 20zM492 764h52l-7 9h-38zM508 764v-8h20v8zM514 756v-11h6v11zM866 760h30l-5 7h-20zM880 757v-23l12 23z" />

	<path class="puente" d={PUENTES} />
	<path class="traviesas" d="M0 40H1200" /><path class="carriles" d="M0 40H1200" /><path class="entre" d="M0 40H1200" />

	<!-- La vía que falta son dos carriles; la recorrida, una barra de latón embutida. -->
	<path class="via" d={pendientes} /><path class="hueco" d={pendientes} />
	{#if hechos}
		<path class="ranura" d={hechos} /><path class="laton" d={hechos} /><path class="brillo" d={hechos} />
	{/if}
</svg>

<style>
	svg {
		/* El agua se nota en los dos modos, y el texto que le caiga encima se sigue leyendo. */
		--agua: color-mix(in oklab, var(--esmalte), var(--cardenillo) 24%);
		--orilla: color-mix(in oklab, var(--esmalte), var(--cardenillo) 78%);
		--tierra: var(--esmalte-alto);
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
	}
	path {
		fill: none;
	}
	.manzanas {
		fill: color-mix(in oklab, var(--tierra), var(--esmalte) 62%);
	}
	.parque {
		fill: color-mix(in oklab, var(--tierra), var(--cardenillo) 16%);
	}
	.arboles {
		stroke: color-mix(in oklab, var(--tierra), var(--cardenillo) 46%);
		stroke-width: 6;
		stroke-linecap: round;
	}
	.mar {
		fill: var(--agua);
	}
	.agua {
		stroke: var(--agua);
	}
	.orilla {
		stroke: var(--orilla);
	}
	.onda {
		stroke: color-mix(in oklab, var(--agua), var(--orilla) 55%);
	}
	.barco {
		fill: color-mix(in oklab, var(--orilla), var(--texto) 30%);
	}
	.puente {
		fill: var(--tierra);
		stroke: var(--orilla);
		stroke-width: 2;
	}
	.traviesas {
		stroke: var(--borde);
		stroke-width: 11;
		stroke-dasharray: 2 7;
	}
	.carriles {
		stroke: var(--borde);
		stroke-width: 6;
	}
	.entre {
		stroke: var(--tierra);
		stroke-width: 3;
	}
	.via,
	.hueco,
	.ranura,
	.laton,
	.brillo {
		vector-effect: non-scaling-stroke;
	}
	.via {
		stroke: var(--borde);
		stroke-width: 7;
	}
	.hueco {
		stroke: var(--tierra);
		stroke-width: 3;
	}
	.ranura {
		stroke: var(--sombra-puerta);
		stroke-width: 12;
	}
	.laton {
		stroke: var(--laton);
		stroke-width: 8;
	}
	.brillo {
		stroke: var(--laton-luz);
		stroke-width: 2;
	}
	/* Con contraste alto, solo la línea: la ciudad no dice nada que no diga ella. */
	:global(:root[data-contraste='alto']) :is(.manzanas, .parque, .arboles, .rio, .agua, .onda, .barco, .puente) {
		display: none;
	}
	:global(:root[data-contraste='alto']) .mar {
		fill: none;
	}
</style>
