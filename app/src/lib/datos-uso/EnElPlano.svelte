<script lang="ts">
	// La pregunta en el plano, la primera vez que se vuelve a él con el prólogo terminado. No tapa nada ni se lleva el
	// foco: se puede seguir jugando sin contestar, y empezar la primera caja de fuera cuenta como «Ahora no».
	import type { DatosDeUso } from './compartir.ts';
	import Pregunta from './Pregunta.svelte';
	import { usoDe } from './uso.svelte.ts';

	let { datos }: { datos: DatosDeUso } = $props();

	const id = $props.id();
	const estado = $derived(usoDe(datos).estado);
</script>

{#if estado.preguntar}
	<section aria-labelledby={id}>
		<h2 {id}>¿Quieres compartir datos de uso?</h2>
		<Pregunta {datos} />
	</section>
{/if}

<style>
	section {
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 1px var(--borde);
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	@media (max-width: 599px) {
		section {
			padding: var(--esp-4);
		}
	}
</style>
