<script lang="ts">
	// La barra de arriba (CMP-23): dónde se está y lo que se lleva. Siempre en el mismo orden: placa, bolsa,
	// monedas, alarmas, el altavoz y lo que añada cada pantalla.
	import type { Snippet } from 'svelte';
	import { numero } from '#lib/textos.ts';
	import BotonDeSonido from './BotonDeSonido.svelte';
	import Icono from './Icono.svelte';
	import Pilotos from './Pilotos.svelte';
	import Placa from './Placa.svelte';

	interface Props {
		titulo: string;
		detalle?: string;
		/** El botín de la caja que hay a medias. Aún no es del jugador: se cobra al abrirla. */
		bolsa?: number;
		monedas?: number;
		/** Las alarmas de la caja. En la que no tiene, `null`. */
		pilotos?: number | null;
		late?: number;
		/** Sus botones y enlaces. */
		children?: Snippet;
	}

	let { titulo, detalle, bolsa, monedas, pilotos, late, children }: Props = $props();
</script>

<header>
	<div class="fila">
		<Placa {titulo} {detalle} />
		<div class="lado">
			{#if bolsa !== undefined}
				<span class="cifra" data-testid="bolsa"><Icono nombre="bolsa" tam={20} />Bolsa {numero(bolsa)}</span>
			{/if}
			{#if monedas !== undefined}
				<span class="cifra" data-testid="monedas"><Icono nombre="moneda" tam={20} />Monedas {numero(monedas)}</span>
			{/if}
			{#if typeof pilotos === 'number'}
				<span class="cifra"><Pilotos encendidos={pilotos} {late} /></span>
			{/if}
			<BotonDeSonido />
			{@render children?.()}
		</div>
	</div>
</header>

<style>
	header {
		container-type: inline-size;
		padding: var(--esp-4) var(--esp-5) 0;
	}
	.fila {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-5);
	}
	/* Donde cabe, una sola fila: antes de saltar a otra, la placa parte su texto en dos líneas. */
	@container (min-width: 64rem) {
		.fila {
			display: grid;
			grid-template-columns: minmax(20rem, 1fr) auto;
		}
		.fila > :global(.placa) {
			justify-self: start;
		}
	}
	.lado {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
	}
	/* Cada cuenta, en su ventanilla grabada en la chapa. */
	.cifra {
		display: inline-flex;
		align-items: center;
		gap: 6px;
		min-height: 2.25rem;
		padding: 2px 12px 2px 10px;
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		color: var(--laton);
		font-size: 1rem;
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}
	.cifra > :global(.alarmas) {
		color: var(--texto);
	}
	@media (max-width: 599px) {
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
	}
</style>
