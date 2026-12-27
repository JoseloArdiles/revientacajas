<script lang="ts">
	// La mesa de trabajo con una parada entera (P08.18): sus llaves talladas, mezcladas, hasta que se quiera parar.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Ronda from '#lib/ronda/Ronda.svelte';

	let { data }: { data: { parada: Parada } } = $props();

	const nombre = $derived(juego.vista?.paradas.find((p) => p.parada === data.parada)?.nombre);
</script>

<Ronda
	asunto={{ tipo: 'PracticaDeParada', parada: data.parada }}
	detalle={nombre && `${nombre}: todas las llaves`}
	nota="Práctica: sin alarmas ni botín, y con las pistas gratis. Cuenta para cada llave solo si toca repasarla; si no, un fallo adelanta su repaso a mañana."
/>
