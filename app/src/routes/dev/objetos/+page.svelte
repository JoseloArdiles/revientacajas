<script lang="ts">
	// Banco de lo que se gana y se compra (A210 y A306): Ferro con cada accesorio y con todos, sus gestos, las portadas
	// del Cuaderno, las anillas del llavero y las llaves a las que se les quita el óxido.
	import { ACCESORIOS } from '#lib/coleccion/accesorios.ts';
	import Anilla from '#lib/coleccion/Anilla.svelte';
	import { ANILLAS } from '#lib/coleccion/anillas.ts';
	import FerroVestido from '#lib/coleccion/FerroVestido.svelte';
	import Portada from '#lib/coleccion/Portada.svelte';
	import { PORTADAS } from '#lib/coleccion/portadas.ts';
	import Llave from '#lib/interfaz/Llave.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';

	const TODOS = Object.keys(ACCESORIOS);
	let andando = $state(false);
	/** Para volver a ver el gesto de celebrar y la pasada de lija. */
	let vez = $state(0);
	let pasadas = $state(0);
</script>

<svelte:head><title>Objetos. Revientacajas</title></svelte:head>

<header><Placa titulo="Objetos" detalle="Banco de pruebas" /></header>

<main id="contenido">
	<h2>Ferro</h2>
	<p>
		<button class="boton boton--secundario" aria-pressed={andando} onclick={() => (andando = !andando)}>Andar</button>
		<button class="boton boton--secundario" onclick={() => vez++}>Celebrar</button>
	</p>
	<div class="fila">
		{#each [[], ...TODOS.map((id) => [id]), TODOS.slice(1, 5), TODOS] as ids (ids.join())}
			<figure>
				<div class="ferro"><FerroVestido {ids} {andando} senala={!andando} /></div>
				<div class="ferro">{#key vez}<FerroVestido {ids} celebra={vez > 0} />{/key}</div>
				<div class="chico"><FerroVestido {ids} senala /></div>
				<figcaption>{ids.length > 1 ? `${ids.length} a la vez` : (ids[0] ?? 'sin nada')}</figcaption>
			</figure>
		{/each}
	</div>

	<h2>Portadas del Cuaderno</h2>
	<div class="fila">
		{#each Object.keys(PORTADAS) as id (id)}
			<figure>
				<Portada {id} ancho={132} /><Portada {id} ancho={48} />
				<figcaption>{id}</figcaption>
			</figure>
		{/each}
	</div>

	<h2>Anillas del llavero</h2>
	<div class="fila">
		{#each Object.keys(ANILLAS) as id (id)}
			<figure>
				<div class="anilla"><Anilla {id} /></div>
				<figcaption>{id}</figcaption>
			</figure>
		{/each}
	</div>

	<h2>La lija</h2>
	<p><button class="boton boton--secundario" onclick={() => pasadas++}>Pasar la lija</button></p>
	{#key pasadas}
		<div class="fila">
			{#each ['leve', 'medio', 'fuerte'] as const as lijada (lijada)}
				<figure>
					<Llave talla="tallada" dientes={2} {lijada} muda />
					<Llave talla="pulida" {lijada} tam={24} muda />
					<figcaption>Tenía óxido {lijada}</figcaption>
				</figure>
			{/each}
		</div>
	{/key}
</main>

<style>
	header {
		padding: var(--esp-4) var(--esp-5) 0;
	}
	main {
		padding: var(--esp-5);
	}
	.fila {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(15rem, 1fr));
		gap: var(--esp-5);
		margin-bottom: var(--esp-5);
	}
	figure {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: var(--esp-3);
		margin: 0;
	}
	figcaption {
		flex-basis: 100%;
		font-size: 1rem;
	}
	.ferro {
		width: 7rem;
		margin-top: var(--esp-4);
	}
	.chico {
		width: 4rem;
	}
	.anilla {
		width: 10rem;
	}
</style>
