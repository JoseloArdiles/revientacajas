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
	import { seguirLosTextosFaciles } from '#lib/texto/facil.svelte.ts';

	let motor = $state.raw<Motor>();
	let retos = $state.raw<string[]>([]);
	let error = $state('');

	const id = $derived(page.params.id ?? '');
	const semilla = $derived(BigInt(page.url.searchParams.get('semilla') ?? 1));

	interface Distrito {
		parada: number | 'banco';
		archivos?: { ruta: string }[];
	}
	let distritos: Distrito[] = [];

	/** Los textos de esas paradas. En el Archivo, los retos que pregunta el plan van en los archivos de las dos salas. */
	async function leer(cuales: Distrito[]) {
		const rutas = cuales.flatMap((d) => d.archivos ?? []).map((a) => a.ruta);
		const textos = await Promise.all(rutas.map(descargarContenido));
		const suyos = textos.flatMap((t) => (JSON.parse(t) as { retos: { id: string }[] }).retos.map((r) => r.id));
		return { rutas, suyos: [...new Set(suyos)] };
	}

	/** La lista entera pesa 3 MB: se lee al ir a elegir otro. */
	let enteros = false;
	async function todos() {
		if (enteros) return;
		enteros = true;
		retos = (await leer(distritos)).suyos;
	}

	seguirLosTextosFaciles();

	onMount(async () => {
		try {
			const indice = await descargarContenido('indice.json');
			distritos = (JSON.parse(indice) as { distritos: Distrito[] }).distritos;
			const cargado = await cargarMotor(indice);
			// `PF3.2` es del Banco Central. Los `R06` y los `R07` son de las dos salas del Archivo, la parada 6: desde ahí, el
			// número va uno por delante de la parada.
			const numero = Number(/\d+/.exec(id)?.[0]);
			const parada = id.startsWith('PF') ? 'banco' : numero > 6 ? numero - 1 : numero;
			let { rutas, suyos } = await leer(distritos.filter((d) => d.parada === parada));
			if (!suyos.includes(id)) ({ rutas, suyos } = await leer(distritos));
			retos = suyos;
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
		<select
			class="campo"
			value={id}
			onfocus={() => void todos()}
			onchange={(e) => (location.href = `/dev/reto/${e.currentTarget.value}`)}
		>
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
