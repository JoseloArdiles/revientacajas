<script lang="ts">
	// Los pilotos de la caja (CMP-08): una alarma encendida es un octógono con ✕ y una apagada, un círculo
	// vacío. La forma ya lo dice, y al lado va escrito: «Alarmas: 1 de 3».
	import * as textos from '#lib/textos.ts';

	/** `late`: acaba de saltar la alarma. Dos latidos, o tres si es la general (canon K58). */
	let { encendidos, late = 0 }: { encendidos: number; late?: number } = $props();
</script>

<span class="alarmas" data-testid="alarmas">
	<span class="pilotos" aria-hidden="true">
		{#each { length: textos.PILOTOS }, i (i)}
			<svg
				viewBox="0 0 24 24"
				class={{ encendido: i < encendidos, late: late > 0 && i === encendidos - 1 }}
				style:--latidos={late}
			>
				{#if i < encendidos}
					<path d="M8.3 3h7.4L21 8.3v7.4L15.7 21H8.3L3 15.7V8.3Z" />
					<path class="cruz" d="M9.2 9.2l5.6 5.6M14.8 9.2l-5.6 5.6" />
				{:else}
					<circle cx="12" cy="12" r="8.5" />
				{/if}
			</svg>
		{/each}
	</span>
	{textos.alarmas(encendidos)}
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
	svg {
		width: 1.25rem;
		height: 1.25rem;
		fill: none;
		stroke: var(--borde);
		stroke-width: 2;
	}
	.encendido {
		fill: var(--error);
		stroke: var(--error);
	}
	.cruz {
		stroke: var(--esmalte);
	}
	.late {
		animation: latido 500ms var(--curva-salida) var(--latidos);
	}
	@keyframes latido {
		50% {
			transform: scale(1.3);
		}
	}
	:global(:root[data-movimiento='reducido']) .late {
		animation: none;
	}
</style>
