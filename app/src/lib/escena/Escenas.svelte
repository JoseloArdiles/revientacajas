<script lang="ts">
	// Las escenas que tocan en una parada, una detrás de otra. Cuando ya se han visto todas no pinta nada.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import type { Parada, Escena as UnaEscena } from '#lib/nucleo/motor.ts';
	import Escena from './Escena.svelte';
	import { salaQueToca } from './salas.ts';

	interface Props {
		parada: Parada;
		/** Se acaba de ver una escena, entera o saltada. */
		alVer?: (escena: UnaEscena) => void;
	}

	let { parada, alVer }: Props = $props();

	const id = $derived(juego.escenaPendiente(parada));
	const escena = $derived(id === undefined ? undefined : juego.motor.escena(id));
	const cajas = $derived(juego.vista?.cajas.filter((c) => c.parada === parada) ?? []);

	function vista(cual: UnaEscena) {
		// Antes de apuntarla: al apuntarla deja de estar pendiente, y quien la enseña ya puede irse a otra pantalla.
		alVer?.(cual);
		void juego
			.jugar({ tipo: 'RegistrarExploracion', exploracion: { tipo: 'Escena', escena: cual.id } })
			.catch(console.error);
	}
</script>

{#if escena}
	{#key escena.id}
		<Escena
			{escena}
			{parada}
			sala={salaQueToca(cajas, escena.cuando)}
			alTerminar={() => vista(escena)}
		/>
	{/key}
{/if}
