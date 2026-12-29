<script lang="ts">
	// M3, las puertas del `match`: cada una en su puesto, de arriba abajo, que es el orden en que las prueban las fichas.
	import type { TableroMinijuego } from '#lib/nucleo/laminas.ts';
	import type { Mesa } from './mesa.svelte.ts';
	import PiezaSuelta from './PiezaSuelta.svelte';

	interface Props {
		mesa: Mesa;
		tablero: Extract<TableroMinijuego, { tipo: 'puertas' }>;
	}
	let { mesa, tablero }: Props = $props();

	const puestos = $derived(mesa.vista.piezas.map((_, i) => i + 1));
	const enElPuesto = (puesto: number) => mesa.vista.piezas.findIndex((p) => p.puesta === puesto);
	const sueltas = $derived(mesa.vista.piezas.flatMap((p, cual) => (p.puesta === null ? [cual] : [])));
</script>

<div class="casino">
	<section aria-label="Las fichas">
		<h4>Lo que tiene que dar cada ficha</h4>
		<ul class="fichas" translate="no">
			{#each tablero.fichas as { valor, da } (valor)}
				<li><code>{valor}</code><span>da <strong>{da}</strong></span></li>
			{/each}
		</ul>
	</section>

	<section aria-label="El match">
		<h4>Las puertas, de arriba abajo</h4>
		<ol>
			{#each puestos as puesto (puesto)}
				{@const cual = enElPuesto(puesto)}
				{@const vale = mesa.sitios.includes(puesto)}
				<li class={{ vale }} data-sitio={puesto}>
					<span class="puesto" aria-hidden="true">{puesto}</span>
					<div class="puerta">
						{#if cual >= 0}<PiezaSuelta {mesa} {cual} />{:else}<span class="vacio">Sin puerta</span>{/if}
					</div>
					<div class="hueco">
						{#if vale && cual !== mesa.cogida}
							<button class="aqui" aria-label="Aquí, en el puesto {puesto}" onclick={() => mesa.poner(puesto)}>
								Aquí
							</button>
						{/if}
					</div>
				</li>
			{/each}
		</ol>
	</section>

	<section class="almacen" data-sitio="mano" aria-label="Puertas sin poner">
		<h4>Sin poner</h4>
		<ul>
			{#each sueltas as cual (cual)}
				<li><PiezaSuelta {mesa} {cual} /></li>
			{:else}
				<li class="vacio">No queda ninguna.</li>
			{/each}
		</ul>
	</section>
</div>

<style>
	.casino {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
		gap: var(--esp-5);
		align-items: start;
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	h4 {
		margin: 0 0 var(--esp-2);
		font-size: 1.0625rem;
	}
	ol,
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	.fichas li {
		display: flex;
		justify-content: space-between;
		gap: var(--esp-3);
		padding: var(--esp-2) var(--esp-3);
		border-radius: 999px;
		background: var(--pizarra);
	}
	ol li {
		display: grid;
		grid-template-columns: 2ch minmax(0, 1fr) 4.5rem;
		gap: var(--esp-2);
		align-items: center;
		min-height: 3.25rem;
		padding: var(--esp-1) var(--esp-2);
		border-radius: var(--radio-boton);
		background: var(--pizarra);
		box-shadow: var(--grabado);
	}
	.vale {
		outline: 2px dashed var(--laton);
		outline-offset: -2px;
	}
	.puesto {
		color: var(--texto-tenue);
		font-family: var(--fuente-codigo);
		text-align: right;
	}
	.vacio {
		color: var(--texto-tenue);
	}
	.aqui {
		width: 100%;
		min-height: var(--zona-pulsable);
		border: 2px dashed var(--laton);
		border-radius: var(--radio-boton);
		background: var(--esmalte);
		color: var(--laton);
		font-weight: 600;
		cursor: pointer;
	}
</style>
