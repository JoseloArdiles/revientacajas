<script lang="ts">
	// Banco de los retratos (ART-P): cada personaje con sus seis gestos, en grande y en su medallón, y la prueba de
	// silueta del plan 5.6.2: rellenos de negro, no se tienen que confundir.
	import Placa from '#lib/interfaz/Placa.svelte';
	import { PERSONAJES } from '#lib/interfaz/personajes.ts';
	import Retrato from '#lib/interfaz/Retrato.svelte';
	import type { Personaje } from '#lib/nucleo/motor.ts';
	import Fondo from '#lib/escena/Fondo.svelte';
	import Busto from '#lib/personajes/Busto.svelte';
	import Carrito from '#lib/personajes/Carrito.svelte';
	import ElJefeEntero from '#lib/personajes/ElJefeEntero.svelte';
	import Escribano, { type Postura } from '#lib/personajes/Escribano.svelte';
	import { GESTOS } from '#lib/personajes/gestos.ts';

	const POSTURAS: Postura[] = ['leyendo', 'aprobando', 'rechazando'];
	const TODOS = Object.entries(PERSONAJES) as [Personaje, { nombre: string }][];
</script>

<svelte:head><title>Retratos. Revientacajas</title></svelte:head>

<header><Placa titulo="Retratos" detalle="Banco de pruebas" /></header>

<main id="contenido">
	{#each TODOS as [quien, { nombre }] (quien)}
		<section aria-label={nombre}>
			<h2>{nombre}</h2>
			<div class="fila">
				{#each GESTOS as gesto (gesto)}
					<figure>
						<div class="busto"><Busto {quien} {gesto} /></div>
						<figcaption>{gesto}</figcaption>
					</figure>
				{/each}
				<figure class="pequenos">
					<Retrato {quien} />
					<Retrato {quien} tam={48} />
					<figcaption>medallón</figcaption>
				</figure>
				<figure>
					<div class="busto"><div class="silueta"><Busto {quien} /></div></div>
					<figcaption>silueta</figcaption>
				</figure>
			</div>
		</section>
	{/each}
	<section aria-label="De cuerpo entero">
		<h2>El Jefe, de cuerpo entero</h2>
		<div class="fila">
			{#each GESTOS as gesto, i (gesto)}
				<figure>
					<div class="entero"><ElJefeEntero {gesto} baston={i % 2 === 0} guantes={i < 4} /></div>
					<figcaption>{gesto}</figcaption>
				</figure>
			{/each}
			<figure>
				<div class="entero"><div class="silueta"><ElJefeEntero /></div></div>
				<figcaption>silueta</figcaption>
			</figure>
		</div>
	</section>
	<section aria-label="Posturas y carrito">
		<h2>El Escribano en su ventanuco y el carrito del Tuerto</h2>
		<div class="fila">
			{#each POSTURAS as postura (postura)}
				<figure>
					<div class="postura"><Escribano {postura} /></div>
					<figcaption>{postura}</figcaption>
				</figure>
				<figure>
					<div class="postura pequena"><Escribano {postura} /></div>
				</figure>
			{/each}
			{#each [0, 2] as usadas (usadas)}
				<figure>
					<div class="carrito"><Carrito {usadas} silenciador={usadas === 0} /></div>
					<figcaption>{usadas} pistas usadas</figcaption>
				</figure>
			{/each}
		</div>
	</section>
	<h2>Fondos</h2>
	<div class="fila">
		{#each [0, 1, 2, 5] as parada (parada)}<div class="fondo"><Fondo {parada} /></div>{/each}
	</div>
</main>

<style>
	header {
		padding: var(--esp-4) var(--esp-5) 0;
	}
	main {
		padding: var(--esp-5);
	}
	h2 {
		margin: 0 0 var(--esp-2);
	}
	.fila {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-4);
		margin-bottom: var(--esp-5);
	}
	figure {
		margin: 0;
		text-align: center;
	}
	.busto {
		width: 8rem;
		height: 9.6rem;
		border-radius: var(--radio-ventanilla);
		background: var(--esmalte-alto);
		overflow: hidden;
	}
	.entero {
		width: 10rem;
		height: 20rem;
		border-radius: var(--radio-ventanilla);
		background: var(--esmalte-alto);
	}
	.postura {
		width: 10rem;
		height: 10rem;
	}
	.pequena {
		width: 5rem;
		height: 5rem;
	}
	.carrito {
		width: 18rem;
	}
	.fondo {
		width: 36rem;
		height: 15.6rem;
	}
	.pequenos {
		display: grid;
		justify-items: center;
		align-content: start;
		gap: var(--esp-2);
	}
	/* La del Escribano, sin su ventanuco. */
	.silueta :global(.ventanuco) {
		display: none;
	}
	.silueta {
		height: 100%;
		filter: brightness(0);
	}
</style>
