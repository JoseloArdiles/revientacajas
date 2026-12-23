<script lang="ts">
	// Lo que dice un personaje (CMP-24): su retrato, su nombre y la frase entre comillas angulares.
	import type { Snippet } from 'svelte';
	import type { Personaje } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { PERSONAJES } from './personajes.ts';
	import Retrato from './Retrato.svelte';

	interface Props {
		quien: Personaje;
		texto: string;
		/** El retrato pequeño, para dentro de un panel. */
		pequeno?: boolean;
		/** Lo que va debajo de la frase: botones o una pregunta. */
		children?: Snippet;
	}

	let { quien, texto, pequeno = false, children }: Props = $props();

	const personaje = $derived(PERSONAJES[quien]);
	// Las comillas las pone el bocadillo. Un texto puede traerlas ya, si cita a la vez dos cosas.
	const frase = $derived(/^«.*»$/s.test(texto) ? texto : `«${texto}»`);
</script>

<div class={['bocadillo', { pequeno }]}>
	<Retrato {quien} tam={pequeno ? 48 : 72} />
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
	.papel {
		flex: 1;
		min-width: 0;
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow:
			inset 4px 0 0 var(--color),
			var(--relieve-1);
	}
	.nombre {
		margin: 0;
		font-family: var(--fuente-titulos);
		font-weight: 600;
		line-height: 1.3;
	}
	.frase {
		max-width: 64ch;
		margin: var(--esp-1) 0 0;
	}
	.pequeno .papel {
		padding: var(--esp-2) var(--esp-4);
	}
</style>
