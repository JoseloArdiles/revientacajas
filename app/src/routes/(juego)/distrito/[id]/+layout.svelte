<script lang="ts">
	// Lo de un distrito: sus cajas, su plan y sus escenas se descargan al entrar, si no estaban ya.
	import { untrack, type Snippet } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Problema from '#lib/interfaz/Problema.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';

	let { data, children }: { data: { parada: Parada }; children: Snippet } = $props();

	let cargada = $state<Parada | undefined>();
	let fallo = $state(false);

	const nombre = $derived(juego.vista?.paradas.find((p) => p.parada === data.parada)?.nombre);

	async function cargar(parada: Parada) {
		fallo = false;
		try {
			await juego.cargarParada(parada);
			cargada = parada;
		} catch (e) {
			console.error(e);
			fallo = true;
		}
	}
	// Solo al cambiar de parada: lo que pase en la partida no la vuelve a cargar.
	$effect(() => {
		const { parada } = data;
		untrack(() => void cargar(parada));
	});
</script>

{#if fallo}
	<main id="contenido">
		<Problema solo titulo="No se ha podido cargar {nombre ?? 'el distrito'}">
			<p>La conexión se cortó mientras descargaba sus cajas. Tu progreso está a salvo.</p>
			{#snippet botones()}
				<button class="boton boton--principal" onclick={() => void cargar(data.parada)}>
					Volver a intentarlo
				</button>
				<a class="boton boton--secundario" href="/plano">Volver al plano</a>
			{/snippet}
		</Problema>
	</main>
{:else if cargada === data.parada}
	{@render children()}
{:else}
	<main id="contenido"><p role="status">Cargando {nombre ?? 'el distrito'}…</p></main>
{/if}

<style>
	main {
		padding: var(--esp-5);
	}
</style>
