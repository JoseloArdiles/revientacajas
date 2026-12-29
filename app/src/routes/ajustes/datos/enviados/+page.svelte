<script lang="ts">
	// Lo que se ha enviado (P38). Lo que se ve está en `datos-uso/Enviado.svelte`, que solo se descarga si esta
	// compilación trae los datos de uso.
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Placa from '#lib/interfaz/Placa.svelte';

	const cargar = import.meta.env.PUBLIC_DATOS_USO ? () => import('#lib/datos-uso/Enviado.svelte') : undefined;

	let abierto = $state(false);
	let problema = $state('');
	const datos = $derived(juego.abierta?.datosDeUso);

	onMount(async () => {
		try {
			await juego.seguir();
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
		}
		abierto = true;
	});
</script>

<svelte:head><title>Lo que se ha enviado. Revientacajas</title></svelte:head>

<header>
	<Placa titulo="Lo que se ha enviado" />
	<a href="/ajustes/datos">Volver a Ajustes</a>
</header>

<main id="contenido">
	{#if problema}
		<p role="alert">{problema}</p>
	{:else if !abierto}
		<p role="status">Abriendo tu partida…</p>
	{:else if cargar && datos}
		{#await cargar() then { default: Enviado }}
			<Enviado {datos} borrarYa={page.url.searchParams.get('borrar') === 'si'} />
		{/await}
	{:else}
		<p>Todavía no se ha enviado nada desde este equipo.</p>
	{/if}
</main>

<style>
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-5);
		padding: var(--esp-4) var(--esp-5) 0;
	}
	header a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
		max-width: 60rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	@media (max-width: 599px) {
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
