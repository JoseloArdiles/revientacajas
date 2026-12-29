<script lang="ts">
	// La silueta y el pañuelo. Cada silueta se ve ya con el pañuelo elegido.
	import type { Perfil } from '#lib/nucleo/motor.ts';
	import { PANUELOS, SILUETAS } from './perfil.ts';
	import Silueta from './Silueta.svelte';

	let { perfil = $bindable(), alCambiar }: { perfil: Perfil; alCambiar?: () => void } = $props();

	const id = $props.id();
	const panuelos = Object.entries(PANUELOS) as [Perfil['panuelo'], [string, string]][];
</script>

<fieldset>
	<legend>Tu silueta</legend>
	<div class="en-fila">
		{#each SILUETAS as silueta (silueta)}
			<label class="silueta">
				<input
					type="radio"
					name="{id}-silueta"
					value={silueta}
					bind:group={perfil.silueta}
					onchange={() => alCambiar?.()}
				/>
				<Silueta {silueta} panuelo={perfil.panuelo} />
				{silueta.toUpperCase()}
			</label>
		{/each}
	</div>
</fieldset>
<fieldset>
	<legend>Tu pañuelo</legend>
	<div class="en-fila">
		{#each panuelos as [valor, [nombre, color]] (valor)}
			<label class="opcion">
				<input
					type="radio"
					name="{id}-panuelo"
					value={valor}
					bind:group={perfil.panuelo}
					onchange={() => alCambiar?.()}
				/>
				<span class="color" style:background={color} aria-hidden="true"></span>{nombre}
			</label>
		{/each}
	</div>
</fieldset>

<style>
	fieldset {
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}
	legend {
		margin: 0 0 var(--esp-2);
		padding: 0;
		font-family: var(--fuente-titulos);
		font-size: 1.1875rem;
		font-weight: 600;
		line-height: 1.3;
	}
	.en-fila {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--esp-5);
	}
	.silueta {
		position: relative;
		display: grid;
		justify-items: center;
		width: 5.5rem;
		padding: var(--esp-2);
		border-radius: var(--radio-ficha);
		cursor: pointer;
	}
	.silueta input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}
	.silueta > :global(svg) {
		color: var(--texto-tenue);
	}
	.silueta:has(input:checked) {
		border: var(--borde-elegido, 0);
		background: var(--esmalte-alto);
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	.silueta:has(input:checked) > :global(svg) {
		color: var(--texto);
	}
	.silueta:has(input:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: var(--foco-separacion);
	}
	.opcion {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		min-height: var(--zona-pulsable);
	}
	.opcion input {
		flex: none;
		width: 1.25rem;
		height: 1.25rem;
		accent-color: var(--laton);
	}
	.color {
		width: 1.25rem;
		height: 1.25rem;
		border-radius: 50%;
		box-shadow: inset 0 0 0 1px var(--borde);
	}
</style>
