<script lang="ts">
	// Un género colgado de su varilla de latón, cada cosa con su etiqueta de papel. Es un grupo de opciones de toda la
	// vida: en el puesto del Tuerto, elegir es probar; en la trastienda, ponérselo. La etiqueta entera se pulsa, y con
	// las flechas se pasa de una cosa a la de al lado. De lo que se puede llevar a la vez (`varias`), son casillas.
	import Icono from '#lib/interfaz/Icono.svelte';
	import { numero } from '#lib/textos.ts';
	import './madera.css';
	import Pieza from './Pieza.svelte';
	import type { SeVe } from './secciones.ts';

	export interface Colgada {
		/** Vacío para «Ninguno». */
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
		elegidas: readonly string[];
		varias?: boolean;
		/** Con casillas, también al quitar la marca. */
		alElegir: (id: string, marcada: boolean) => void;
	}

	let { rotulo, que, cosas, elegidas, varias = false, alElegir }: Props = $props();

	const nombre = $props.id();

	/** Cómo se sujeta cada género: de un gancho, con sus pinzas o encima de una tabla con dos cuerdas. */
	const COMO_CUELGA: Record<SeVe, 'gancho' | 'pinzas' | 'tabla'> = {
		esmalte_dial: 'gancho',
		placa: 'gancho',
		marco: 'gancho',
		panuelo: 'pinzas',
		sonido_dial: 'tabla',
		ferro: 'tabla',
		terciopelo: 'tabla',
		esmalte_interfaz: 'gancho',
		portada: 'tabla',
		anilla: 'gancho'
	};
	const cuelga = $derived(COMO_CUELGA[que]);
</script>

<fieldset>
	<legend class="solo-lector">{rotulo}</legend>
	<ul>
		{#each cosas as cosa (cosa.id)}
			<li>
				<label>
					<input
						type={varias ? 'checkbox' : 'radio'}
						name={nombre}
						value={cosa.id}
						checked={elegidas.includes(cosa.id)}
						onchange={(e) => alElegir(cosa.id, e.currentTarget.checked)}
					/>
					<span class={['pieza', que, cuelga]}>
						{#if cuelga === 'gancho'}
							<svg class="gancho-de-laton" viewBox="0 0 20 34" aria-hidden="true" focusable="false">
								<path d="M10 34V17M10 17C4 15 3 6 10 5S17 13 13.5 15" />
							</svg>
						{/if}
						<span class="dibujo"><Pieza {que} cual={cosa.id} /></span>
					</span>
					<span class="etiqueta">
						<span class={['bola', { casilla: varias }]} aria-hidden="true"></span>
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
	.dibujo {
		display: block;
	}
	.gancho {
		padding-top: 34px;
	}
	/* Las pinzas muerden la varilla. */
	.pinzas {
		width: min(6.5rem, 92%);
		padding-top: 7px;
	}
	.gancho-de-laton {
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
	/* Un columpio: dos cuerdas que bajan de la varilla y, abajo, la tabla. */
	.tabla {
		display: grid;
		align-items: end;
		padding: 30px 9px 19px;
	}
	.tabla::before {
		content: '';
		position: absolute;
		inset: 12px 3px 14px;
		border-inline: 2px solid color-mix(in oklab, var(--placa), var(--herrumbre) 45%);
	}
	.tabla::after {
		content: '';
		position: absolute;
		right: -3px;
		bottom: 10px;
		left: -3px;
		height: 9px;
		border-radius: 2px;
		background: var(--canto-de-madera);
		box-shadow:
			0 0 0 1px var(--madera-sombra),
			0 5px 5px -1px rgb(0 0 0 / 0.5);
	}
	.tabla .dibujo {
		position: relative;
	}
	.portada .dibujo {
		width: 74%;
		margin-inline: auto;
	}
	.placa,
	.esmalte_interfaz {
		width: min(7.5rem, 94%);
	}
	.placa {
		display: grid;
		align-content: center;
		padding-block: 40px 14px;
	}
	.anilla {
		width: min(5rem, 80%);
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
	.casilla {
		border-radius: 4px;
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
	label:has(:checked) .casilla {
		background: conic-gradient(var(--laton) 0 0) center / 8px 8px no-repeat;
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
