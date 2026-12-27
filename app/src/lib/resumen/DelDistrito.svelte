<script lang="ts">
	// El resumen del distrito (P15, plan 4.8.2), al abrir su última caja. Lo primero es el pestillo que se retira y lo que
	// se abre; después, el resumen de esa caja, y al final, con qué seguir practicando fuera.
	import type { Snippet } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Insignia from '#lib/expediente/Insignia.svelte';
	import Pestillos from '#lib/interfaz/Pestillos.svelte';
	import type { VistaCaja, VistaParada } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import { cuantasDeCada, paraDorarlo } from './frases.ts';
	import { fueraDelJuego } from './fuera.ts';
	import { insigniaDe, libroDe, llavesDe } from './distrito.ts';
	import ParaPracticar from './ParaPracticar.svelte';

	interface Props {
		parada: VistaParada;
		/** Las que se han abierto al terminar esta. */
		seAbren: VistaParada[];
		/** Las cajas obligatorias que se han dejado para después, al convalidar la parada o con el examen de acceso. */
		pendientes: VistaCaja[];
		/** La insignia no sale ya arriba, como nueva. */
		conInsignia: boolean;
		/** El resumen de la caja. */
		children: Snippet;
	}
	let { parada, seAbren, pendientes, conInsignia, children }: Props = $props();

	const llaves = $derived(juego.vista ? llavesDe(parada.parada) : []);
	const pulidas = $derived(llaves.filter((ll) => ll.pulida_el !== null).length);
	const insignia = $derived(conInsignia ? insigniaDe(parada.parada) : undefined);
	const libro = $derived(libroDe(parada.parada));
	const deLaLinea = $derived(parada.parada !== 0);
</script>

<section class="distrito" aria-labelledby="titulo-distrito">
	<h2 id="titulo-distrito">
		{deLaLinea ? textos.pestilloRetirado(parada.parada) : 'Prólogo terminado'}
	</h2>
	<p class="terminada">
		<strong>{parada.nombre}: parada terminada.</strong>
		{#if seAbren.length > 0}
			{seAbren.length === 1 ? 'Se abre' : 'Se abren'}
			{textos.lista(seAbren.map((p) => p.nombre))}.
		{/if}
	</p>
	{#each seAbren as otra (otra.parada)}
		{@const fuera = fueraDelJuego(otra.parada)}
		{#if fuera && otra.parada !== 'banco'}
			<p><strong>{textos.detalleDeParada(otra.parada)}, {otra.nombre}:</strong> <Texto texto={fuera.tema} />.</p>
		{/if}
	{/each}
	{#if deLaLinea}
		<div class="puerta"><Pestillos vista={juego.vista} /></div>
		<p>{paraDorarlo(parada.pestillo, pulidas, llaves.length)}</p>
	{/if}
	{#if llaves.length > 0}
		<p>Llaves del distrito: {cuantasDeCada(llaves)}. <a href="/llavero">Ver el llavero</a></p>
	{/if}
	{#if insignia?.conseguida}
		<p class="insignia">
			<Insignia {insignia} tam={48} />
			<span>
				Insignia del distrito: <strong>{insignia.texto?.nombre}</strong>.
				<a href="/insignias?ver={insignia.id}">Ver su insignia</a>
			</span>
		</p>
	{/if}
	{#if pendientes.length > 0}
		<p>
			{pendientes.length === 1 ? 'Te queda' : 'Te quedan'}
			{textos.cuantasCajas(parada.parada, pendientes.length)} de esta parada, para cuando quieras.
		</p>
	{/if}
</section>

{@render children()}

<section class="fuera" aria-labelledby="titulo-fuera">
	<h2 id="titulo-fuera">Para practicar fuera del juego</h2>
	<ParaPracticar parada={parada.parada} {libro} />
</section>

<style>
	.distrito {
		margin-bottom: var(--esp-6);
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
		border-top: 4px solid var(--laton);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	.distrito h2 {
		margin: 0 0 var(--esp-1);
		color: var(--laton);
		font-size: 1.75rem;
	}
	p {
		margin: 0 0 var(--esp-2);
	}
	.terminada {
		font-size: 1.25rem;
	}
	.puerta {
		margin-block: var(--esp-4);
	}
	.insignia {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
	}
	.insignia > :global(svg) {
		flex: none;
	}
	.fuera {
		margin-top: var(--esp-6);
	}
	@media (max-width: 599px) {
		.distrito {
			padding: var(--esp-3) var(--esp-4) var(--esp-4);
		}
	}
</style>
