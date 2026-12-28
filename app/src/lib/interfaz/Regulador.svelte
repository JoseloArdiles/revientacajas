<script lang="ts">
	// El regulador (CMP-21): un raíl grabado con un mando de radio. Debajo hay un `<input type="range">` de verdad,
	// así que las flechas, `Re Pág`, `Av Pág`, `Inicio` y `Fin` funcionan solas. El valor se lee siempre al lado.
	//
	// El nombre se le da con `<label for={id}>`, con `aria-labelledby` o con `aria-label`.
	import type { HTMLInputAttributes } from 'svelte/elements';

	interface Props extends Omit<
		HTMLInputAttributes,
		'type' | 'value' | 'min' | 'max' | 'step' | 'oninput'
	> {
		valor: number;
		min?: number;
		max?: number;
		paso?: number;
		/** Cómo se lee el valor: `125 %`. */
		texto?: (valor: number) => string;
		/** Cómo lo dice el lector de pantalla, si no es igual: «125 por ciento». */
		voz?: (valor: number) => string;
		/** Una marca debajo de cada paso, como en el dial de una radio. Para pocos pasos. */
		muescas?: boolean;
		alCambiar?: (valor: number) => void;
	}

	const propio = $props.id();
	let {
		id = propio,
		valor = $bindable(),
		min = 0,
		max = 100,
		paso = 1,
		texto = String,
		voz = texto,
		muescas = false,
		alCambiar,
		...resto
	}: Props = $props();

	const relleno = $derived((valor - min) / (max - min || 1));

	function mover(e: Event & { currentTarget: HTMLInputElement }) {
		valor = e.currentTarget.valueAsNumber;
		alCambiar?.(valor);
	}
</script>

<span class="regulador" style:--relleno={relleno}>
	<input
		{...resto}
		{id}
		type="range"
		{min}
		{max}
		step={paso}
		value={valor}
		aria-valuetext={voz(valor)}
		oninput={mover}
	/>
	<output for={id}>{texto(valor)}</output>
	{#if muescas}
		<span class="muescas" style:--pasos={(max - min) / paso} aria-hidden="true"></span>
	{/if}
</span>

<style>
	.regulador {
		--mando: 2rem;
		--rail: 0.625rem;
		display: grid;
		flex: 1 1 14rem;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		column-gap: var(--esp-3);
		/* Sin esto, Firefox no deja encoger el regulador por debajo de su ancho natural. */
		min-width: 0;
		max-width: 24rem;
	}
	output {
		min-width: 4.5ch;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
		text-align: right;
	}
	input {
		width: 100%;
		min-width: 0;
		height: max(var(--zona-pulsable), var(--mando));
		margin: 0;
		border-radius: var(--radio-boton);
		background: none;
		appearance: none;
		cursor: pointer;
	}
	input:disabled {
		cursor: not-allowed;
		opacity: 0.6;
	}
	/* El raíl. Se llena de latón hasta el centro del mando, que no llega nunca a los extremos. */
	input::-webkit-slider-runnable-track {
		height: var(--rail);
		border-radius: 99px;
		background:
			linear-gradient(var(--laton), var(--laton)) 0 0 /
				calc(var(--mando) / 2 + (100% - var(--mando)) * var(--relleno)) 100% no-repeat,
			var(--pizarra);
		box-shadow:
			var(--grabado),
			0 0 0 1px var(--borde);
	}
	input::-moz-range-track {
		height: var(--rail);
		border-radius: 99px;
		background: var(--pizarra);
		box-shadow:
			var(--grabado),
			0 0 0 1px var(--borde);
	}
	input::-moz-range-progress {
		height: var(--rail);
		border-radius: 99px;
		background: var(--laton);
	}
	/* El mando: el borde moleteado, para agarrarlo, y la tapa. */
	input::-webkit-slider-thumb {
		width: var(--mando);
		height: var(--mando);
		margin-top: calc((var(--rail) - var(--mando)) / 2);
		border: 0;
		border-radius: 50%;
		appearance: none;
		background:
			radial-gradient(
				circle closest-side,
				var(--placa) 0 50%,
				var(--placa-luz) 54% 58%,
				var(--placa-canto) 62% 68%,
				transparent 70%
			),
			repeating-conic-gradient(var(--placa-canto) 0 6deg, var(--placa-luz) 8deg 13deg, var(--placa-canto) 15deg);
		box-shadow:
			inset 0 0 0 1.5px var(--placa-canto),
			0 2px 0 var(--placa-canto),
			0 6px 8px -4px var(--sombra-puerta);
	}
	input::-moz-range-thumb {
		width: var(--mando);
		height: var(--mando);
		border: 0;
		border-radius: 50%;
		background:
			radial-gradient(
				circle closest-side,
				var(--placa) 0 50%,
				var(--placa-luz) 54% 58%,
				var(--placa-canto) 62% 68%,
				transparent 70%
			),
			repeating-conic-gradient(var(--placa-canto) 0 6deg, var(--placa-luz) 8deg 13deg, var(--placa-canto) 15deg);
		box-shadow:
			inset 0 0 0 1.5px var(--placa-canto),
			0 2px 0 var(--placa-canto),
			0 6px 8px -4px var(--sombra-puerta);
	}
	input:hover::-webkit-slider-thumb {
		filter: brightness(1.06);
	}
	input:hover::-moz-range-thumb {
		filter: brightness(1.06);
	}
	/* Las marcas caen justo debajo del centro del mando en cada paso. */
	.muescas {
		grid-column: 1;
		height: 0.375rem;
		margin: -0.25rem calc(var(--mando) / 2 - 1px) 0;
		background: repeating-linear-gradient(
			90deg,
			var(--borde) 0 2px,
			transparent 2px calc((100% - 2px) / var(--pasos))
		);
	}
	/* Con colores forzados no se pintan los degradados ni las sombras: el raíl con su cerco y el mando liso. */
	@media (forced-colors: active) {
		input::-webkit-slider-runnable-track {
			outline: 1px solid CanvasText;
		}
		input::-moz-range-track {
			outline: 1px solid CanvasText;
		}
		input::-moz-range-progress {
			background: Highlight;
		}
		input::-webkit-slider-thumb {
			background: Highlight;
		}
		input::-moz-range-thumb {
			background: Highlight;
		}
	}
</style>
