<script lang="ts">
	// El retrato de quien habla, en su medallón de latón. Es un adorno: al lado va siempre el nombre.
	import type { Personaje } from '#lib/nucleo/motor.ts';
	import Busto from '#lib/personajes/Busto.svelte';
	import type { Gesto } from '#lib/personajes/gestos.ts';

	interface Props {
		quien: Personaje;
		gesto?: Gesto;
		tam?: number;
	}

	let { quien, gesto, tam = 72 }: Props = $props();
</script>

<span class="medallon" style:width={`${tam / 16}rem`} style:height={`${tam / 16}rem`} aria-hidden="true">
	<Busto {quien} {gesto} cabeza />
</span>

<style>
	.medallon {
		flex: none;
		display: block;
		overflow: hidden;
		padding: 3px;
		border-radius: 50%;
		/* El aro se pinta por detrás, y el busto se recorta dentro. */
		background: linear-gradient(160deg, var(--placa-luz, var(--placa)), var(--placa) 45%, var(--placa-canto));
		box-shadow: 0 1px 0 var(--sombra-chapa);
	}
	.medallon > :global(svg) {
		border-radius: 50%;
		background: #3f7565;
	}
</style>
