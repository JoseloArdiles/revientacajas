<script lang="ts">
	// El carné de la banda (CMP-06, plan 4.12.3): quién eres, tu rango con su sello y lo que falta para el siguiente. El
	// oficio nunca baja. Después del último rango, una estrella por cada 3000 puntos: las cuenta el núcleo.
	//
	// Es una ficha de papel. La silueta, el sello y las estrellas son dibujos: lo que dicen está también escrito.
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
		<p class="cabecera" id="{id}-carne">Carné de la banda</p>
		<div class="foto">
			<Silueta silueta={vista.perfil.silueta} panuelo={puesto.panuelo} tam={5} />
		</div>
		<div class="quien">
			<p class="alias">{vista.perfil.alias || 'Sin alias'}</p>
			{#if titulo}<p class="titulo">«{titulo}»</p>{/if}
		</div>
		<svg class="sello" viewBox="0 0 64 64" aria-hidden="true" focusable="false">
			<circle cx="32" cy="32" r="29" stroke-width="3" />
			<circle cx="32" cy="32" r="22.5" stroke-width="1.5" />
			<text x="32" y="41" text-anchor="middle">{oficio.rango}</text>
		</svg>
		<div class="rango">
			<p>Rango {oficio.rango} de {RANGOS}: <strong>{textos.rango(oficio.rango, trato)}</strong></p>
			{#if oficio.estrellas > 0}
				<p class="estrellas">
					{#each { length: dibujadas }, i (i)}
						<svg viewBox="0 0 20 20" aria-hidden="true" focusable="false"><path d={ESTRELLA} /></svg>
					{/each}
					{textos.cuantos(oficio.estrellas, 'estrella', 'estrellas')} de oficio
				</p>
			{/if}
		</div>
		<div class="oficio">
			<p>Oficio {textos.numero(oficio.puntos)}. {falta}.</p>
			<Rail
				nombre="Oficio"
				parte={total > 0 ? (oficio.puntos - oficio.desde) / total : 1}
				texto="Oficio {textos.numero(oficio.puntos)}. {falta}"
			/>
		</div>
	</section>
{/if}

<style>
	.carne {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--esp-3) var(--esp-4);
		box-sizing: border-box;
		width: 100%;
		max-width: 32rem;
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
	/* La foto: la silueta de quien juega, con el pañuelo que lleva puesto. */
	.foto {
		padding: 4px 2px 0;
		border: 3px solid var(--esmalte);
		border-radius: 3px;
		background: var(--cardenillo);
		box-shadow: 0 0 0 1px var(--borde);
		color: var(--tinta-esfera);
	}
	.alias {
		overflow-wrap: anywhere;
		font-family: var(--fuente-titulos);
		font-size: 1.5rem;
		font-weight: 700;
		line-height: 1.2;
	}
	.titulo {
		font-style: italic;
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
	.rango,
	.oficio {
		grid-column: 1 / -1;
	}
	.rango p {
		hyphens: manual;
	}
	.oficio {
		display: grid;
		gap: 6px;
		font-variant-numeric: tabular-nums;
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
	@media (max-width: 359px) {
		.sello {
			display: none;
		}
	}
</style>
