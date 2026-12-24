<script lang="ts">
	// La manivela: los controles de la lámina (canon b.9 y K55; CMP-18).
	//
	// Es un grupo con nombre, no una barra de herramientas ARIA, para que `←` y `→` sigan
	// cambiando de paso (el teclado lo atiende `Lamina`). En el primer paso, «Al principio» y «Paso
	// atrás» no se desactivan del todo (`aria-disabled`): siguen recibiendo el foco y, al pulsarlos,
	// explican «Ya estás en el primer paso». Los botones no se animan.
	//
	// «Reproducir» la gira sola, a la velocidad de los ajustes, y mientras tanto dice «Pausar».
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { VELOCIDADES } from '#lib/estado/catalogo.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Regulador from '#lib/interfaz/Regulador.svelte';

	let {
		paso,
		total,
		reproduciendo,
		compacta = false,
		ir,
		alternar,
		avisar
	}: {
		/** El paso actual, desde 1. */
		paso: number;
		total: number;
		/** Está girando sola. */
		reproduciendo: boolean;
		/** En la barra de abajo de una pantalla estrecha: los dos pasos y, lo demás, en iconos. Sin velocidad. */
		compacta?: boolean;
		/** Ir al paso `n` (desde 1). */
		ir: (n: number) => void;
		/** Reproducir o pausar. */
		alternar: () => void;
		/** Decir algo en la región de anuncios. */
		avisar: (texto: string) => void;
	} = $props();

	const id = $props.id();
	const primero = $derived(paso <= 1);
	const ultimo = $derived(paso >= total);

	const velocidad = (veces: number) => `${veces.toLocaleString('es-ES')}×`;

	function pulsar(destino: number, bloqueado: boolean, aviso: string) {
		if (bloqueado) avisar(aviso);
		else ir(destino);
	}
</script>

{#snippet alPrincipio()}
	<button
		type="button"
		class="boton"
		aria-label={compacta ? 'Al principio' : undefined}
		aria-disabled={primero}
		onclick={() => pulsar(1, primero, 'Ya estás en el primer paso.')}
	>
		{#if compacta}<Icono nombre="principio" tam={22} />{:else}Al principio{/if}
	</button>
{/snippet}
{#snippet alFinal()}
	<button
		type="button"
		class="boton"
		aria-label={compacta ? 'Hasta el final' : undefined}
		aria-disabled={ultimo}
		onclick={() => pulsar(total, ultimo, 'Ya estás en el último paso.')}
	>
		{#if compacta}<Icono nombre="final" tam={22} />{:else}Hasta el final{/if}
	</button>
{/snippet}
{#snippet sola()}
	{@const que = reproduciendo ? 'Pausar' : 'Reproducir'}
	<button type="button" class="boton" aria-label={compacta ? que : undefined} onclick={alternar}>
		<Icono nombre={reproduciendo ? 'pausa' : 'reproducir'} tam={22} />{#if !compacta}{que}{/if}
	</button>
{/snippet}

<div class={['manivela', { compacta }]} role="group" aria-label="Manivela: controles de la lámina">
	{#if !compacta}{@render alPrincipio()}{/if}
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
	{#if compacta}
		<div class="iconos">
			{@render alPrincipio()}
			{@render sola()}
			{@render alFinal()}
			<span class="contador">Paso {paso} de {total}</span>
		</div>
	{:else}
		{@render alFinal()}
		<span class="contador">Paso {paso} de {total}</span>
		<div class="sola">
			{@render sola()}
			<label for="{id}-velocidad">Velocidad</label>
			<Regulador
				id="{id}-velocidad"
				max={VELOCIDADES.length - 1}
				valor={Math.max(0, VELOCIDADES.findIndex((v) => v === ajustes.valores.velocidadLaminas))}
				texto={(n) => velocidad(VELOCIDADES[n] ?? 1)}
				alCambiar={(n) => ajustes.cambiar({ velocidadLaminas: VELOCIDADES[n] ?? 1 })}
			/>
		</div>
	{/if}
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
	/* El sitio de la palabra más larga: al cambiar de «Reproducir» a «Pausar», lo de al lado no se mueve. */
	.sola .boton {
		min-width: 9.5rem;
	}
	.sola {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 8px 12px;
		flex-basis: 100%;
	}
	.compacta {
		display: grid;
		grid-template-columns: 1fr 1fr;
	}
	.compacta > .boton {
		justify-content: center;
	}
	.iconos {
		display: flex;
		align-items: center;
		gap: 8px;
		grid-column: 1 / -1;
	}
	.iconos .contador {
		margin-left: auto;
	}
	@media (max-width: 480px) {
		.manivela {
			display: grid;
			grid-template-columns: 1fr 1fr;
		}
		.manivela > .boton {
			justify-content: center;
			gap: 4px;
			padding: 0 6px;
			font-size: 1rem;
		}
		.contador,
		.sola {
			grid-column: 1 / -1;
		}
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
