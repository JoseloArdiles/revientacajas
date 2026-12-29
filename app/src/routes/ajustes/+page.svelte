<script lang="ts">
	// El índice de Ajustes: en el móvil es la primera pantalla; en una pantalla ancha ya está al lado de cada
	// sección, así que se pasa a la primera.
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { SECCIONES } from '#lib/ajustes/secciones.ts';
	import Placa from '#lib/interfaz/Placa.svelte';

	onMount(() => {
		if (matchMedia('(min-width: 800px)').matches) void goto('/ajustes/aspecto', { replace: true });
	});
</script>

<svelte:head><title>Ajustes. Revientacajas</title></svelte:head>

<header>
	<Placa titulo="Ajustes" />
	<a href="/">Volver a la portada</a>
</header>

<main id="contenido">
	<ul>
		{#each SECCIONES as { id, nombre, que } (id)}
			<li><a href="/ajustes/{id}"><strong>{nombre}</strong> <span>{que}</span></a></li>
		{/each}
	</ul>
</main>

<style>
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3);
		padding: var(--esp-3) var(--esp-3) 0;
	}
	header a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	main {
		padding: var(--esp-4) var(--esp-3);
	}
	ul {
		display: grid;
		gap: var(--esp-2);
		max-width: 40rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li a {
		display: grid;
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-boton);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
		color: var(--texto);
		text-decoration: none;
	}
	li span {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
