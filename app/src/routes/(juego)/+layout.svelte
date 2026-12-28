<script lang="ts">
	// El marco de las pantallas que necesitan una partida abierta. Si se llega por un enlace o recargando la
	// página, abre la última que se jugó; si no hay ninguna, lleva a la portada.
	import { onMount, untrack, type Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { enlaceLeido, explorado } from '#lib/estado/lecturas.ts';
	import Ferro from '#lib/ferro/Ferro.svelte';
	import Cargando from '#lib/interfaz/Cargando.svelte';
	import { vigilarDescanso } from '#lib/interfaz/descanso.ts';
	import Problema from '#lib/interfaz/Problema.svelte';
	import SinWasm, { hayWasm } from '#lib/interfaz/SinWasm.svelte';
	import { seguirLosTextosFaciles } from '#lib/texto/facil.svelte.ts';

	let { children }: { children: Snippet } = $props();

	let error = $state('');

	onMount(abrir);
	onMount(vigilarDescanso);
	seguirLosTextosFaciles();

	// Hay una insignia por abrir cajas de noche y de día, y el núcleo no sabe qué se ve en la pantalla.
	const tema = $derived(juego.abierta && ajustes.resuelto?.tema);
	$effect(() => {
		if (tema) untrack(() => explorado({ tipo: 'ModoDeColor', noche: tema === 'noche' }));
	});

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
	<main id="contenido"><SinWasm solo /></main>
{:else if error}
	<main id="contenido">
		<Problema solo titulo="No se ha podido abrir tu partida">
			<p>{error}</p>
			{#snippet botones()}
				<button class="boton boton--principal" onclick={abrir}>Volver a intentarlo</button>
				<a class="boton boton--secundario" href="/partidas">Ver las partidas guardadas</a>
				<a class="boton boton--secundario" href="/">Volver a la portada</a>
			{/snippet}
		</Problema>
	</main>
{:else}
	<main id="contenido"><Cargando texto="Abriendo tu partida…" /></main>
{/if}

<style>
	main {
		padding: var(--esp-5);
	}
</style>
