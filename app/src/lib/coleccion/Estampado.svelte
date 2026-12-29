<script lang="ts">
	// La tela de un pañuelo, para rellenar con ella cualquier forma: `fill="url(#id)"`. Va dentro de un `<defs>`.
	import type { Tela } from './pinturas.ts';

	interface Props {
		id: string;
		tela: Tela;
		/** Cuánto mide el pañuelo respecto a los 100 para los que está dibujado el estampado. */
		escala?: number;
	}

	let { id, tela, escala = 1 }: Props = $props();

	const lado = $derived(tela.estampado?.lado ?? 100);
</script>

<pattern {id} width={lado} height={lado} patternUnits="userSpaceOnUse" patternTransform="scale({escala})">
	<!-- Un pelo más grande que su cuadro: si no, entre uno y otro se ve la junta. -->
	<rect x="-1" y="-1" width={lado + 2} height={lado + 2} style:fill={tela.color} />
	<!-- Los dibujos salen de una lista fija nuestra. -->
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	{#if tela.estampado}{@html tela.estampado.dibujo}{/if}
</pattern>
