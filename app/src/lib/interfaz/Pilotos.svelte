<script lang="ts">
	// Los pilotos de la caja (CMP-08): una alarma encendida es un octógono con ✕ y una apagada, un círculo
	// vacío. La forma ya lo dice, y al lado va escrito: «Alarmas: 1 de 3».
	import * as textos from '#lib/textos.ts';
	import Piloto from './Piloto.svelte';

	/** `de`: cuántos hay; en la máquina del Tuerto, dos. `late`: acaba de saltar la alarma. Dos latidos, o tres si es la general (canon K58). */
	let { encendidos, de = textos.PILOTOS, late = 0 }: { encendidos: number; de?: number; late?: number } = $props();
</script>

<span class="alarmas" data-testid="alarmas">
	<span class="pilotos" aria-hidden="true">
		{#each { length: de }, i (i)}
			<Piloto
				estado={i < encendidos ? 'rojo' : 'apagado'}
				late={i === encendidos - 1 ? late : 0}
			/>
		{/each}
	</span>
	{textos.alarmas(encendidos, de)}
</span>

<style>
	.alarmas,
	.pilotos {
		display: inline-flex;
		align-items: center;
		gap: 5px;
	}
	.alarmas {
		gap: var(--esp-2);
		font-size: 1rem;
	}
</style>
