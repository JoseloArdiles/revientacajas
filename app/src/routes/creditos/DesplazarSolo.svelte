<script lang="ts">
	// «Desplazar solo» (P24, plan 4.11.3): los créditos pasan como en el cine, para quien quiera verlos así. Empieza
	// apagado, se para con el mismo botón, que está siempre a la vista, y también en cuanto se toca la página: manda
	// quien lee. Con el movimiento reducido no existe.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';

	/** Píxeles por segundo: unas dos líneas, que se leen sin prisa. */
	const VELOCIDAD = 45;

	const seMueve = $derived(ajustes.resuelto?.movimiento === 'completo');
	let pasando = $state(false);
	let boton = $state<HTMLButtonElement>();

	const parar = () => (pasando = false);

	$effect(() => {
		if (!pasando || !seMueve) return;
		// La página se mueve de píxel en píxel: lo que sobra se guarda para el cuadro siguiente.
		let y = scrollY;
		let antes = performance.now();
		let cuadro = requestAnimationFrame(function pasar(ahora) {
			if (Math.abs(scrollY - y) > 2) y = scrollY;
			// Al volver de otra pestaña no se salta lo que no se ha visto.
			y += (VELOCIDAD * Math.min(ahora - antes, 100)) / 1000;
			antes = ahora;
			scrollTo({ top: y, behavior: 'instant' });
			if (y >= document.documentElement.scrollHeight - innerHeight) parar();
			else cuadro = requestAnimationFrame(pasar);
		});
		return () => cancelAnimationFrame(cuadro);
	});

	function tecla(e: KeyboardEvent) {
		if (e.target !== boton || !['Enter', ' '].includes(e.key)) parar();
	}
</script>

<svelte:window
	onwheel={parar}
	onkeydown={tecla}
	onpointerdown={(e) => {
		if (!boton?.contains(e.target as Node)) parar();
	}}
/>

{#if seMueve}
	<button bind:this={boton} class="boton boton--secundario" onclick={() => (pasando = !pasando)}>
		<Icono nombre={pasando ? 'pausa' : 'bajar'} tam={20} />{pasando ? 'Pausar' : 'Desplazar solo'}
	</button>
{/if}

<style>
	/* Por encima de lo que pasa: hay que poder pararlo en cualquier momento. */
	button {
		position: sticky;
		z-index: 5;
		top: var(--esp-3);
		justify-self: end;
	}
</style>
