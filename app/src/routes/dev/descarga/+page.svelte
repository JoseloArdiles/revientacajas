<script lang="ts">
	// La descarga de la versión de escritorio como se verá con un instalador publicado. Los datos son de mentira.
	import { descargaDe } from '#lib/instalador/instalador.ts';
	import Instalador from '#lib/instalador/Instalador.svelte';

	const DE_MENTIRA = descargaDe(
		'https://github.com/JoseloArdiles/revientacajas/releases/download/v0.2.0/Revientacajas_0.2.0_x64-setup.exe',
		'0123456789ABCDEF'.repeat(4)
	);
</script>

<svelte:head><title>Descarga de prueba. Revientacajas</title></svelte:head>

<main id="contenido">
	<h1>Descarga de prueba</h1>
	<p>Con datos de mentira: el enlace no lleva a ningún archivo.</p>
	<Instalador descarga={DE_MENTIRA} />
</main>

<style>
	main {
		max-width: 52rem;
		margin-inline: auto;
		padding: var(--esp-5) var(--esp-3);
	}
</style>
