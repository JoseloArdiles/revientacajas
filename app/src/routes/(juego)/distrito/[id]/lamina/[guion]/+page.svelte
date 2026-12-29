<script lang="ts">
	// Una lámina en su propia página (P12, plan 4.7.4). Aquí se llega al recargar con una ampliada o por su
	// dirección; desde el juego, «Ampliar la lámina» la abre sin salir de donde se está (ver `LaminaDelJuego`).
	import { page } from '$app/state';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import LaminaDelJuego from '#lib/plan/LaminaDelJuego.svelte';
	import { rutaDeParada } from '#lib/rutas.ts';

	let { data, params }: { data: { parada: Parada }; params: { guion: string } } = $props();

	const parada = $derived(juego.vista?.paradas.find((p) => p.parada === data.parada));
	/** Se estaba pensando la respuesta: se enseña hasta donde se enseñaba. */
	const hasta = $derived(Number(page.url.searchParams.get('hasta')) || undefined);
</script>

<svelte:head><title>Lámina. {parada?.nombre ?? ''}. Revientacajas</title></svelte:head>

<Barra titulo="Lámina" detalle={parada?.nombre}>
	<a class="boton boton--secundario" href={rutaDeParada(data.parada)}>
		<Icono nombre="atras" tam={20} />Volver a la parada
	</a>
</Barra>

<main id="contenido">
	{#key params.guion}<LaminaDelJuego id={params.guion} {hasta} sola />{/key}
</main>

<style>
	main {
		max-width: 100rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3) 0;
		}
	}
</style>
