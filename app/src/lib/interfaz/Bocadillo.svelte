<script lang="ts">
	// Lo que dice un personaje (CMP-24): su retrato, su nombre y la frase entre comillas angulares.
	import type { Snippet } from 'svelte';
	import type { Personaje } from '#lib/nucleo/motor.ts';
	import type { Gesto } from '#lib/personajes/gestos.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { PERSONAJES } from './personajes.ts';
	import Retrato from './Retrato.svelte';

	interface Props {
		quien: Personaje;
		texto: string;
		gesto?: Gesto;
		/** En una escena, quien habla ya está en el escenario. */
		sinRetrato?: boolean;
		/** El retrato pequeño, para dentro de un panel. */
		pequeno?: boolean;
		/** Lo que va debajo de la frase: botones o una pregunta. */
		children?: Snippet;
	}

	let { quien, texto, gesto, sinRetrato = false, pequeno = false, children }: Props = $props();

	const personaje = $derived(PERSONAJES[quien]);
	// Las comillas las pone el bocadillo. Un texto puede traerlas ya, si cita a la vez dos cosas.
	const frase = $derived(/^«.*»$/s.test(texto) ? texto : `«${texto}»`);
</script>

<div class={['bocadillo', { pequeno, sinRetrato }]}>
	{#if !sinRetrato}<Retrato {quien} {gesto} tam={pequeno ? 48 : 72} />{/if}
	<div class="papel" style:--color={personaje.color}>
		<p class="nombre">{personaje.nombre}</p>
		<p class="frase"><Texto texto={frase} /></p>
		{@render children?.()}
	</div>
</div>

<style>
	.bocadillo {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-3);
	}
	/* Un papel con el canto del color de quien habla, y un pico que lo señala. */
	.papel {
		position: relative;
		flex: 1;
		min-width: 0;
		padding: var(--esp-3) var(--esp-4);
		border-left: 5px solid var(--color);
		border-radius: 0 var(--radio-ficha) var(--radio-ficha) 0;
		background: var(--hoja);
		box-shadow: var(--ficha);
	}
	.papel::before {
		content: '';
		position: absolute;
		top: 1.5rem;
		right: calc(100% + 5px);
		width: 9px;
		height: 18px;
		background: var(--color);
		clip-path: polygon(100% 0, 100% 100%, 0 50%);
	}
	/* En una escena, el pico sube hacia quien habla. */
	.sinRetrato .papel::before {
		top: auto;
		right: auto;
		bottom: 100%;
		left: clamp(3rem, 18%, 8rem);
		width: 22px;
		height: 12px;
		clip-path: polygon(0 100%, 100% 100%, 50% 0);
	}
	.pequeno .papel::before {
		top: 0.9rem;
	}
	.nombre {
		margin: 0;
		font-family: var(--fuente-titulos);
		font-weight: 600;
		line-height: 1.3;
	}
	.frase {
		max-width: var(--medida);
		margin: var(--esp-1) 0 0;
	}
	.pequeno .papel {
		padding: var(--esp-2) var(--esp-4);
	}
</style>
