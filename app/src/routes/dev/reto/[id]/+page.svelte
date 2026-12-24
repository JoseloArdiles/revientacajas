<script lang="ts">
	// Un reto suelto, sin caja ni partida (plan 4.12.1): para escribirlos y para ver cómo queda cada tipo. Solo
	// existe en desarrollo (ver `+page.ts`).
	//
	// `/dev/reto/R05.51`; con `?semilla=7`, las opciones salen en otro orden.
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import Pregunta from '#lib/cerradura/Pregunta.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import { leerIndice } from '#lib/nucleo/indice.ts';
	import { cargarDistrito, cargarMotor, descargarContenido, type Motor } from '#lib/nucleo/motor.ts';

	let motor = $state.raw<Motor>();
	let retos = $state.raw<string[]>([]);
	let error = $state('');

	const id = $derived(page.params.id ?? '');
	const semilla = $derived(BigInt(page.url.searchParams.get('semilla') ?? 1));

	onMount(async () => {
		try {
			const indice = await descargarContenido('indice.json');
			const { distritos } = JSON.parse(indice) as { distritos: { archivos?: { ruta: string }[] }[] };
			const cargado = await cargarMotor(indice);
			const rutas = distritos.flatMap((d) => d.archivos ?? []).map((a) => a.ruta);
			const textos = await Promise.all(rutas.map(descargarContenido));
			// En el Archivo, los que pregunta el plan van en los archivos de las dos salas.
			retos = [
				...new Set(textos.flatMap((t) => (JSON.parse(t) as { retos: { id: string }[] }).retos.map((r) => r.id)))
			];
			for (const ruta of rutas) await cargarDistrito(cargado.motor, ruta);
			juego.indice = await leerIndice();
			motor = cargado.motor;
		} catch (e) {
			error = String(e);
		}
	});
</script>

<svelte:head><title>Reto {id}. Desarrollo. Revientacajas</title></svelte:head>

<Barra titulo="Reto {id}" detalle="Banco de pruebas">
	<label>
		Reto
		<select class="campo" value={id} onchange={(e) => (location.href = `/dev/reto/${e.currentTarget.value}`)}>
			{#each retos as uno (uno)}<option>{uno}</option>{/each}
		</select>
	</label>
</Barra>

<main id="contenido" data-listo={motor ? '' : undefined}>
	{#if error}
		<p role="alert">{error}</p>
	{:else if motor}
		{#key `${id} ${semilla}`}<Pregunta {id} {semilla} {motor} />{/key}
	{:else}
		<p>Cargando…</p>
	{/if}
</main>

<style>
	main {
		padding: var(--esp-5);
	}
</style>
