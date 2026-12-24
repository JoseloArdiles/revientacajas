<script lang="ts">
	// Ajustes (P22, plan 4.11.1): diez secciones. Cada cambio se aplica y se guarda al momento, sin botón «Guardar».
	import { onMount } from 'svelte';
	import { afterNavigate } from '$app/navigation';
	import Ajuste from '#lib/ajustes/Ajuste.svelte';
	import { cambios } from '#lib/ajustes/cambios.svelte.ts';
	import ElTaller from '#lib/ajustes/ElTaller.svelte';
	import { FICHAS } from '#lib/ajustes/fichas.ts';
	import Informacion from '#lib/ajustes/Informacion.svelte';
	import Muestra from '#lib/ajustes/Muestra.svelte';
	import { SECCIONES } from '#lib/ajustes/secciones.ts';
	import TuPerfil from '#lib/ajustes/TuPerfil.svelte';
	import TusDatos from '#lib/ajustes/TusDatos.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { paneles } from '#lib/interfaz/paneles.svelte.ts';
	import Placa from '#lib/interfaz/Placa.svelte';
	import ConmutadorTema from '#lib/tema/ConmutadorTema.svelte';

	let { data } = $props();

	const seccion = $derived(data.seccion);
	const grupos = $derived(FICHAS[seccion.id] ?? []);
	const fichas = $derived(grupos.flatMap((g) => g.fichas));
	/** Lo que se guarda dentro de la partida. */
	const pidePartida = $derived(seccion.id === 'juego' || seccion.id === 'perfil');

	let abriendo = $state(true);
	let problema = $state('');
	let contenido: HTMLElement;

	onMount(async () => {
		try {
			await juego.seguir();
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
		}
		abriendo = false;
	});

	afterNavigate(({ from, to }) => {
		cambios.olvidar();
		// De una sección a otra no cambia el título de la pantalla: el foco va al de la sección.
		if (from?.route.id === to?.route.id) contenido.focus();
	});
</script>

<svelte:head><title>Ajustes: {seccion.nombre.toLowerCase()}. Revientacajas</title></svelte:head>

<a class="saltar" href="#seccion">Saltar a los ajustes</a>

<header>
	<Placa titulo="Ajustes" detalle="Se aplican y se guardan al momento" />
	<div class="herramientas">
		<a href="/">Volver a la portada</a>
		<ConmutadorTema />
	</div>
</header>

<div class="pantalla">
	<nav aria-label="Secciones de ajustes">
		<a class="todas" href="/ajustes">Todas las secciones</a>
		<ul>
			{#each SECCIONES as s (s.id)}
				<li>
					<a href="/ajustes/{s.id}" aria-current={s.id === seccion.id ? 'page' : undefined}>{s.nombre}</a>
				</li>
			{/each}
		</ul>
	</nav>

	<main id="seccion" bind:this={contenido} aria-labelledby="titulo-seccion" tabindex="-1">
		<h2 id="titulo-seccion">{seccion.nombre}</h2>

		{#if pidePartida && !juego.vista}
			{#if abriendo}
				<p role="status">Abriendo tu partida…</p>
			{:else if problema}
				<p role="alert">{problema}</p>
			{:else}
				<p>Estos ajustes van dentro de la partida, y todavía no has empezado ninguna.</p>
				<p><a class="boton boton--principal" href="/bienvenida">Empezar el golpe</a></p>
			{/if}
		{:else if seccion.id === 'perfil' && juego.vista}
			<TuPerfil guardado={juego.vista.perfil} />
		{:else if seccion.id === 'datos'}
			{#if !abriendo}<TusDatos />{/if}
		{:else if seccion.id === 'taller'}
			<ElTaller />
		{:else if seccion.id === 'informacion'}
			<Informacion />
		{:else}
			{#each grupos as { titulo, fichas }, i (i)}
				{#if titulo}<h3>{titulo}</h3>{/if}
				{#each fichas as ficha (ficha.id)}
					{#if ficha.haceFalta?.() !== false}<Ajuste {ficha} />{/if}
				{/each}
			{/each}
			{#if seccion.id === 'aspecto' || seccion.id === 'lectura'}<Muestra />{/if}
		{/if}

		{#if seccion.id === 'accesibilidad'}
			<p>
				<button class="boton boton--texto" onclick={() => (paneles.abierto = 'atajos')}>
					Ver los atajos de teclado
				</button>
			</p>
		{/if}

		<div class="pie">
			{#if fichas.length > 0 && (!pidePartida || juego.vista)}
				<button
					class="boton boton--secundario"
					onclick={() => void cambios.restablecer(fichas, seccion.nombre)}
				>
					Restablecer esta sección
				</button>
			{/if}
			<p role="status">
				{cambios.aviso}
				{#if cambios.deshacer}
					<button class="boton boton--texto" onclick={cambios.deshacer}>Deshacer</button>
				{/if}
			</p>
		</div>
	</main>
</div>

<style>
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-5);
		padding: var(--esp-5) var(--esp-5) 0;
	}
	.herramientas {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4);
	}
	.herramientas a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}

	.pantalla {
		display: grid;
		grid-template-columns: 13rem minmax(0, 1fr);
		align-items: start;
		gap: var(--esp-5);
		max-width: 80rem;
		padding: var(--esp-5);
	}
	nav {
		position: sticky;
		top: var(--esp-4);
	}
	.todas {
		display: none;
	}
	ul {
		display: grid;
		gap: 2px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	nav a {
		display: flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		padding: 6px 12px;
		border-radius: var(--radio-boton);
		color: var(--texto);
		font-weight: 600;
		text-decoration: none;
	}
	nav a:hover {
		background: var(--esmalte-alto);
	}
	nav a[aria-current='page'] {
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
	}

	main {
		min-width: 0;
		max-width: 60rem;
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--puerta);
	}
	main:focus:not(:focus-visible) {
		outline: none;
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.75rem;
	}
	h3 {
		margin: var(--esp-5) 0 0;
		color: var(--texto-tenue);
		font-size: 1.25rem;
	}
	h2 + h3 {
		margin-top: var(--esp-3);
	}
	.pie {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
		margin-top: var(--esp-5);
	}
	.pie p {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}

	/* En el móvil el índice es otra pantalla: aquí solo está el camino de vuelta. */
	@media (max-width: 799px) {
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
		.pantalla {
			grid-template-columns: minmax(0, 1fr);
			gap: var(--esp-2);
			padding: var(--esp-3);
		}
		nav {
			position: static;
		}
		nav ul {
			display: none;
		}
		nav .todas {
			display: inline-flex;
			color: var(--laton);
			text-decoration: underline;
			text-underline-offset: 0.2em;
		}
		main {
			padding: var(--esp-4);
		}
	}
</style>
