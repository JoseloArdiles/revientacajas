<script lang="ts">
	// Algo no ha salido bien (P28, plan 4.11.6): qué ha pasado, por qué y qué se puede hacer. Va en el sitio
	// donde ha pasado, nunca tapando toda la pantalla.
	import { onMount, type Snippet } from 'svelte';
	import { errorVisto, type ErrorDelSistema } from '#lib/diario/errores.ts';
	import Icono from './Icono.svelte';

	interface Props {
		/** Qué ha pasado: «No se ha podido cargar El Puerto». */
		titulo: string;
		/** No hay nada más en la pantalla: su título es el de la página. */
		solo?: boolean;
		/** Cuál es de la tabla del plan (`P28-2`): lo apunta el diario. */
		cual?: ErrorDelSistema;
		/** Por qué. */
		children?: Snippet;
		/** Qué se puede hacer. */
		botones?: Snippet;
	}

	let { titulo, solo = false, cual, children, botones }: Props = $props();

	onMount(() => {
		if (cual) errorVisto(cual);
	});
</script>

<section class="problema" role="alert">
	<Icono nombre="error" tam={32} />
	<div>
		<svelte:element this={solo ? 'h1' : 'h2'} class="titulo">{titulo}</svelte:element>
		{@render children?.()}
		{#if botones}<div class="botones">{@render botones()}</div>{/if}
	</div>
</section>

<style>
	.problema {
		display: flex;
		gap: var(--esp-4);
		max-width: 44rem;
		margin: var(--esp-5) auto;
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow:
			inset 0 4px 0 var(--error),
			var(--relieve-1);
	}
	.problema > :global(svg) {
		color: var(--error);
	}
	.titulo {
		margin: 0 0 var(--esp-2);
		font-size: 1.375rem;
	}
	div > :global(p) {
		margin: 0 0 var(--esp-2);
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin-top: var(--esp-4);
	}
</style>
