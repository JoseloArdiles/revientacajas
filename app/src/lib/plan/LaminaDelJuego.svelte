<script lang="ts">
	// Una lámina dentro de otra pantalla. Su motor se descarga la primera vez que hace falta una: mientras
	// llega, el resto de la página ya se puede leer.
	import Lamina from '#lib/visual/Lamina.svelte';
	import { anchoDeLamina } from '#lib/visual/lamina.ts';
	import { abrirLaminas, type MotorLaminas } from '#lib/nucleo/laminas.ts';

	/** `desdeCuaderno`: se vuelve a mirar, y eso se cuenta aparte. */
	let { id, desdeCuaderno = false }: { id: string; desdeCuaderno?: boolean } = $props();

	let motor = $state.raw<MotorLaminas>();
	let fallo = $state(false);
	let ancho = $state(0);

	const guion = $derived(motor && ancho > 0 ? motor.guion(id, anchoDeLamina(ancho)) : undefined);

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

<div bind:clientWidth={ancho}>
	{#if guion}
		<Lamina {guion} />
	{:else if fallo}
		<p role="alert">
			La lámina no se ha podido cargar. El texto de la página dice lo mismo.
			<button class="boton boton--secundario" onclick={() => void cargar()}>Volver a intentarlo</button>
		</p>
	{:else}
		<p>Cargando la lámina…</p>
	{/if}
</div>

<style>
	div {
		min-width: 0;
	}
</style>
