<script lang="ts">
	// M1, la carga del furgón: abierto por un lado, con el mostrador (la pila) y la consigna (el montículo) dentro. En
	// el muelle espera lo que falta por cargar.
	import type { Mesa } from './mesa.svelte.ts';
	import PiezaSuelta from './PiezaSuelta.svelte';

	let { mesa }: { mesa: Mesa } = $props();

	const PARTES = [
		{ sitio: 0, clase: 'mostrador', titulo: 'Mostrador', memoria: 'la pila', aqui: 'Al mostrador' },
		{ sitio: 1, clase: 'consigna', titulo: 'Consigna', memoria: 'el montículo', aqui: 'A la consigna' }
	];

	/** Las piezas que están en ese sitio. Se guarda su número: con él las conoce la mesa. */
	const las = (sitio: number | null) =>
		mesa.vista.piezas.flatMap((p, cual) => (p.puesta === sitio ? [cual] : []));
	const conPieza = $derived(mesa.cogida !== undefined);
</script>

<div class="furgon">
	<div class="caja">
		{#each PARTES as { sitio, clase, titulo, memoria, aqui } (sitio)}
			<section class={['parte', clase, { espera: conPieza }]} data-sitio={sitio} aria-label="{titulo}: {memoria}">
				<h4>{titulo} <span>({memoria})</span></h4>
				<ul>
					{#each las(sitio) as cual (cual)}<li><PiezaSuelta {mesa} {cual} /></li>{/each}
				</ul>
				<!-- Su sitio está siempre: si apareciera de pronto, movería las piezas. -->
				<div class="hueco">
					{#if conPieza}
						<button class="aqui" onclick={() => mesa.poner(sitio)}>{aqui}</button>
					{/if}
				</div>
			</section>
		{/each}
	</div>
	<svg class="morro" viewBox="0 0 90 150" preserveAspectRatio="xMinYMax meet" aria-hidden="true">
		<path class="chapa" d="M0 8h34c10 0 17 5 21 14l14 36 14 6c5 2 7 6 7 11v63a8 8 0 0 1-8 8H0z" />
		<path class="cristal" d="M12 22h20c6 0 10 3 12 8l11 28H12z" />
		<path class="raya" d="M0 92h90M10 72h16" />
		<circle class="faro" cx="82" cy="104" r="6" />
	</svg>
	<svg class="bajos" viewBox="0 0 400 34" preserveAspectRatio="none" aria-hidden="true">
		<path class="chasis" d="M0 0h400v8H0z" />
	</svg>
	<span class="rueda" style:left="14%"></span>
	<span class="rueda" style:right="12%"></span>
</div>

<section class="muelle" data-sitio="mano" aria-label="Por cargar">
	<h4>En el muelle, por cargar</h4>
	<ul>
		{#each las(null) as cual (cual)}
			<li><PiezaSuelta {mesa} {cual} /></li>
		{:else}
			<li class="vacio">No queda nada en el muelle.</li>
		{/each}
	</ul>
</section>

<style>
	.furgon {
		position: relative;
		display: grid;
		grid-template-columns: minmax(0, 1fr) clamp(0px, 12cqi, 90px);
		align-items: end;
		padding-bottom: 34px;
	}
	.caja {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: var(--esp-3);
		padding: var(--esp-3);
		border-radius: var(--radio-ventanilla) var(--radio-ventanilla) 0 0;
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 0 0 0 2px var(--laton);
	}
	.parte {
		display: flex;
		flex-direction: column;
		gap: var(--esp-2);
		min-height: 15rem;
		padding: var(--esp-3);
		border-radius: var(--radio-boton);
		box-shadow: var(--grabado);
	}
	/* Las bandejas, unas encima de otras. */
	.mostrador {
		background: repeating-linear-gradient(
			0deg,
			color-mix(in srgb, var(--laton) 22%, var(--pizarra)) 0 2px,
			var(--pizarra) 2px 3.25rem
		);
	}
	/* Las puertas de las taquillas. */
	.consigna {
		background:
			linear-gradient(90deg, transparent calc(100% - 2px), color-mix(in srgb, var(--borde) 45%, transparent) 0) 0 0 /
				4.5rem 100%,
			linear-gradient(transparent calc(100% - 2px), color-mix(in srgb, var(--borde) 45%, transparent) 0) 0 0 / 100%
				3.25rem,
			var(--pizarra);
	}
	.espera {
		outline: 2px dashed var(--laton);
		outline-offset: -4px;
	}
	h4 {
		margin: 0;
		font-size: 1.0625rem;
	}
	.parte h4 {
		align-self: start;
		padding: 0 var(--esp-2);
		border-radius: var(--radio-ficha);
		background: var(--pizarra);
	}
	h4 span {
		font-weight: 400;
	}
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	.hueco {
		min-height: var(--zona-pulsable);
		margin-top: auto;
	}
	.aqui {
		width: 100%;
		min-height: var(--zona-pulsable);
		border: 2px dashed var(--laton);
		border-radius: var(--radio-boton);
		background: var(--esmalte);
		color: var(--laton);
		font-weight: 600;
		cursor: pointer;
	}
	.morro {
		width: 100%;
		height: auto;
		margin-left: -2px;
	}
	.chapa {
		fill: var(--esmalte-alto);
		stroke: var(--laton);
		stroke-width: 2;
	}
	.cristal {
		fill: var(--pizarra);
		stroke: var(--laton);
		stroke-width: 1.5;
	}
	.raya {
		fill: none;
		stroke: var(--laton);
		stroke-width: 1.5;
	}
	.faro {
		fill: var(--laton);
	}
	.bajos {
		position: absolute;
		left: 0;
		right: 0;
		bottom: 0;
		width: 100%;
		height: 34px;
	}
	.chasis {
		fill: var(--baquelita);
	}
	.rueda {
		position: absolute;
		bottom: 0;
		width: 34px;
		height: 34px;
		border: 9px solid var(--baquelita);
		border-radius: 50%;
		background: var(--metal);
		box-shadow: 0 0 0 1px var(--baquelita-luz);
	}
	.muelle {
		margin-top: var(--esp-4);
	}
	.muelle h4 {
		margin-bottom: var(--esp-2);
	}
	.muelle ul {
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 15rem), 1fr));
	}
	.vacio {
		min-height: var(--zona-pulsable);
		align-content: center;
		color: var(--texto-tenue);
	}
	@container (max-width: 34rem) {
		.furgon {
			grid-template-columns: minmax(0, 1fr);
		}
		.morro {
			display: none;
		}
		.caja {
			grid-template-columns: minmax(0, 1fr);
		}
		.parte {
			min-height: 9rem;
		}
	}
</style>
