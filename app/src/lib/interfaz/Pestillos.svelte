<script lang="ts">
	// La tira de los 15 pestillos de la cámara del Banco Central: cuánto falta para el golpe del siglo. El
	// retirado se ve abierto y con luz; el echado, macizo: no depende solo del color.
	import type { VistaPartida } from '#lib/nucleo/motor.ts';
	import { pestillosRetirados } from '#lib/textos.ts';

	/** Sin partida, todos echados. */
	let { vista }: { vista?: VistaPartida } = $props();

	const pestillos = $derived(
		Array.from(
			{ length: 15 },
			(_, i) => vista?.paradas.find((p) => p.parada === i + 1)?.pestillo ?? 'echado'
		)
	);
	const retirados = $derived(pestillos.filter((p) => ['retirado', 'dorado'].includes(p)).length);
</script>

<div class="pestillos">
	<div class="tira" aria-hidden="true">
		{#each pestillos as pestillo, i (i)}<span class={pestillo}></span>{/each}
	</div>
	<p>{pestillosRetirados(retirados)}. Los retiran las paradas de la 1 a la 15 al terminarlas.</p>
</div>

<style>
	.tira {
		display: flex;
		gap: 5px;
		max-width: 26rem;
		padding: var(--esp-2);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
	}
	span {
		flex: 1;
		height: 1.75rem;
		border-radius: 3px;
		background: var(--hierro);
		box-shadow: inset 0 0 0 1px var(--borde);
	}
	.retirado,
	.dorado {
		background: linear-gradient(180deg, var(--luz-sodio) 55%, var(--hierro) 55%);
	}
	.dorado {
		box-shadow: inset 0 0 0 2px var(--pan-de-oro);
	}
	p {
		margin: var(--esp-2) 0 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
