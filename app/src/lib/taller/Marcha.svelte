<script lang="ts">
	// Lo que se ve mientras se compila, con el botón de parar. Lo que ha pasado al terminar, en una frase, se
	// anuncia aquí mismo.
	import Icono from '#lib/interfaz/Icono.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import { pararTaller } from '#lib/taller.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { taller } from './estado.svelte.ts';

	interface Props {
		/** Por dónde va: «Prueba 2 de 7». */
		avance?: string;
		/** Cómo ha acabado. */
		resumen?: string;
		bien?: boolean;
	}

	let { avance, resumen, bien = false }: Props = $props();
</script>

<div class="marcha">
	<p role="status" class:bien={!taller.trabajando && bien}>
		{#if taller.trabajando}
			{avance ?? 'El Escribano está leyendo tu código…'}
		{:else if resumen}
			{#if bien}<Icono nombre="exito" tam={22} />{/if}<span><Texto texto={resumen} /></span>
		{/if}
	</p>
	{#if taller.trabajando}
		<button class="boton boton--secundario" onclick={() => void pararTaller()}>Parar la compilación</button>
	{/if}
</div>
{#if taller.problema}
	<Problema titulo="El taller no ha podido con eso"><p>{taller.problema}</p></Problema>
{/if}

<style>
	.marcha {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
		min-height: var(--zona-pulsable);
	}
	p[role='status'] {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		margin: 0;
		font-size: 1.125rem;
		font-weight: 600;
	}
	.bien > :global(svg) {
		flex: none;
		color: var(--exito);
	}
</style>
