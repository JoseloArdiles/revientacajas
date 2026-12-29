<script lang="ts">
	// El carné de la banda (CMP-06, plan 4.12.3): quién eres, tu rango con su sello y lo que falta para el siguiente. El
	// oficio nunca baja. Después del último rango, una estrella por cada 3000 puntos: las cuenta el núcleo.
	//
	// Es una ficha de papel con su retrato y su placa de nombre, que se cambian en la trastienda. La silueta, el sello y
	// las estrellas son dibujos: lo que dicen está también escrito.
	import MarcoDeRetrato from '#lib/coleccion/MarcoDeRetrato.svelte';
	import PlacaDeNombre from '#lib/coleccion/PlacaDeNombre.svelte';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Silueta from '#lib/perfil/Silueta.svelte';
	import * as textos from '#lib/textos.ts';
	import Rail from './Rail.svelte';

	/** Los rangos que hay. */
	const RANGOS = 12;
	/** Con más estrellas que estas, ya no se cuentan de un vistazo: se dibuja una, y el número está escrito. */
	const A_LA_VISTA = 10;
	const ESTRELLA = 'M10 1.6l2.5 5.4 5.9.7-4.4 4 1.2 5.8L10 14.6l-5.2 2.9 1.2-5.8-4.4-4 5.9-.7z';

	const id = $props.id();

	const vista = $derived(juego.vista);
	const oficio = $derived(vista?.oficio);
	const trato = $derived(vista?.perfil.trato);
	const titulo = $derived.by(() => {
		const cual = puesto.trastienda?.titulo;
		return cual && juego.motor.estuche().find((i) => i.id === cual)?.texto?.titulo;
	});
	const dibujadas = $derived(oficio && oficio.estrellas <= A_LA_VISTA ? oficio.estrellas : 1);
</script>

{#if vista && oficio}
	{@const total = (oficio.hasta ?? oficio.puntos) - oficio.desde}
	{@const falta = textos.loQueFalta(oficio, trato)}
	<section class="carne" aria-labelledby="{id}-carne">
		<div class="ficha">
			<p class="cabecera" id="{id}-carne">Carné de la banda</p>
			<div class="foto">
				<MarcoDeRetrato id={puesto.marco}>
					<Silueta silueta={vista.perfil.silueta} panuelo={puesto.panuelo} tam={null} />
				</MarcoDeRetrato>
			</div>
			<div class="quien">
				<PlacaDeNombre id={puesto.placa} alias={vista.perfil.alias || 'Sin alias'}>
					{textos.rango(oficio.rango, trato)}
				</PlacaDeNombre>
				{#if titulo}<p class="titulo">«{titulo}»</p>{/if}
			</div>
			<div class="oficio">
				<p>Rango {oficio.rango} de {RANGOS}. Oficio {textos.numero(oficio.puntos)}. {falta}.</p>
				{#if oficio.estrellas > 0}
					<p class="estrellas">
						{#each { length: dibujadas }, i (i)}
							<svg viewBox="0 0 20 20" aria-hidden="true" focusable="false"><path d={ESTRELLA} /></svg>
						{/each}
						{textos.cuantos(oficio.estrellas, 'estrella', 'estrellas')} de oficio
					</p>
				{/if}
				<Rail
					nombre="Oficio"
					parte={total > 0 ? (oficio.puntos - oficio.desde) / total : 1}
					texto="Oficio {textos.numero(oficio.puntos)}. {falta}"
				/>
			</div>
			<svg class="sello" viewBox="0 0 64 64" aria-hidden="true" focusable="false">
				<circle cx="32" cy="32" r="29" stroke-width="3" />
				<circle cx="32" cy="32" r="22.5" stroke-width="1.5" />
				<text x="32" y="41" text-anchor="middle">{oficio.rango}</text>
			</svg>
		</div>
	</section>
{/if}

<style>
	/* Se reparte según el ancho que le dejan, que depende también del tamaño de la letra. */
	.carne {
		container-type: inline-size;
		width: 100%;
		max-width: 32rem;
	}
	.ficha {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--esp-3) var(--esp-4);
		padding: 0 var(--esp-4) var(--esp-4);
		overflow: hidden;
		border-radius: var(--radio-ficha);
		background: var(--hoja);
		box-shadow: var(--ficha);
	}
	p {
		margin: 0;
	}
	/* La banda granate de arriba, de lado a lado de la ficha. */
	.cabecera {
		grid-column: 1 / -1;
		margin-inline: calc(-1 * var(--esp-4));
		padding: var(--esp-1) var(--esp-4);
		border-bottom: 3px double var(--laton);
		background: var(--granate);
		color: var(--sobre-granate);
		font-family: var(--fuente-titulos);
		font-weight: 700;
		letter-spacing: 0.04em;
	}
	.foto {
		width: 7rem;
	}
	.quien {
		display: grid;
		grid-column: 2 / -1;
		justify-items: center;
		gap: var(--esp-2);
		min-width: 0;
	}
	.titulo {
		font-style: italic;
		text-align: center;
	}
	/* Un tampón: un poco torcido y con la tinta gastada. */
	.sello {
		width: 4rem;
		fill: none;
		stroke: var(--granate-texto);
		transform: rotate(-9deg);
	}
	.sello text {
		fill: var(--granate-texto);
		stroke: none;
		font-family: var(--fuente-titulos);
		font-size: 26px;
		font-weight: 700;
	}
	.oficio {
		display: grid;
		grid-column: 1 / 3;
		gap: 6px;
		font-variant-numeric: tabular-nums;
	}
	.oficio p {
		hyphens: manual;
	}
	.estrellas {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 2px;
	}
	.estrellas svg {
		width: 1.25rem;
	}
	.estrellas svg:last-of-type {
		margin-right: var(--esp-1);
	}
	.estrellas path {
		fill: var(--laton);
	}
	@container (max-width: 27rem) {
		.ficha {
			column-gap: var(--esp-3);
		}
		.foto {
			width: 5.5rem;
		}
	}
	/* Sin sitio para el tampón, el rango ya está escrito. */
	@container (max-width: 20rem) {
		.sello {
			display: none;
		}
		.oficio {
			grid-column: 1 / -1;
		}
	}
	/* Ni para la foto al lado de la placa. */
	@container (max-width: 15rem) {
		.foto,
		.quien {
			grid-column: 1 / -1;
			justify-self: center;
		}
		.quien {
			width: 100%;
		}
	}
</style>
