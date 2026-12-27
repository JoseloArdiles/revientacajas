<script lang="ts">
	// «Noches libres»: el menú de esta noche cuando ya se ha dado el golpe del siglo. Se descarga solo entonces, para que
	// la primera pantalla del juego no pese más.
	import Entrada from '#lib/interfaz/Entrada.svelte';
	import type { VistaPartida } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { paraEstaNoche } from './noches.ts';

	let { vista }: { vista: VistaPartida } = $props();
</script>

{#each paraEstaNoche(vista, esEscritorio()) as entrada, i (entrada.href)}
	<Entrada {...entrada} principal={i === 0} />
{/each}
