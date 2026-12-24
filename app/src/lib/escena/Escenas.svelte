<script lang="ts">
	// Las escenas que tocan en una parada, una detrás de otra. Cuando ya se han visto todas no pinta nada.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Escena from './Escena.svelte';

	let { parada }: { parada: Parada } = $props();

	const id = $derived(juego.escenaPendiente(parada));
	const escena = $derived(id === undefined ? undefined : juego.motor.escena(id));

	function vista(cual: string) {
		void juego
			.jugar({ tipo: 'RegistrarExploracion', exploracion: { tipo: 'Escena', escena: cual } })
			.catch(console.error);
	}
</script>

{#if escena}
	{#key escena.id}<Escena {escena} {parada} alTerminar={() => vista(escena.id)} />{/key}
{/if}
