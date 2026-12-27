<script lang="ts">
	// El plano de la Línea 1 (ART-U16, plan 4.5.1): una chapa esmaltada, como las que hay encima de las puertas de un
	// tranvía, con la ciudad detrás. Con sitio, cada parada está en su lugar del plano; en estrecho o con el texto
	// muy grande, la línea se pone de pie y es una lista.
	//
	// Las dos son la misma lista de enlaces, colocada de dos maneras con CSS: el lector de pantalla y el teclado
	// encuentran siempre las 17 paradas una sola vez y en orden.
	import { consejo } from '#lib/ferro/consejos.svelte.ts';
	import type { VistaParada, VistaPartida } from '#lib/nucleo/motor.ts';
	import { rutaDeParada } from '#lib/rutas.ts';
	import * as textos from '#lib/textos.ts';
	import { ALTO, ANCHO, LUGARES } from './ciudad.ts';
	import Ciudad from './Ciudad.svelte';
	import Disco from './Disco.svelte';
	import Edificio from './Edificio.svelte';

	interface Props {
		vista: VistaPartida;
		/** Donde se está: la caja a medias o la primera que se puede abrir. */
		aqui?: VistaParada['parada'];
	}

	let { vista, aqui }: Props = $props();

	/** Solo la primera parada sin servicio y la primera cerrada lo dicen en pantalla (plan 1.1.3); las demás, al
	 *  lector de pantalla: el plano se llenaría de la misma frase. */
	const sinServicio = $derived(vista.paradas.find((p) => p.estado === 'sin_servicio'));
	const cerrada = $derived(vista.paradas.find((p) => p.estado === 'bloqueada'));

	const enServicio = (p?: VistaParada) =>
		p !== undefined && p.estado !== 'sin_servicio' && p.estado !== 'bloqueada';
	/** Hasta dónde llega la vía de latón: los tramos seguidos, desde la estación, que ya se han hecho. */
	const recorridos = $derived.by(() => {
		let cuantos = 0;
		while (enServicio(vista.paradas[cuantos + 1])) cuantos++;
		return cuantos;
	});

	const cajasDe = (parada: VistaParada) => vista.cajas.filter((c) => c.parada === parada.parada);
	const abiertasDe = (parada: VistaParada) => cajasDe(parada).filter((c) => c.acceso === 'Abierta').length;

	const empezada = (parada: VistaParada) =>
		cajasDe(parada).some((c) => c.acceso === 'Abierta' || c.acceso === 'AMedias');

	/** Cómo va una parada, en palabras. El dibujo del disco solo lo repite. */
	function comoVa(parada: VistaParada): string {
		const cajas = cajasDe(parada).length;
		const abiertas = abiertasDe(parada);
		switch (parada.estado) {
			case 'terminada':
				return `Terminada: ${abiertas} de ${textos.cuantasCajas(parada.parada, cajas)}`;
			case 'convalidada':
				return 'Convalidada: falta su caja del distrito';
			case 'abierta':
				// El proyecto final se puede dejar a medias y retomarlo otra noche.
				if (parada.parada === 'banco' && empezada(parada)) {
					return `En curso: ${abiertas} de ${textos.cuantasCajas('banco', cajas)}`;
				}
				return abiertas === 0 && parada.parada !== aqui
					? 'Disponible'
					: parada.parada === 'banco'
						? `${abiertas} de ${textos.cuantasCajas('banco', cajas)}`
						: `${abiertas} de ${textos.cuantos(cajas, 'caja abierta', 'cajas abiertas')}`;
			case 'bloqueada': {
				if (parada.parada === 'banco') return 'Se abre con los 15 pestillos retirados';
				const antes = vista.paradas[vista.paradas.indexOf(parada) - 1];
				return antes ? `Se abre al terminar ${antes.nombre}` : 'Se abre después';
			}
			case 'sin_servicio':
				return parada.parada === 'banco'
					? 'Se abre con los 15 pestillos retirados'
					: 'Sin servicio todavía';
		}
	}
	const loDiceEnPantalla = (parada: VistaParada) =>
		enServicio(parada) || parada.parada === 'banco' || parada === sinServicio || parada === cerrada;

	/** Lo que significa cada disco. Solo los que hay ahora mismo en el plano. */
	const LEYENDA = [
		['terminada', 'Terminada'],
		['abierta', 'Disponible'],
		['convalidada', 'Convalidada'],
		['bloqueada', 'Cerrada'],
		['sin_servicio', 'Sin servicio todavía']
	] as const;
	const leyenda = $derived(
		LEYENDA.filter(([estado]) =>
			vista.paradas.some((p) => p.estado === estado && p.parada !== aqui && p.parada !== 'banco')
		)
	);

	let lista = $state<HTMLElement>();

	/** Las flechas recorren la línea; Inicio y Fin van a las puntas. */
	function tecla(e: KeyboardEvent) {
		const paradas = [...(lista?.querySelectorAll('a') ?? [])];
		const cual = paradas.indexOf(document.activeElement as HTMLAnchorElement);
		const adonde = {
			ArrowDown: cual + 1,
			ArrowRight: cual + 1,
			ArrowUp: cual - 1,
			ArrowLeft: cual - 1,
			Home: 0,
			End: paradas.length - 1
		}[e.key];
		if (cual === -1 || adonde === undefined || e.ctrlKey || e.altKey || e.metaKey) return;
		e.preventDefault();
		paradas[adonde]?.focus();
	}
