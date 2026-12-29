<script lang="ts">
	// Los 15 pestillos de la cámara del Banco Central (CMP-04): cuánto falta para el golpe del siglo. Con sitio,
	// cada uno lleva grabado el concepto de su parada; en estrecho, solo el número. El dibujo es de adorno: lo que
	// dice está escrito debajo.
	import Pestillo, { GRABADOS, type EstadoDelPestillo } from '#lib/caja/Pestillo.svelte';
	import type { VistaPartida } from '#lib/nucleo/motor.ts';
	import { cuantos, pestillosRetirados } from '#lib/textos.ts';

	/** Sin partida, todos echados. */
	let { vista }: { vista?: VistaPartida } = $props();

	const pestillos = $derived(
		GRABADOS.map((grabado, i) => {
			const parada = vista?.paradas.find((p) => p.parada === i + 1);
			const pestillo = parada?.pestillo;
			const estado: EstadoDelPestillo = !pestillo || pestillo === 'ninguno' ? 'echado' : pestillo;
			return { grabado, estado, abierta: parada?.estado === 'abierta' };
		})
	);
	/** La parada por la que se va, la misma que señala el plano: la primera abierta que aún tiene el pestillo echado. */
	const enCurso = $derived(pestillos.findIndex((p) => p.abierta && p.estado === 'echado'));
	const retirados = $derived(pestillos.filter((p) => p.estado !== 'echado').length);
	const dorados = $derived(pestillos.filter((p) => p.estado === 'dorado').length);
</script>

<div class="pestillos">
	{#snippet tira(conGrabado: boolean)}
		<ol class={conGrabado ? 'ancha' : 'estrecha'} role="presentation" aria-hidden="true">
			{#each pestillos as { grabado, estado }, i (i)}
				<li class:aqui={i === enCurso}>
					<Pestillo {estado} grabado={conGrabado ? grabado : undefined} enCurso={i === enCurso} />
					{i + 1}
				</li>
			{/each}
		</ol>
	{/snippet}
	{@render tira(true)}
	{@render tira(false)}
	<p>
		{pestillosRetirados(retirados)}{#if dorados > 0}, {cuantos(dorados, 'dorado', 'dorados')}{/if}. Los retiran
		las paradas de la 1 a la 15 al terminarlas.
	</p>
</div>

<style>
	.pestillos {
		container-type: inline-size;
	}
	ol {
		display: grid;
		grid-template-columns: repeat(15, minmax(0, 1fr));
		margin: 0;
		padding: var(--esp-2);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		list-style: none;
	}
	.estrecha {
		gap: 3px;
		max-width: 32rem;
	}
	.ancha {
		display: none;
		gap: 5px;
		--alto-pestillo: 8.5rem;
	}
	/* Desde aquí cada pestillo mide unos 36 px, y el concepto cabe de pie. */
	@container (min-width: 38rem) {
		.ancha {
			display: grid;
		}
		.estrecha {
			display: none;
		}
	}
	li {
		max-width: none;
		color: var(--texto-tenue);
		font-size: 0.8125rem;
		font-variant-numeric: tabular-nums;
		line-height: 1.5;
		text-align: center;
	}
	.aqui {
		color: var(--texto);
		font-weight: 700;
	}
	p {
		margin: var(--esp-2) 0 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
