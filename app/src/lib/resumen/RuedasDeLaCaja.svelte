<script lang="ts">
	// «Repasar las ruedas de esta caja» (plan 4.8.1): qué pasó en cada una, y su explicación para releerla con calma.
	import { tick } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import { comoFue, type RuedaHecha } from './frases.ts';

	interface Props {
		ruedas: RuedaHecha[];
		/** El concepto de cada una, en el mismo orden. */
		llaves: string[];
		/** «caja» o, en el Banco Central, «fase». */
		que: string;
	}
	let { ruedas, llaves, que }: Props = $props();

	let abierta = $state<number>();
	let lista = $state<HTMLElement>();

	const nombre = (i: number) => juego.indice?.conceptos.find((c) => c.id === llaves[i])?.nombre ?? '';

	async function cerrar() {
		const cual = abierta ?? 0;
		abierta = undefined;
		await tick();
		lista?.querySelectorAll('button')[cual]?.focus();
	}
</script>

<details>
	<summary>Repasar las ruedas de esta {que}</summary>
	<ol bind:this={lista}>
		{#each ruedas as rueda, i (i)}
			<li>
				<Icono nombre={rueda.intentos > 1 ? 'reiniciar' : 'exito'} />
				<span class="que">
					<strong><span class="solo-lector">Rueda </span>{i + 1}. <Texto texto={nombre(i)} /></strong>
					<span class="como">
						{textos.frases(`${comoFue(rueda)}, ${textos.monedas(rueda.botin)}`.replace(/^./, (l) => l.toUpperCase()))}
					</span>
				</span>
				<button
					class="boton boton--texto"
					aria-expanded={abierta === i}
					onclick={() => (abierta === i ? void cerrar() : (abierta = i))}
				>
					{abierta === i ? 'Cerrar' : 'Releer'}<span class="solo-lector">{' '}la explicación de la rueda {i + 1}</span>
				</button>
			</li>
		{/each}
	</ol>
	{#if abierta !== undefined && ruedas[abierta]}
		{@const cual = abierta}
		{#await import('./ExplicacionDeRueda.svelte')}
			<p role="status">Cargando la rueda…</p>
		{:then { default: ExplicacionDeRueda }}
			{#key cual}
				<ExplicacionDeRueda
					reto={ruedas[cual]!.reto}
					concepto={llaves[cual]}
					numero={cual + 1}
					alCerrar={() => void cerrar()}
				/>
			{/key}
		{:catch}
			<p role="alert">No se ha podido cargar. Comprueba la conexión y vuelve a pulsar «Releer».</p>
		{/await}
	{/if}
</details>

<style>
	details {
		margin-top: var(--esp-5);
		padding: 0 var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
	}
	details[open] {
		padding-bottom: var(--esp-4);
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		font-weight: 600;
		cursor: pointer;
	}
	ol {
		display: grid;
		gap: var(--esp-1);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		max-width: none;
		padding-block: var(--esp-1);
	}
	li + li {
		border-top: 1px solid var(--borde);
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
	.como {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.boton {
		flex: none;
	}
	p {
		margin: var(--esp-3) 0 0;
	}
</style>
