<script lang="ts">
	// El sitio de la parada, muy apagado, detrás del plan del Jefe (plan 5.9.1). Es el mismo decorado de sus escenas, y solo
	// se corre un poco al mover el puntero: se ve a los lados y, por donde va el texto, se queda en casi nada, para que se lea igual que sin él.
	//
	// Llega aparte y después: el plan no lo espera.
	import { onMount } from 'svelte';
	import { capa } from '#lib/escena/paralaje.ts';
	import type { Parada } from '#lib/nucleo/motor.ts';

	let { parada, ancho }: {
		parada: Parada;
		/** Lo de delante ocupa todo el ancho: no quedan lados. */
		ancho: boolean;
	} = $props();

	let Fondo = $state.raw<typeof import('#lib/escena/Fondo.svelte').default>();
	onMount(() => {
		import('#lib/escena/Fondo.svelte').then((m) => (Fondo = m.default), console.error);
	});
</script>

{#if Fondo}
	<div class={['hueco', { ancho }]} aria-hidden="true">
		<div class="capa" {@attach capa(12, true)}><Fondo {parada} /></div>
	</div>
{/if}

<style>
	.hueco {
		/* Lo que queda detrás del texto y lo que mide su columna, con un poco de aire. De día, el latón de los enlaces va más
		   justo de contraste: con más que esto no llegaría a 4,5. */
		--tras-el-texto: light-dark(rgb(0 0 0 / 0.045), rgb(0 0 0 / 0.16));
		--media-columna: 27rem;
		position: fixed;
		inset: 0;
		z-index: -1;
		pointer-events: none;
		opacity: 0.3;
		mask-image: linear-gradient(
			to right,
			#000,
			var(--tras-el-texto) calc(50% - var(--media-columna)) calc(50% + var(--media-columna)),
			#000
		);
		animation: llegar var(--dur-lenta) var(--curva-salida);
	}
	.ancho {
		mask-image: linear-gradient(var(--tras-el-texto), var(--tras-el-texto));
	}
	@keyframes llegar {
		from {
			opacity: 0;
		}
	}
	:global(:root:is([data-movimiento='reducido'], [data-movimiento='ninguno'])) .hueco {
		animation: none;
	}
	.capa {
		position: absolute;
		inset: 0;
	}
	/* Mientras se lee, nada se mueve detrás si no se mueve el puntero. */
	.hueco :global(*) {
		animation: none !important;
	}
	:global(:root[data-contraste='alto']) .hueco {
		display: none;
	}
</style>
