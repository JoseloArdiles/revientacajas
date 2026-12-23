<script lang="ts">
	// El examen de acceso: 5 ruedas difíciles. Con 4 aciertos se pasa directo a la caja del distrito.
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Ronda from '#lib/ronda/Ronda.svelte';

	let { data }: { data: { parada: Parada } } = $props();
</script>

<Ronda asunto={{ tipo: 'ExamenDeAcceso', parada: data.parada }} />
