<script lang="ts">
	// La revisión del Jefe: dos ruedas por cada llave floja, antes de la caja del distrito. Nunca es obligatoria.
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Ronda from '#lib/ronda/Ronda.svelte';

	let { data }: { data: { parada: Parada } } = $props();
</script>

<Ronda asunto={{ tipo: 'Revision', parada: data.parada }} />
