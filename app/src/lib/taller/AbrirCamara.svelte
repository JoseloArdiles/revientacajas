<script lang="ts">
	// La cámara del Banco Central, cuando la fase con la que se abre se ha escrito en el taller: se la ve abrirse igual que
	// al montarla, por encima de la mesa, y después se vuelve a lo que se estaba leyendo.
	import { onDestroy, onMount } from 'svelte';
	import AlAbrirla from '#lib/cerradura/AlAbrirla.svelte';
	import { anunciador } from '#lib/director/anunciador.ts';
	import { Director } from '#lib/director/director.ts';
	import { hayQueLeerLaPuerta, puesta } from '#lib/director/puesta.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import type { Evento, VistaPartida } from '#lib/nucleo/motor.ts';

	interface Props {
		eventos: readonly Evento[];
		vista: VistaPartida;
		alAcabar: () => void;
	}
	let { eventos, vista, alAcabar }: Props = $props();

	const movimiento = ajustes.resuelto?.movimiento ?? 'completo';
	const ajusteApertura = ajustes.valores.apertura;
	let espera = $state(false);
	let leida = false;
	let fuera = false;

	const suyo = sonido.deUnaCaja();
	const director = new Director({
		anunciador: anunciador(),
		sonido: suyo,
		alAcabar: () => {
			if (fuera) return;
			if (!leida && hayQueLeerLaPuerta({ eventos, movimiento, ajusteApertura })) espera = true;
			else alAcabar();
		}
	});
	onMount(() => {
		director.encolar(
			puesta({
				eventos: [...eventos],
				antes: vista,
				despues: vista,
				movimiento,
				ajusteApertura,
				sonido: ajustes.sonido,
				insignias: () => juego.motor.estuche()
			})
		);
	});
	onDestroy(() => {
		fuera = true;
		director.cerrar();
		suyo.soltar();
	});

	function seguir() {
		leida = true;
		if (espera) alAcabar();
		else director.terminar();
	}
</script>

<AlAbrirla abriendo {eventos} {espera} alSaltar={seguir} />
