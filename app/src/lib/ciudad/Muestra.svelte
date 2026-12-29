<script lang="ts">
	// Un edificio de la maqueta, suelto: para la tarjeta de su obra y para ver cómo queda antes de pagarla. De adorno.
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { edificioDe } from './edificios.ts';
	import Levantado from './Levantado.svelte';
	import { recuadroDe } from './suelo.ts';

	let { parada, obra }: { parada: Parada; obra: boolean } = $props();

	const cuadro = $derived(recuadroDe(edificioDe(parada)));
</script>

<svg viewBox="{cuadro.x} {cuadro.y} {cuadro.ancho} {cuadro.alto}" aria-hidden="true" focusable="false">
	<Levantado {parada} encendido {obra} />
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: 100%;
	}
</style>
