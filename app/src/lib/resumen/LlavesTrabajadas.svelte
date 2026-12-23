<script lang="ts">
	// Las llaves que se han trabajado en una caja o en una ronda, y cómo han quedado (P14 y 4.8.3).
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { CambioDeUnaLlave } from '#lib/nucleo/motor.ts';
	import { cuandoVuelve } from '#lib/ronda/rondas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';

	let { llaves: cambios, titulo = 'Llaves que has trabajado' }: { llaves: CambioDeUnaLlave[]; titulo?: string } =
		$props();

	const hoy = $derived(juego.vista?.hoy.dia ?? 0);
	const llaves = $derived(
		cambios.map((ll) => ({
			...ll,
			nombre: juego.indice?.conceptos.find((c) => c.id === ll.concepto)?.nombre ?? ll.concepto,
			antesEra: textos.comoEstaLaLlave(ll.antes, ll.dientes_antes),
			ahoraEs: textos.comoEstaLaLlave(ll.ahora, ll.dientes),
			vuelve:
				ll.proximo_repaso <= hoy
					? 'Hoy mismo la puedes repasar.'
					: `Vuelve ${cuandoVuelve(ll.proximo_repaso, hoy)}, con otro código.`
		}))
	);
</script>

{#if llaves.length > 0}
	<section aria-labelledby="titulo-llaves">
		<h2 id="titulo-llaves">{titulo}</h2>
		<ul>
			{#each llaves as llave (llave.concepto)}
				<li>
					<Icono nombre="llave" />
					<span>
						<strong><Texto texto={llave.nombre} /></strong>
						<span class="estado">
							{textos.frases(
								llave.ahoraEs === llave.antesEra
									? `Sigue ${llave.ahoraEs}`
									: `Ahora ${llave.ahoraEs}. Antes, ${llave.antesEra}`,
								llave.vuelve
							)}
						</span>
					</span>
				</li>
			{/each}
		</ul>
	</section>
{/if}

<style>
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	ul {
		display: grid;
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		gap: var(--esp-3);
	}
	li :global(svg) {
		flex: none;
		color: var(--laton);
	}
	.estado {
		display: block;
		color: var(--texto-tenue);
	}
</style>
