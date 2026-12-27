<script lang="ts">
	// Banco de los decorados: el de cada parada como se ve en el juego, en la franja del distrito y detrás de quien
	// habla en una escena, en una pantalla ancha y en un móvil.
	//
	// `?parada=3` enseña solo ese; sirve para las fotos. Los del Archivo y los del Banco se piden por su sala: `?parada=p06b`.
	import { page } from '$app/state';
	import Fondo from '#lib/escena/Fondo.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Busto from '#lib/personajes/Busto.svelte';

	const DECORADOS: [Parada, string, sala?: string][] = [
		[0, 'Estación del Norte'],
		[1, 'Barrio de los Casilleros'],
		[2, 'Mercado de Pesos y Medidas'],
		[3, 'Calle de los Oficios'],
		[4, 'Cocheras del Tranvía'],
		[5, 'El Puerto'],
		[6, 'Archivo Municipal: Ventanillas de consulta', 'p06a'],
		[6, 'Archivo Municipal: Sala de recortes', 'p06b'],
		[7, 'La Jefatura'],
		[8, 'Casino Oriente'],
		[9, 'El Ayuntamiento'],
		[10, 'Gran Hotel Continental'],
		[11, 'Correos y Telégrafos'],
		[12, 'Barrio de los Gremios'],
		[13, 'La Torre del Reloj'],
		[14, 'La Maqueta'],
		[15, 'La Conservera del Muelle'],
		['banco', 'Banco Central: el vestíbulo', 'vestibulo'],
		['banco', 'Banco Central: la cámara', 'camara'],
		['banco', 'Banco Central: el epílogo', 'epilogo']
	];
	const una = $derived(page.url.searchParams.get('parada'));
	const ensena = $derived(DECORADOS.filter(([p, , sala]) => una === null || (sala ?? `${p}`) === una));
</script>

<svelte:head><title>Decorados. Revientacajas</title></svelte:head>

<header><Placa titulo="Decorados" detalle="Banco de pruebas" /></header>

<main id="contenido">
	{#each ensena as [parada, nombre, sala] (nombre)}
		<section aria-label={nombre}>
			<h2>{nombre}</h2>
			<div class="franja"><Fondo {parada} {sala} franja /></div>
			<div class="fila">
				<div class="franja movil"><Fondo {parada} {sala} franja /></div>
				<div class="escena movil">
					<Fondo {parada} {sala} />
					<div class="actor"><Busto quien="Jefe" /></div>
				</div>
				<div class="escena entera"><Fondo {parada} {sala} /></div>
			</div>
			<div class="escena ancha">
				<Fondo {parada} {sala} />
				<div class="actor"><Busto quien="Jefe" /></div>
			</div>
		</section>
	{/each}
</main>

<style>
	header {
		padding: var(--esp-4) var(--esp-5) 0;
	}
	main {
		padding: var(--esp-5);
	}
	section {
		display: grid;
		gap: var(--esp-4);
		margin-bottom: var(--esp-6);
	}
	h2 {
		margin: 0;
	}
	.fila {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-4);
	}
	/* Las medidas de la franja del distrito y las del escenario de `Escena.svelte`. */
	.franja {
		overflow: hidden;
		max-width: 69rem;
		height: 10.5rem;
		border-bottom: 3px solid var(--laton);
		border-radius: var(--radio-ficha);
	}
	.franja.movil {
		width: min(100%, 21.375rem);
		height: 11.6rem;
	}
	.escena {
		position: relative;
		overflow: hidden;
		border-bottom: 3px solid var(--laton);
	}
	.escena.movil {
		width: min(100%, 24.375rem);
		height: 30rem;
	}
	.escena.entera {
		width: min(100%, 60rem);
		aspect-ratio: 1200 / 520;
	}
	.escena.ancha {
		height: 27.5rem;
	}
	.actor {
		position: absolute;
		bottom: 0;
		left: max(var(--esp-5), calc(50% - 26rem + var(--esp-5)));
		height: min(90%, 24rem);
		aspect-ratio: 200 / 240;
	}
</style>
