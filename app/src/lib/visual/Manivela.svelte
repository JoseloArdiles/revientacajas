<script lang="ts">
	// La manivela: los controles de la lámina (canon b.9 y K55; CMP-18).
	//
	// Es un grupo con nombre, no una barra de herramientas ARIA, para que `←` y `→` sigan
	// cambiando de paso (el teclado lo atiende `Lamina`). En el primer paso, «Al principio» y «Paso
	// atrás» no se desactivan del todo (`aria-disabled`): siguen recibiendo el foco y, al pulsarlos,
	// explican «Ya estás en el primer paso». Los botones no se animan.
	let {
		paso,
		total,
		ir,
		avisar
	}: {
		/** El paso actual, desde 1. */
		paso: number;
		total: number;
		/** Ir al paso `n` (desde 1). */
		ir: (n: number) => void;
		/** Decir algo en la región de anuncios. */
		avisar: (texto: string) => void;
	} = $props();

	const primero = $derived(paso <= 1);
	const ultimo = $derived(paso >= total);

	function pulsar(destino: number, bloqueado: boolean, aviso: string) {
		if (bloqueado) avisar(aviso);
		else ir(destino);
	}
</script>

<div class="manivela" role="group" aria-label="Manivela: controles de la lámina">
	<button
		type="button"
		class="boton"
		aria-disabled={primero}
		onclick={() => pulsar(1, primero, 'Ya estás en el primer paso.')}>Al principio</button
	>
	<button
		type="button"
		class="boton"
		aria-disabled={primero}
		onclick={() => pulsar(paso - 1, primero, 'Ya estás en el primer paso.')}>Paso atrás</button
	>
	<button
		type="button"
		class="boton principal"
		aria-disabled={ultimo}
		onclick={() => pulsar(paso + 1, ultimo, 'Ya estás en el último paso.')}
	>
		<!-- La manivela da un cuarto de vuelta en cada paso (plan 5.8.4). -->
		<svg class="icono" viewBox="0 0 24 24" aria-hidden="true" style:--vueltas={paso - 1}>
			<circle cx="12" cy="12" r="3.5" />
			<path d="M12 8.5V3M12 3h6M15.5 12H21M12 15.5V21M8.5 12H3" />
		</svg>
		Paso adelante
	</button>
	<button
		type="button"
		class="boton"
		aria-disabled={ultimo}
		onclick={() => pulsar(total, ultimo, 'Ya estás en el último paso.')}>Hasta el final</button
	>
	<span class="contador">Paso {paso} de {total}</span>
</div>

<style>
	.manivela {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px;
	}
	.boton {
		min-height: 44px;
		padding: 0 14px;
		border-radius: 8px;
		border: 2px solid var(--borde);
		background: var(--esmalte-alto);
		color: var(--texto);
		font: inherit;
		font-weight: 600;
		cursor: pointer;
		display: inline-flex;
		align-items: center;
		gap: 8px;
	}
	.boton.principal {
		background: var(--laton);
		border-color: var(--laton);
		color: var(--sobre-laton, var(--pizarra));
	}
	.boton[aria-disabled='true'] {
		opacity: 0.55;
		cursor: default;
	}
	.boton:focus-visible {
		outline: 3px solid var(--laton);
		outline-offset: 3px;
	}
	.boton:active:not([aria-disabled='true']) {
		transform: translateY(1px);
	}
	.icono {
		width: 22px;
		height: 22px;
		fill: none;
		stroke: currentColor;
		stroke-width: 2;
		stroke-linecap: round;
		transform: rotate(calc(var(--vueltas, 0) * 90deg));
	}
	.contador {
		font-weight: 700;
		margin-left: 8px;
		font-variant-numeric: tabular-nums;
	}
</style>
