<script lang="ts">
	// El parte de la inspectora (P11, plan 4.7.3): el programa compiló y se detuvo al ejecutarse. Es otra cosa que la
	// ficha del Escribano, y se tiene que notar: hoja de libreta, banda gris azulada y la linterna, que es solo suya.
	import Icono from '#lib/interfaz/Icono.svelte';
	import Papel from '#lib/interfaz/Papel.svelte';
	import Retrato from '#lib/interfaz/Retrato.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import { loQueDiceMontero } from './panicos.ts';

	let { linea, mensaje }: { linea: number; mensaje: string } = $props();

	const dice = $derived(loQueDiceMontero(mensaje));
</script>

<Papel tipo="parte" etiqueta="Parte de la inspectora">
	<h3>
		<span class="icono"><Icono nombre="linterna" /></span> Se detuvo al ejecutar, en la línea {linea}
	</h3>
	<div class="dice">
		<Retrato quien="Montero" gesto="serio" tam={56} />
		<p><span class="quien">Montero</span><Texto texto={`«${dice.cita}»`} /></p>
	</div>
	<p>
		<strong>El programa compiló.</strong> El Escribano no podía verlo, <Texto texto={dice.porque} />.
	</p>
	<p class="rotulo">Lo que dejó dicho el programa:</p>
	<p class="mensaje" lang="en" translate="no">{mensaje}</p>
</Papel>

<style>
	h3 {
		margin: 0 0 var(--esp-3);
		font-size: 1.125rem;
	}
	.icono :global(svg) {
		vertical-align: -0.2em;
		color: var(--info);
	}
	.dice {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-3);
	}
	.dice p {
		min-width: 0;
		margin: 0;
	}
	p {
		margin: var(--esp-3) 0 0;
	}
	.quien {
		display: block;
		font-family: var(--fuente-titulos);
		font-weight: 600;
		line-height: 1.3;
	}
	.rotulo {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.mensaje {
		margin-top: var(--esp-1);
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-family: var(--fuente-codigo);
		font-size: calc(1rem * var(--escala-codigo, 1));
		overflow-wrap: anywhere;
	}
</style>
