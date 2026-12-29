<script lang="ts">
	// La prueba de acceso: 8 ruedas para quien ya sabe de esto. Con 7 aciertos, la parada queda convalidada.
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Ronda from '#lib/ronda/Ronda.svelte';

	let { data }: { data: { parada: Parada } } = $props();
</script>

<Ronda asunto={{ tipo: 'PruebaDeAcceso', parada: data.parada }} />
