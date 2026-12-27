<script lang="ts">
	// La barra del botín (CMP-05, plan 4.8.1): de lo que se podía ganar, lo que se ha ganado y por dónde se ha ido lo
	// demás. Cada trozo tiene su trama además de su color, y lo que dice está escrito debajo: el dibujo es de adorno.
	import type { VistaResumen } from '#lib/nucleo/motor.ts';
	import { botinPosible, trozosDelBotin, type Composicion } from './frases.ts';

	interface Props {
		composicion: Composicion;
		cobro: VistaResumen['cobro'];
		/** Las alarmas encendidas: de ellas sale la prima. */
		alarmas: number;
	}
	let { composicion, cobro, alarmas }: Props = $props();

	const trozos = $derived(trozosDelBotin(composicion, cobro, alarmas));
	const posible = $derived(botinPosible(composicion));
</script>

<div class="rail" aria-hidden="true">
	{#each trozos as { clase, monedas } (clase)}
		{#if monedas > 0}<span class={clase} style:width="{(100 * monedas) / posible}%"></span>{/if}
	{/each}
</div>
<ul>
	{#each trozos as { clase, texto } (clase)}
		<li><span class={['muestra', clase]} aria-hidden="true"></span>{texto}</li>
	{/each}
</ul>

<style>
	.rail {
		display: flex;
		gap: 2px;
		overflow: hidden;
		height: 18px;
		margin-bottom: var(--esp-2);
		padding: 2px;
		border-radius: 9px;
		background: var(--pizarra);
		box-shadow:
			var(--grabado),
			inset 0 0 0 1px var(--borde);
	}
	.rail span {
		flex: 0 1 auto;
		min-width: 4px;
		border-radius: 3px;
	}
	.rail span:first-child {
		border-radius: 7px 3px 3px 7px;
	}
	.ruedas {
		background: var(--laton);
	}
	.prima {
		background: repeating-linear-gradient(90deg, var(--laton) 0 3px, transparent 3px 5px);
	}
	.tropiezos {
		background: repeating-linear-gradient(-45deg, var(--borde) 0 3px, transparent 3px 7px);
	}
	.pistas {
		background: radial-gradient(circle, var(--borde) 1.3px, transparent 1.6px) 0 0 / 5px 5px;
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-1) var(--esp-4);
		margin: 0 0 var(--esp-3);
		padding: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
		list-style: none;
	}
	li {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		max-width: none;
	}
	.muestra {
		flex: none;
		width: 14px;
		height: 14px;
		border-radius: 3px;
		box-shadow: inset 0 0 0 1px var(--borde);
	}
</style>
