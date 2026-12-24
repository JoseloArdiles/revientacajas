<script lang="ts">
	// Los subtítulos de sonido (CMP-28, plan 5.13.7): lo que suena, abajo a la izquierda y entre corchetes. Va una sola
	// vez, en el marco, y es también quien pone en marcha el sonido.
	//
	// El lector de pantalla no la lee: ya recibe cada cosa con su propio texto, y dos veces solo estorbaría.
	import { onMount } from 'svelte';
	import { comoSeLee } from '#lib/audio/subtitulos.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';

	onMount(() => sonido.iniciar());
</script>

<ul
	class={{ grande: ajustes.sonido.subtitulosTamano === 'grande' }}
	aria-hidden="true"
	data-testid="subtitulos-de-sonido"
>
	{#each sonido.lineas as linea (linea.texto)}
		<li>{comoSeLee(linea)}</li>
	{/each}
</ul>

<style>
	ul {
		position: fixed;
		z-index: 45;
		bottom: var(--esp-4);
		left: var(--esp-4);
		display: grid;
		justify-items: start;
		gap: var(--esp-1);
		max-width: calc(100vw - 2 * var(--esp-4));
		margin: 0;
		padding: 0;
		font-size: 1rem;
		list-style: none;
		/* Se puede pulsar lo que quede debajo: nunca estorba. */
		pointer-events: none;
	}
	.grande {
		font-size: 1.5rem;
	}
	li {
		padding: 2px 12px;
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow:
			var(--grabado),
			0 0 0 1px var(--borde);
		color: var(--texto);
		font-weight: 600;
		line-height: 1.5;
	}
	@media (max-width: 599px) {
		ul {
			bottom: var(--esp-3);
			left: var(--esp-3);
		}
	}
	@media print {
		ul {
			display: none;
		}
	}
</style>
