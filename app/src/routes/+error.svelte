<script lang="ts">
	// Una dirección que no existe (P28-13) o un fallo al abrir una pantalla.
	import { page } from '$app/state';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Problema from '#lib/interfaz/Problema.svelte';

	const noExiste = $derived(page.status === 404);
	const titulo = $derived(
		noExiste ? 'Esta página no existe en Herrumbre' : 'No se ha podido abrir esta pantalla'
	);
	/** SvelteKit pone «Internal Error» cuando no sabe más, y eso no ayuda a nadie. */
	const mensaje = $derived(page.error?.message ?? '');
	const detalle = $derived(mensaje && mensaje !== 'Internal Error' ? ` ${mensaje}` : '');
</script>

<svelte:head><title>{titulo}. Revientacajas</title></svelte:head>

<main id="contenido">
	<Problema solo cual={noExiste ? 'P28-13' : undefined} {titulo}>
		{#if noExiste}
			<p>Puede que el enlace esté mal copiado.</p>
		{:else}
			<p>
				El juego ha tenido un fallo interno. No pierdes nada de lo guardado.{detalle}
			</p>
		{/if}
		{#snippet botones()}
			{#if !noExiste}
				<button class="boton boton--principal" onclick={() => location.reload()}>Recargar el juego</button>
			{/if}
			{#if juego.abierta}<a class="boton boton--secundario" href="/plano">Ir al plano</a>{/if}
			<a class={['boton', noExiste ? 'boton--principal' : 'boton--secundario']} href="/">Ir a la portada</a>
		{/snippet}
	</Problema>
</main>

<style>
	main {
		padding: var(--esp-5) var(--esp-3);
	}
</style>