</script>

<section class="linea" aria-labelledby="titulo-linea">
	<div class="chapa">
		<h2 id="titulo-linea">Paradas de la Línea 1</h2>
		<div class="plano">
			<div class="ciudad">
				<Ciudad {recorridos} />
				<!-- La rosa de los vientos va aparte: si se estirara con el plano, dejaría de ser redonda. -->
				<svg class="rosa" viewBox="0 0 80 80" aria-hidden="true" focusable="false">
					<circle cx="40" cy="44" r="25" /><circle cx="40" cy="44" r="21.5" />
					<path class="punta" d="M40 14L45.5 38.5 70 44 45.5 49.5 40 74 34.5 49.5 10 44 34.5 38.5Z" />
					<path class="canto" d="M40 14V44L45.5 38.5ZM70 44H40L45.5 49.5ZM40 74V44L34.5 49.5ZM10 44H40L34.5 38.5Z" />
					<text x="40" y="10.5">N</text>
				</svg>
			</div>
			<!-- Las teclas las atiende la lista entera: el foco va de un enlace a otro. -->
			<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
			<ol bind:this={lista} aria-labelledby="titulo-linea" role="list" onkeydown={tecla}>
				{#each vista.paradas as parada, i (parada.parada)}
					{@const estaAqui = parada.parada === aqui}
					{@const lugar = LUGARES[i]}
					<li
						class={[
							lugar?.lado,
							{
								banco: parada.parada === 'banco',
								aqui: estaAqui,
								apagada: !enServicio(parada),
								llega: i > 0 && i <= recorridos,
								sale: i < recorridos
							}
						]}
						style:--x="{((lugar?.x ?? 0) / ANCHO) * 100}%"
						style:--y="{((lugar?.y ?? 0) / ALTO) * 100}%"
					>
						<a
							href={rutaDeParada(parada.parada)}
							aria-current={estaAqui ? 'location' : undefined}
							{@attach estaAqui && consejo('linea')}
						>
							<span class="disco">
								<Disco
									parada={parada.parada}
									estado={parada.parada === 'banco' && !enServicio(parada) ? 'bloqueada' : parada.estado}
									actual={estaAqui}
									cajas={cajasDe(parada).length || undefined}
									abiertas={abiertasDe(parada)}
								/>
							</span>
							<span class="rotulo">
								<strong>
									<span class="solo-lector"
										>{parada.parada === 'banco' ? '' : `Parada ${parada.parada}: `}</span
									>{parada.nombre}
								</strong>
								<small class={{ 'solo-lector': !loDiceEnPantalla(parada) }}>
									{parada.parada === 0 ? 'Prólogo. ' : ''}{comoVa(parada)}{#if parada === sinServicio}<span
											class="promesa">. El tranvía llegará hasta aquí en una próxima versión.</span
										>{/if}{#if estaAqui}. <b>Estás aquí</b>{/if}
								</small>
							</span>
							<span class="edificio">
								<Edificio parada={parada.parada} encendido={parada.estado === 'terminada' || estaAqui} />
							</span>
						</a>
					</li>
				{/each}
			</ol>
		</div>
		<!-- El lector de pantalla no la necesita: cada parada dice cómo está con palabras. -->
		<div class="leyenda" aria-hidden="true">
			{#if aqui !== undefined}
				<span><Disco parada={aqui} estado="abierta" actual abiertas={1} />Estás aquí</span>
			{/if}
			{#each leyenda as [estado, texto] (estado)}
				{@const ejemplo = vista.paradas.find((p) => p.estado === estado && p.parada !== aqui)}
				<span>
					<Disco parada={ejemplo?.parada ?? 0} {estado} abiertas={estado === 'terminada' ? 4 : 0} />
					{texto}{estado === 'sin_servicio'
						? ': el tranvía llegará en una próxima versión'
						: ''}
				</span>
			{/each}
			<span class="nota">Cada muesca del anillo es una caja.</span>
		</div>
	</div>
</section>

<style>
	.linea {
		container-type: inline-size;
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	a {
		display: grid;
		color: var(--texto);
		text-decoration: none;
	}
	strong {
		display: block;
	}
	small {
		display: block;
		color: var(--texto-tenue);
	}
	/* El cartel de la parada en la que se está: una chapita de latón. */
	b {
		display: inline-block;
		padding: 0 var(--esp-2);
		border-radius: var(--radio-ficha);
		background: var(--laton);
		color: var(--sobre-laton);
		white-space: nowrap;
	}
	.edificio :global(svg) {
		width: 100%;
		height: 100%;
	}

	/* --- De pie: una lista con la vía a la izquierda ------------------------------------------------------- */
	.ciudad,
	.leyenda {
		display: none;
	}
	li {
		position: relative;
		--fondo-del-disco: var(--esmalte);
	}
	/* Media vía hasta el disco y media desde él: los dos carriles o, si ya se ha recorrido, la barra de latón. */
	li::before,
	li::after {
		content: '';
		position: absolute;
		left: calc(var(--esp-2) + 1.5rem - 4px);
		width: 8px;
		border-inline: 2px solid var(--borde);
	}
	li::before {
		top: 0;
		bottom: 50%;
	}
	li::after {
		top: 50%;
		bottom: 0;
	}
	li.llega::before,
	li.sale::after {
		border: 0;
		background: linear-gradient(90deg, var(--laton-luz) 2px, var(--laton) 4px, var(--laton-sombra));
	}
	li:first-child::before,
	li:last-child::after {
		display: none;
	}
	a {
		position: relative;
		z-index: 1;
		grid-template-columns: 3rem minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-4);
		min-height: 4.75rem;
		padding: var(--esp-2);
		border-radius: var(--radio-ficha);
	}
	a:hover {
		background: color-mix(in srgb, var(--esmalte-alto) 70%, transparent);
	}
	small {
		font-size: 1rem;
		line-height: 1.4;
	}
	strong {
		line-height: 1.3;
	}
	.edificio {
		display: none;
		height: 3rem;
	}
	.apagada strong {
		font-weight: 600;
	}
	.aqui {
		--fondo-del-disco: var(--esmalte-alto);
	}
	.aqui a {
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	/* Junto al texto, el edificio, si al texto le queda sitio. */
	@container (min-width: 19rem) {
		a {
			grid-template-columns: 3rem minmax(0, 1fr) 4rem;
			hyphens: manual;
		}
		.edificio {
			display: block;
		}
	}

	/* --- Con sitio: el plano ------------------------------------------------------------------------------- */
	/* En `rem`, para que cuente también el tamaño del texto: al 200 % hace falta el doble de pantalla. */
	@container (min-width: 43rem) {
		.chapa {
			overflow: hidden;
			position: relative;
			border-radius: var(--radio-puerta);
			background: var(--esmalte-alto);
			box-shadow: var(--puerta), var(--relieve-1);
		}
		/* El marco: un canto de esmalte oscuro y su filete de pan de oro. */
		.chapa::after {
			content: '';
			position: absolute;
			inset: 7px;
			border: 1.5px solid var(--pan-de-oro);
			border-radius: calc(var(--radio-puerta) - 7px);
			box-shadow: 0 0 0 9px var(--terciopelo);
			pointer-events: none;
		}
		/* La cenefa del título, de esmalte oscuro con cualquier luz, como la de los letreros de calle. */
		h2 {
			margin: 0;
			padding: calc(var(--esp-3) + 4px) var(--esp-6) var(--esp-3);
			border-bottom: 1.5px solid var(--pan-de-oro);
			background: var(--terciopelo);
			color: var(--marfil-esfera);
		}
		.plano {
			position: relative;
			height: clamp(47rem, 65cqi, 50rem);
		}
		.ciudad {
			display: block;
		}
		.rosa {
			position: absolute;
			right: 2.2%;
			bottom: 1.6%;
			width: clamp(3.25rem, 6.4cqi, 5rem);
			fill: none;
			stroke: var(--pan-de-oro);
			stroke-width: 1.2;
		}
		.punta {
			fill: var(--esmalte-alto);
		}
		.canto {
			fill: var(--pan-de-oro);
			stroke: none;
		}
		.rosa text {
			fill: var(--texto);
			stroke: none;
			font-family: var(--fuente-titulos);
			font-size: 13px;
			font-weight: 700;
			text-anchor: middle;
		}
		li {
			position: absolute;
			left: var(--x);
			top: var(--y);
			--fondo-del-disco: var(--esmalte-alto);
			--ancho: 12.4cqi;
			--alto: clamp(2.25rem, 4.9cqi, 3.75rem);
		}
		li::before,
		li::after {
			display: none;
		}
		/* El centro del disco cae justo en la vía: encima, el edificio; debajo, el rótulo. */
		a,
		.aqui a {
			position: absolute;
			top: calc(-1.5rem - var(--alto));
			left: calc(var(--ancho) / -2);
			width: var(--ancho);
			grid-template: 'edificio' var(--alto) 'disco' 3rem 'rotulo' auto / 100%;
			align-items: start;
			justify-items: center;
			gap: 0;
			min-height: 0;
			padding: 0;
			background: none;
			box-shadow: none;
			text-align: center;
		}
		.disco {
			grid-area: disco;
		}
		.rotulo {
			grid-area: rotulo;
			margin-top: 2px;
			/* Un halo del color de la chapa: el rótulo se lee igual encima de una calle. */
			text-shadow:
				0 0 2px var(--esmalte-alto),
				0 0 3px var(--esmalte-alto),
				0 0 5px var(--esmalte-alto),
				0 0 8px var(--esmalte-alto);
		}
		.edificio {
			grid-area: edificio;
			display: block;
			height: 100%;
			margin-top: 3px;
		}
		strong {
			font-size: 1rem;
			font-stretch: 88%;
			line-height: 1.2;
			text-wrap: balance;
		}
		small {
			font-size: 0.9375rem;
			font-stretch: 88%;
			line-height: 1.25;
			text-wrap: balance;
		}
		b {
			text-shadow: none;
		}
		/* La promesa larga va en la leyenda; aquí la sigue diciendo el lector de pantalla. */
		.promesa {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
		.derecha a {
			left: -1.5rem;
			width: calc(var(--ancho) + 3rem);
			grid-template: '. edificio' var(--alto) 'disco rotulo' auto / 3rem 1fr;
			justify-items: start;
			text-align: left;
		}
		.izquierda a {
			left: auto;
			right: -1.5rem;
			width: calc(var(--ancho) + 3rem);
			grid-template: 'edificio .' var(--alto) 'rotulo disco' auto / 1fr 3rem;
			justify-items: end;
			text-align: right;
		}
		:is(.derecha, .izquierda) .rotulo {
			margin: 0.75rem 6px 0;
		}
		.banco {
			--ancho: 18cqi;
			--alto: 13.2cqi;
		}
		a:hover {
			background: none;
		}
		a:hover strong {
			text-decoration: underline;
			text-decoration-color: var(--laton);
			text-decoration-thickness: 2px;
			text-underline-offset: 3px;
		}
		.leyenda {
			display: flex;
			flex-wrap: wrap;
			align-items: center;
			gap: var(--esp-2) var(--esp-5);
			padding: var(--esp-3) var(--esp-6) calc(var(--esp-3) + 4px);
			border-top: 1.5px solid var(--pan-de-oro);
			color: var(--texto-tenue);
			font-size: 1rem;
		}
		.leyenda span {
			display: inline-flex;
			align-items: center;
			gap: var(--esp-2);
		}
		.leyenda :global(.disco) {
			width: 2rem;
			height: 2rem;
		}
	}
	/* El plano más justo: la letra, estrecha, y ninguna palabra partida. */
	@container (min-width: 43rem) and (max-width: 58rem) {
		li:not(.banco) {
			--ancho: 12.7cqi;
		}
		strong,
		small {
			font-stretch: 75%;
		}
	}
	:global(:root[data-contraste='alto']) :is(.rosa, .edificio) {
		display: none;
	}
	:global(:root[data-contraste='alto']) .chapa::after {
		display: none;
	}
</style>
