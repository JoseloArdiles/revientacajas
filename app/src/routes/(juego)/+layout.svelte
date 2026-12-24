<script lang="ts">
	// El marco de las pantallas que necesitan una partida abierta. Si se llega por un enlace o recargando la
	// página, abre la última que se jugó; si no hay ninguna, lleva a la portada.
	import { onMount, type Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { enlaceLeido } from '#lib/estado/lecturas.ts';
	import Ferro from '#lib/ferro/Ferro.svelte';
	import { vigilarDescanso } from '#lib/interfaz/descanso.ts';
	import Problema from '#lib/interfaz/Problema.svelte';
	import SinWasm, { hayWasm } from '#lib/interfaz/SinWasm.svelte';

	let { children }: { children: Snippet } = $props();

	let error = $state('');

	onMount(abrir);
	onMount(vigilarDescanso);

	async function abrir() {
		if (!hayWasm()) return;
		error = '';
		try {
			if (!(await juego.seguir())) await goto('/', { replace: true });
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		}
	}
</script>

<svelte:window onclick={enlaceLeido} />

{#if juego.abierta}
	{@render children()}
	<Ferro />
{:else if !hayWasm()}
	<main><SinWasm /></main>
{:else if error}
	<main>
		<Problema titulo="No se ha podido abrir tu partida">
			<p>{error}</p>
			{#snippet botones()}
				<button class="boton boton--principal" onclick={abrir}>Volver a intentarlo</button>
				<a class="boton boton--secundario" href="/">Volver a la portada</a>
			{/snippet}
		</Problema>
	</main>
{:else}
	<main><p role="status">Abriendo tu partida…</p></main>
{/if}

<style>
	main {
		padding: var(--esp-5);
	}
</style>
