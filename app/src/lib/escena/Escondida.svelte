<script lang="ts">
	// Una escena secreta, en la ficha de su distrito. No sale sola ni se anuncia: es alguien que está ahí, y se le puede hacer caso o no.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Escena from './Escena.svelte';
	import { salaQueToca } from './salas.ts';

	let { parada }: { parada: Parada } = $props();

	const id = $derived(juego.escenaEscondida(parada));
	const escena = $derived(id === undefined ? undefined : juego.motor.escena(id));
	const cajas = $derived(juego.vista?.cajas.filter((c) => c.parada === parada) ?? []);
	let abierta = $state(false);

	function vista(cual: string) {
		abierta = false;
		void juego
			.jugar({ tipo: 'RegistrarExploracion', exploracion: { tipo: 'Escena', escena: cual } })
			.catch(console.error);
	}
</script>

{#if escena}
	<button class="boton boton--texto" onclick={() => (abierta = true)}>
		<Icono nombre="lupa" />{escena.titulo}
	</button>
	{#if abierta}
		<Escena
			{escena}
			{parada}
			sala={salaQueToca(cajas, escena.cuando)}
			alTerminar={() => vista(escena.id)}
		/>
	{/if}
{/if}
