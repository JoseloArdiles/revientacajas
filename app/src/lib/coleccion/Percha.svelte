<script lang="ts">
	// Un género colgado de su varilla de latón, cada cosa con su etiqueta de papel. Es un grupo de opciones de toda la
	// vida: en el puesto del Tuerto, elegir es probar; en la trastienda, ponérselo. La etiqueta entera se pulsa, y con
	// las flechas se pasa de una cosa a la de al lado.
	import Icono from '#lib/interfaz/Icono.svelte';
	import { numero } from '#lib/textos.ts';
	import Esfera from './Esfera.svelte';
	import type { SeVe } from './genero.ts';
	import './madera.css';
	import Panuelo from './Panuelo.svelte';

	export interface Colgada {
		id: string;
		nombre: string;
		precio?: number;
		/** «Es tuyo», «Puesto», «Te faltan 110 monedas». */
		estado?: string;
		/** Lleva su marca de visto: ya no hay que comprarla. */
		tuya?: boolean;
	}

	interface Props {
		/** Para el lector de pantalla: «Esmaltes del dial». */
		rotulo: string;
		que: SeVe;
		cosas: readonly Colgada[];
		elegida: string | undefined;
		alElegir: (id: string) => void;
	}

	let { rotulo, que, cosas, elegida, alElegir }: Props = $props();

	const nombre = $props.id();
</script>

<fieldset>
	<legend class="solo-lector">{rotulo}</legend>
	<ul>
		{#each cosas as cosa (cosa.id)}
			<li>
				<label>
					<input
						type="radio"
						name={nombre}
						value={cosa.id}
						checked={cosa.id === elegida}
						onchange={() => alElegir(cosa.id)}
					/>
					<span class={['pieza', que]}>
						{#if que === 'esmalte_dial'}
							<svg class="gancho" viewBox="0 0 20 34" aria-hidden="true" focusable="false">
								<path d="M10 34V17M10 17C4 15 3 6 10 5S17 13 13.5 15" />
							</svg>
							<Esfera esmalte={cosa.id} />
						{:else}
							<Panuelo cual={cosa.id} />
						{/if}
					</span>
					<span class="etiqueta">
						<span class="bola" aria-hidden="true"></span>
						<strong>{cosa.nombre}</strong>
						{#if cosa.precio !== undefined}
							<span class="precio">
								<Icono nombre="moneda" tam={18} />{numero(cosa.precio)}<span class="solo-lector"> monedas</span>
							</span>
						{/if}
						{#if cosa.estado}
							<span class={['estado', { tuya: cosa.tuya }]}>
								{#if cosa.tuya}<Icono nombre="exito" tam={18} />{/if}{cosa.estado}
							</span>
						{/if}
					</span>
				</label>
			</li>
		{/each}
	</ul>
</fieldset>

<style>
	/* Encima de la madera, el foco es siempre del latón claro de las placas: el de día no se vería. */
	fieldset {
		--foco-anillo: 3px solid var(--placa);
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}
	:global(:root[data-contraste='alto']) fieldset {
		--foco-anillo: 4px solid var(--placa);
	}
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(8.75rem, 100%), 1fr));
		row-gap: var(--esp-4);
		margin: 0;
		padding: 0;
		/* La varilla de la última fila sigue hasta el borde de la pared. */
		overflow: clip;
		overflow-clip-margin: 6px;
		list-style: none;
	}
	/* Cada cosa trae su trozo de varilla: puestas en fila, es una sola. */
	li {
		position: relative;
		padding-inline: 5px;
	}
	li::before {
		content: '';
		position: absolute;
		top: 13px;
		right: 0;
		left: 0;
		height: 8px;
		background: linear-gradient(var(--placa-luz), var(--placa) 35%, var(--placa-canto));
		box-shadow: 0 5px 5px -2px rgb(0 0 0 / 0.5);
	}
	li:last-child::before {
		right: -100vw;
	}
	label {
		position: relative;
		display: grid;
		grid-template-rows: auto 1fr;
		justify-items: center;
		height: 100%;
		border-radius: var(--radio-boton);
		cursor: pointer;
	}
	input {
		position: absolute;
		z-index: 1;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}
	label:has(:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: -1px;
	}
	.pieza {
		position: relative;
		display: block;
		width: min(6rem, 86%);
		padding-bottom: 10px;
		transition: transform var(--dur-rapida) var(--curva-salida);
		transform-origin: 50% 16px;
	}
	.esmalte_dial {
		padding-top: 34px;
	}
	/* Las pinzas muerden la varilla. */
	.panuelo {
		width: min(6.5rem, 92%);
		padding-top: 7px;
	}
	.gancho {
		position: absolute;
		top: 8px;
		left: calc(50% - 10px);
		width: 20px;
		height: 34px;
		fill: none;
		stroke: var(--placa);
		stroke-width: 2.6;
		stroke-linecap: round;
		filter: drop-shadow(1px 2px 1px rgb(0 0 0 / 0.5));
	}
	label:hover .pieza {
		transform: rotate(-1.6deg);
	}
	:global(:root:is([data-movimiento='reducido'], [data-movimiento='ninguno'])) .pieza {
		transform: none !important;
	}
	/* La etiqueta: una cartulina con la esquina cortada, y el punto de la opción arriba. */
	.etiqueta {
		display: grid;
		align-content: start;
		justify-items: center;
		gap: 2px;
		width: 100%;
		padding: 8px 6px 10px;
		border-radius: var(--radio-ficha);
		background: var(--hoja);
		box-shadow:
			inset 0 0 0 1px var(--sombra-chapa),
			0 2px 0 rgb(0 0 0 / 0.34),
			0 8px 12px -8px rgb(0 0 0 / 0.6);
		color: var(--texto);
		font-size: 1rem;
		line-height: 1.25;
		text-align: center;
	}
	.bola {
		width: 16px;
		height: 16px;
		border-radius: 50%;
		box-shadow: inset 0 0 0 2px var(--borde);
	}
	strong {
		max-width: 100%;
		font-weight: 600;
		hyphens: auto;
		overflow-wrap: break-word;
	}
	.precio,
	.estado {
		display: inline-flex;
		align-items: center;
		gap: 4px;
	}
	.precio {
		font-weight: 600;
		font-variant-numeric: tabular-nums;
	}
	.precio :global(svg) {
		color: var(--laton);
	}
	.estado {
		color: var(--texto-tenue);
	}
	.tuya {
		color: var(--exito);
		font-weight: 600;
	}
	label:has(:checked) .etiqueta {
		box-shadow:
			inset 0 0 0 3px var(--laton),
			0 2px 0 rgb(0 0 0 / 0.34),
			0 10px 14px -8px rgb(0 0 0 / 0.7);
	}
	label:has(:checked) .bola {
		background: radial-gradient(circle, var(--laton) 0 4px, transparent 4.5px);
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	/* En el móvil caben tres con la letra normal, y dos cuando es grande. */
	@media (max-width: 599px) {
		ul {
			grid-template-columns: repeat(auto-fill, minmax(min(6.75rem, 100%), 1fr));
		}
		li {
			padding-inline: 3px;
		}
	}
	@media (forced-colors: active) {
		label:has(:checked) .etiqueta {
			outline: 3px solid Highlight;
		}
	}
</style>
