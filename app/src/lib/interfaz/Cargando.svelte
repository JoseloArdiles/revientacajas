<script lang="ts">
	// Mientras llega algo que hay que esperar (ART-A04, plan 5.12): el dial, que gira diente a diente, y lo que se espera.
	// El dibujo tarda un momento en salir: si la espera es corta, no llega a parpadear.
	let { texto }: { texto: string } = $props();
</script>

<div>
	<svg viewBox="0 0 96 96" width="96" height="96" aria-hidden="true" focusable="false">
		<circle class="bisel" cx="48" cy="48" r="46" />
		<circle class="esfera" cx="48" cy="48" r="38" />
		<g>
			<!-- Cuarenta rayas y, cada cinco, una larga. -->
			<circle class="rayas" cx="48" cy="48" r="34" stroke-width="4" pathLength="400" stroke-dasharray="1.6 8.4" stroke-dashoffset=".8" />
			<circle class="rayas" cx="48" cy="48" r="32" stroke-width="8" pathLength="400" stroke-dasharray="3 47" stroke-dashoffset="1.5" />
			<circle class="bisel" cx="48" cy="48" r="17" />
			<path class="mando" d="M45 31h6v34h-6z" />
		</g>
		<path class="indice" d="M42 3h12l-6 11z" />
	</svg>
	<p role="status">{texto}</p>
</div>

<style>
	div {
		display: grid;
		justify-items: center;
		align-content: center;
		gap: var(--esp-4);
		min-height: 60vh;
	}
	p {
		margin: 0;
		text-align: center;
	}
	svg {
		animation: salir var(--dur-base) 300ms backwards;
	}
	@keyframes salir {
		from {
			opacity: 0;
		}
	}
	.bisel {
		fill: var(--placa);
		stroke: var(--placa-canto);
		stroke-width: 2;
	}
	.esfera {
		fill: var(--marfil-esfera);
	}
	.rayas {
		fill: none;
		stroke: var(--tinta-esfera);
	}
	.mando {
		fill: var(--tinta-esfera);
	}
	.indice {
		fill: var(--granate);
		stroke: var(--marfil-esfera);
	}
	/* En trinquete: un diente cada vez, como al marcar una combinación. */
	g {
		transform-origin: 48px 48px;
		animation: girar 4s steps(40) infinite;
	}
	@keyframes girar {
		to {
			transform: rotate(1turn);
		}
	}
	:global(:root:is([data-movimiento='reducido'], [data-movimiento='ninguno'])) :is(svg, g) {
		animation: none;
	}
</style>
