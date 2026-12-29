<script lang="ts">
	// El taller en la barra de arriba (plan 4.10.5): si está listo, si compila o si falta prepararlo.
	import Piloto, { type EstadoPiloto } from '#lib/interfaz/Piloto.svelte';
	import { taller } from './estado.svelte.ts';

	const [piloto, texto] = $derived.by((): [EstadoPiloto, string] => {
		if (taller.trabajando) return ['ocupado', 'Compilando'];
		if (taller.listo) return ['verde', 'Taller listo'];
		return taller.estado || taller.problema
			? ['rojo', 'Taller sin preparar']
			: ['apagado', 'Mirando el taller'];
	});
</script>

<span class="indicador" data-testid="taller"><Piloto estado={piloto} />{texto}</span>

<style>
	.indicador {
		display: inline-flex;
		align-items: center;
		gap: 8px;
		min-height: 2.25rem;
		padding: 2px 12px 2px 8px;
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-size: 1rem;
		font-weight: 600;
	}
</style>
