<script lang="ts">
	// Las llaves de una parada en su ficha (plan 4.5.2): cuánto se domina cada una, si pide repaso y por dónde se
	// practica sin alarma. En una parada sin empezar es, sin más, lo que se aprende en ella.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { brilla, enPocasPalabras } from '#lib/expediente/llaves.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Llave from '#lib/interfaz/Llave.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { rutaDeRonda } from '#lib/ronda/rondas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import { llavesDe } from './distrito.ts';
	import { cuantasDeCada } from './frases.ts';

	let { parada }: { parada: Parada } = $props();

	const llaves = $derived(juego.vista ? llavesDe(parada) : []);
	/** Del índice: están también las de las paradas que aún no se han abierto. */
	const conceptos = $derived(juego.indice?.conceptos.filter((c) => c.parada === parada) ?? []);
	const hoy = $derived(juego.vista?.hoy.dia ?? 0);
	const trabajadas = $derived(llaves.filter((ll) => ll.talla !== 'en_bruto').length);
	/** Con sitio se ven todas. En el móvil taparían lo demás: primero, el resumen. */
	let abiertas = $state(globalThis.matchMedia?.('(min-width: 48rem)').matches ?? true);
</script>

{#if conceptos.length > 0}
	<section aria-labelledby="titulo-llaves">
		{#if trabajadas === 0}
			<h2 id="titulo-llaves">Qué se aprende</h2>
			<ul>
				{#each conceptos as concepto (concepto.id)}
					<li><Icono nombre="llave" /><span class="que"><Texto texto={concepto.nombre} /></span></li>
				{/each}
			</ul>
		{:else}
			<h2 id="titulo-llaves">Llaves del distrito</h2>
			<p class="nota">{cuantasDeCada(llaves)}.</p>
			<details bind:open={abiertas}>
				<summary>{abiertas ? 'Plegar' : 'Ver'} {llaves.length === 1 ? 'la llave' : `las ${textos.llaves(llaves.length)}`}</summary>
				<ul>
					{#each llaves as llave (llave.concepto)}
						<li>
							<Llave
								talla={llave.talla}
								dientes={llave.dientes}
								oxido={llave.oxido}
								estuvoPulida={llave.pulida_el !== null && !brilla(llave)}
								tam={24}
								muda
							/>
							<span class="que">
								<Texto texto={llave.nombre} />
								<span class="estado">{enPocasPalabras(llave, hoy)}</span>
							</span>
							{#if llave.se_practica}
								<a class="boton boton--texto" href="/practica/{llave.concepto}"
									>Practicar<span class="solo-lector">{' '}sin alarma: <Texto texto={llave.nombre} /></span></a
								>
							{/if}
						</li>
					{/each}
				</ul>
			</details>
			{#if llaves.some((ll) => ll.se_practica)}
				<p class="todas">
					<a class="boton boton--secundario" href={rutaDeRonda({ tipo: 'PracticaDeParada', parada })}>
						<Icono nombre="llave" />Practicar sin alarma
					</a>
					<span class="nota">Sin alarmas ni botín. Cuenta para tus llaves solo si toca repasarlas.</span>
				</p>
			{/if}
		{/if}
	</section>
{/if}

<style>
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.375rem;
	}
	ul {
		display: grid;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		max-width: none;
		padding-block: var(--esp-2);
	}
	li + li {
		border-top: 1px solid color-mix(in srgb, var(--borde) 45%, transparent);
	}
	li > :global(svg) {
		flex: none;
		color: var(--laton);
	}
	.que {
		flex: 1;
		min-width: 0;
		line-height: 1.35;
		overflow-wrap: anywhere;
	}
	.estado {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.boton {
		flex: none;
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		font-weight: 600;
		cursor: pointer;
	}
	.nota {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.todas {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
		margin: var(--esp-3) 0 0;
	}
	.todas .nota {
		flex: 1 1 14rem;
	}
</style>
