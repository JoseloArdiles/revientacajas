<script lang="ts">
	// El interruptor de baquelita (CMP-20): sí o no. Es un botón con `role="switch"`: el lector de pantalla dice su
	// nombre y si está activado, y al lado se lee «Sí» o «No», para que no dependa de la posición ni del color.
	//
	// El nombre se le da con `aria-labelledby` (lo normal: el rótulo está a la izquierda) o con `aria-label`.
	import type { HTMLButtonAttributes } from 'svelte/elements';

	interface Props extends Omit<HTMLButtonAttributes, 'role' | 'type' | 'onclick' | 'children'> {
		activo: boolean;
		/** Lo que se lee al lado: apagado y encendido. */
		palabras?: [string, string];
		alCambiar?: (activo: boolean) => void;
	}

	let {
		activo = $bindable(),
		palabras = ['No', 'Sí'],
		alCambiar,
		...resto
	}: Props = $props();

	/** La luz no gira con la palanca: sigue viniendo de arriba a la izquierda. */
	const lado = $derived(activo ? 'translate(21)' : undefined);

	function cambiar() {
		activo = !activo;
		alCambiar?.(activo);
	}
</script>

<button {...resto} type="button" role="switch" aria-checked={activo} onclick={cambiar}>
	<svg viewBox="0 0 52 32" aria-hidden="true" focusable="false">
		<rect class="caja" x="1" y="1" width="50" height="30" rx="7" />
		<path class="canto" d="M8 2.5h36" />
		<rect class="ranura" x="8" y="9.5" width="36" height="13" rx="6.5" />
		<path class="labio" d="M14 23h24" />
		<!-- La palanca sale del centro. Al cambiar pasa por él, como una vista de frente. -->
		<g class="palanca">
			<path class="cana" d="M27 16H16" />
			<circle class="pomo" cx="15.5" cy="16" r="10" />
		</g>
		<path class="vuelta" d="M8 19.5a8.5 8.5 0 0 0 15 0" transform={lado} />
		<path class="brillo" d="M10 12.8a7 7 0 0 1 4.5-3.3" transform={lado} />
	</svg>
	<span class="estado" aria-hidden="true">
		<!-- Las dos, una encima de otra: el botón no cambia de ancho. -->
		<span class={{ fuera: activo }}>{palabras[0]}</span>
		<span class={{ fuera: !activo }}>{palabras[1]}</span>
	</span>
</button>

<style>
	button {
		display: inline-flex;
		align-items: center;
		gap: var(--esp-3);
		min-height: var(--zona-pulsable);
		padding: 0 var(--esp-1);
		border: 0;
		border-radius: var(--radio-boton);
		background: none;
		font-weight: 600;
		cursor: pointer;
	}
	svg {
		flex: none;
		width: 3.25rem;
		height: 2rem;
		fill: none;
		overflow: visible;
		filter: drop-shadow(0 2px 0 var(--sombra-chapa));
	}
	.caja {
		fill: var(--baquelita);
		stroke: var(--borde);
		stroke-width: 2;
	}
	.canto {
		stroke: var(--baquelita-luz);
		stroke-linecap: round;
	}
	.ranura {
		fill: rgb(0 0 0 / 0.5);
	}
	.labio {
		stroke: var(--baquelita-luz);
	}
	.palanca {
		transform-origin: 26px 16px;
		transition: transform var(--dur-rapida) var(--curva-salida);
	}
	.cana {
		stroke: var(--placa-canto);
		stroke-width: 7;
		stroke-linecap: round;
	}
	.pomo {
		fill: var(--marfil-esfera);
		stroke: rgb(0 0 0 / 0.6);
		transition: fill var(--dur-rapida) linear;
	}
	.vuelta {
		stroke: rgb(0 0 0 / 0.22);
		stroke-width: 2.5;
		stroke-linecap: round;
	}
	.brillo {
		stroke: rgb(255 255 255 / 0.8);
		stroke-width: 2;
		stroke-linecap: round;
	}
	[aria-checked='true'] .palanca {
		transform: scaleX(-1);
	}
	[aria-checked='true'] .pomo {
		fill: var(--placa);
	}
	.estado {
		display: grid;
		text-align: left;
	}
	.estado span {
		grid-area: 1 / 1;
	}
	.fuera {
		visibility: hidden;
	}
	[aria-checked='false'] .estado {
		color: var(--texto-tenue);
	}
	button:hover svg {
		filter: brightness(1.06) drop-shadow(0 2px 0 var(--sombra-chapa));
	}
	button:disabled {
		cursor: not-allowed;
		opacity: 0.6;
	}
	:global(:root[data-contraste='alto']) :is(.caja, .ranura) {
		fill: var(--esmalte);
	}
	:global(:root[data-contraste='alto']) .pomo {
		stroke: var(--texto);
		stroke-width: 2;
	}
	:global(:root[data-contraste='alto']) :is(.canto, .labio, .vuelta, .brillo) {
		stroke: none;
	}
	/* Reducidas: la palanca aparece ya en el otro lado. */
	:global(:root[data-movimiento='reducido']) .palanca {
		transition: none;
	}
</style>
