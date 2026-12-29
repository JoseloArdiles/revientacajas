<script lang="ts">
	// El sello que se acaba de pegar, en el resumen del golpe del día (plan 4.6.5): el dibujo, cómo se llama y el camino al
	// álbum. Los dibujos llegan aparte, y el número se dice sin esperarlos.
	import { onMount } from 'svelte';
	import * as textos from '#lib/textos.ts';
	import SelloDeCorreos from './SelloDeCorreos.svelte';
	import type { Sello } from './sellos.ts';

	interface Props {
		/** Del 1 al 40. */
		numero: number;
		/** El álbum ya estaba lleno: es de la segunda tirada. */
		segunda: boolean;
	}

	let { numero, segunda }: Props = $props();

	let dibujos = $state.raw<readonly Sello[]>([]);
	onMount(() => {
		import('./sellos.ts').then((m) => (dibujos = m.SELLOS), console.error);
	});
	const sello = $derived(dibujos[numero - 1]);
	const nombre = $derived(textos.sello(numero) + (segunda ? ', segunda tirada' : '') + (sello ? `: ${sello.nombre}` : ''));
</script>

<div class="nuevo">
	<div class="sitio">{#if sello}<SelloDeCorreos {numero} {sello} {segunda} />{/if}</div>
	<div>
		<p>{nombre}. Pegado en el álbum del Cuaderno.</p>
		<a href="/cuaderno/sellos">Ver el álbum de sellos</a>
	</div>
</div>

<style>
	.nuevo {
		display: grid;
		grid-template-columns: 6.5rem minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-4);
		margin: var(--esp-2) 0 var(--esp-4);
	}
	/* Con su sitio desde el principio: al llegar el dibujo no se mueve nada. */
	.sitio {
		aspect-ratio: 102 / 122;
		rotate: -3deg;
	}
	p {
		margin: 0;
		font-weight: 600;
	}
	a {
		display: inline-block;
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) 0;
	}
</style>
