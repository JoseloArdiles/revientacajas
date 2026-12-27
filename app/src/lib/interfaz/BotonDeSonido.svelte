<script lang="ts">
	// El altavoz (plan 5.13.7): silencia o devuelve todo el sonido, como la tecla `M` (o la que se haya puesto en Ajustes).
	import { teclaDe } from '#lib/cerradura/teclas.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import Icono from './Icono.svelte';

	/** `conTexto`: con su nombre escrito al lado. Si no, sale debajo al pasar por encima. */
	let { conTexto = false }: { conTexto?: boolean } = $props();

	const icono = $derived(sonido.silenciado ? 'silencio' : 'altavoz');
	const nombre = $derived(sonido.silenciado ? 'Devolver el sonido' : 'Silenciar el sonido');
</script>

{#if conTexto}
	<button
		class="boton boton--secundario"
		aria-keyshortcuts={teclaDe('sonido')}
		onclick={() => sonido.alternarSilencio()}
	>
		<Icono nombre={icono} tam={20} />{nombre}
	</button>
{:else}
	<button
		class="boton boton--icono"
		aria-label={nombre}
		aria-keyshortcuts={teclaDe('sonido')}
		onclick={() => sonido.alternarSilencio()}
	>
		<Icono nombre={icono} />
	</button>
{/if}
