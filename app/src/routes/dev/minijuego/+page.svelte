<script lang="ts">
	// Banco de pruebas de los minijuegos: `/dev/minijuego?cual=M1-carga-del-furgon`. Sin nada, el primero que haya.
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import Barra from '#lib/interfaz/Barra.svelte';
	import { abrirLaminas, type MotorLaminas } from '#lib/nucleo/laminas.ts';
	import { cargarDistrito, cargarMotor, descargarContenido } from '#lib/nucleo/motor.ts';
	import Minijuego from '#lib/visual/juegos/Minijuego.svelte';

	let motor = $state.raw<MotorLaminas>();
	let error = $state('');
	const todos = $derived(motor?.minijuegos() ?? []);
	const cual = $derived(page.url.searchParams.get('cual') ?? todos[0]);

	onMount(async () => {
		try {
			const indice = await descargarContenido('indice.json');
			const { distritos } = JSON.parse(indice) as { distritos: { archivos?: { ruta: string }[] }[] };
			const cargado = await cargarMotor(indice);
			const rutas = distritos.flatMap((d) => d.archivos ?? []).map((a) => a.ruta);
			await Promise.all(rutas.map((ruta) => cargarDistrito(cargado.motor, ruta)));
			motor = await abrirLaminas();
		} catch (e) {
			error = String(e);
		}
	});
</script>

<svelte:head><title>Minijuegos. Desarrollo. Revientacajas</title></svelte:head>

<Barra titulo="Minijuegos" detalle="Banco de pruebas">
	<label>
		Cuál
		<select
			class="campo"
			value={cual}
			onchange={(e) => (location.href = `/dev/minijuego?cual=${e.currentTarget.value}`)}
		>
			{#each todos as uno (uno)}<option>{uno}</option>{/each}
		</select>
	</label>
</Barra>

<main id="contenido">
	{#if error}
		<p role="alert">{error}</p>
	{:else if motor && cual}
		{@const suyo = motor}
		<h2>Tablero</h2>
		{#key cual}<Minijuego ficha={suyo.minijuego(cual)} jugar={(jugada) => suyo.jugar(cual, jugada)} />{/key}
	{:else}
		<p>{motor ? 'No hay ningún minijuego en el contenido.' : 'Cargando…'}</p>
	{/if}
</main>

<style>
	main {
		max-width: 75rem;
		margin: 0 auto;
		padding: var(--esp-5);
	}
</style>
