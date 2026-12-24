<script lang="ts">
	// Un minijuego dentro de una página del plan. Lo juzga el mismo motor que las láminas, que se descarga la
	// primera vez que hace falta: mientras llega, el resto de la página ya se puede leer.
	import { abrirLaminas, type MotorLaminas } from '#lib/nucleo/laminas.ts';
	import Minijuego from '#lib/visual/juegos/Minijuego.svelte';

	let { id }: { id: string } = $props();

	let motor = $state.raw<MotorLaminas>();
	let fallo = $state(false);

	async function cargar() {
		fallo = false;
		try {
			motor = await abrirLaminas();
		} catch (e) {
			console.error(e);
			fallo = true;
		}
	}
	$effect(() => void cargar());
</script>

{#if motor}
	{@const suyo = motor}
	{#key id}<Minijuego ficha={suyo.minijuego(id)} jugar={(jugada) => suyo.jugar(id, jugada)} />{/key}
{:else if fallo}
	<p role="alert">
		El juego no se ha podido cargar. Es para practicar: el plan sigue sin él.
		<button class="boton boton--secundario" onclick={() => void cargar()}>Volver a intentarlo</button>
	</p>
{:else}
	<p>Cargando el juego…</p>
{/if}
