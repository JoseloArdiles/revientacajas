<script lang="ts">
	// El botón que lee un texto en voz alta. Solo sale con «Lectura fácil» y si el sistema tiene una voz en español.
	import Icono from './Icono.svelte';
	import { voz } from './voz.svelte.ts';

	/** `que`: lo que se lee, para no confundir un botón con otro: «el enunciado». */
	let { texto, que }: { texto: string; que: string } = $props();

	const id = $props.id();
	const leyendo = $derived(voz.leyendo === id);
	const accion = $derived(leyendo ? 'Dejar de leer' : 'Leer en voz alta');

	// Si el texto cambia o desaparece, ya no se está leyendo lo que se ve.
	$effect(() => {
		void texto;
		return () => {
			if (voz.leyendo === id) voz.callar();
		};
	});
</script>

{#if voz.hay}
	<button
		type="button"
		class="boton boton--texto"
		aria-label="{accion}: {que}"
		onclick={() => (leyendo ? voz.callar() : voz.leer(id, texto))}
	>
		<Icono nombre={leyendo ? 'silencio' : 'altavoz'} />{accion}
	</button>
{/if}

<style>
	.boton {
		justify-self: start;
	}
</style>
