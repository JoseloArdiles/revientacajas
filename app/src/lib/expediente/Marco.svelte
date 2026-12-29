<script lang="ts">
	// El marco del expediente (P19): la placa, los separadores y, debajo, la parte elegida. El llavero y las
	// insignias tienen dirección propia y también son dos de sus partes (canon K67).
	import type { Snippet } from 'svelte';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Separadores from './Separadores.svelte';

	let { titulo, actual, children }: { titulo: string; actual: string; children: Snippet } = $props();

	const PARTES = [
		{ ruta: '/expediente', nombre: 'Resumen' },
		{ ruta: '/llavero', nombre: 'Llavero' },
		{ ruta: '/insignias', nombre: 'Insignias' },
		{ ruta: '/expediente/diario', nombre: 'Diario' }
	];
</script>

<svelte:head><title>{titulo}. Revientacajas</title></svelte:head>

<Barra {titulo}>
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</Barra>
<Separadores nombre="Expediente" partes={PARTES} {actual} />

<main id="contenido">{@render children()}</main>

<style>
	main {
		max-width: 80rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
