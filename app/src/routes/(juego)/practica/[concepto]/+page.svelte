<script lang="ts">
	// La mesa de trabajo (P08.18): ruedas sueltas de una llave, sin alarmas ni botín, hasta que se quiera parar.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Ronda from '#lib/ronda/Ronda.svelte';
	import { cuandoVuelve } from '#lib/ronda/rondas.ts';
	import { sinMarcas } from '#lib/textos.ts';

	let { params }: { params: { concepto: string } } = $props();

	const llave = $derived.by(() => {
		void juego.vista;
		return juego.motor.llavero().find((l) => l.concepto === params.concepto);
	});
	const hoy = $derived(juego.vista?.hoy.dia ?? 0);
	/** Qué cambia al practicarla hoy: solo sube si ya tocaba repasarla. */
	const nota = $derived.by(() => {
		const sinPrisa = 'Práctica: sin alarmas ni botín, y con las pistas gratis.';
		const toca = llave?.proximo_repaso;
		if (toca === null || toca === undefined) return sinPrisa;
		return toca <= hoy
			? `${sinPrisa} A esta llave le toca repaso, así que hoy cuenta.`
			: `${sinPrisa} A esta llave le toca repaso ${cuandoVuelve(toca, hoy)}: practicar hoy no la sube, pero un fallo lo adelanta a mañana.`;
	});
</script>

<Ronda
	asunto={{ tipo: 'Practica', concepto: params.concepto }}
	detalle={llave && sinMarcas(llave.nombre)}
	{nota}
/>
