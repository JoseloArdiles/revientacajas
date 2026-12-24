<script lang="ts">
	// El dial de la caja (CMP-01): bisel de latón con su anillo esmaltado, esfera de marfil y un mando con aguja
	// «cabeza de gallo» que apunta a la opción elegida. El control de verdad es el grupo de opciones; esto es su eco, así que el lector
	// de pantalla y la tecla Tab se lo saltan. Con el ratón o el dedo se puede tocar una marca o girar el mando.
	//
	// Solo giran las marcas, los números y el mando. La luz está quieta: el brillo del bisel, el del pomo y la
	// sombra de la aguja caen siempre hacia el mismo lado.
	import '#lib/caja/materiales.css';
	import { esmalteDe, puesto } from '#lib/coleccion/puesto.svelte.ts';
	import {
		angulos,
		anguloDe,
		caminoCorto,
		DE_CIFRAS,
		dientes,
		luzDeLaAguja,
		masCercana,
		polar
	} from './dial.ts';
	import type { DialDelReto } from './tipos.ts';

	interface Props {
		dial: DialDelReto;
		/** Después de probar: si la elegida era buena. */
		resultado?: 'bien' | 'mal';
		alElegir?: (posicion: number) => void;
		/** El esmalte del anillo. Sin decirlo, el que se lleva puesto; en el mercado, el que se prueba. */
		esmalte?: string;
		/** De su color, aunque los ajustes de accesibilidad pidan otro: así se ve qué se compra. */
		talCual?: boolean;
	}

	let { dial, resultado, alElegir, esmalte, talCual }: Props = $props();

	const id = $props.id();
	const lugares = $derived(
		dial.cifras ? DE_CIFRAS : angulos(dial.posiciones, dial.deCompila)
	);
	const enSector = (desde: number, hasta: number) =>
		dial.elegida !== undefined && dial.elegida >= desde && dial.elegida < hasta;
	const sectores = $derived(
		dial.deCompila === undefined
			? []
			: [
					{ texto: 'compila', desde: -88, hasta: -2, elegido: enSector(0, dial.deCompila) },
					{
						texto: 'no compila',
						desde: 2,
						hasta: 88,
						elegido: enSector(dial.deCompila, dial.posiciones)
					}
				]
	);
	const pintura = $derived(esmalteDe(esmalte ?? puesto.esmalte, talCual));
	const ESFERA = 91;
	/** El borde del dibujo: los rótulos de los sectores van por fuera del bisel. */
	const borde = $derived(sectores.length > 0 ? 158 : 128);

	// En reposo, la aguja mira abajo: lejos de cualquier respuesta. Se guarda el ángulo sin recortar a 360
	// para girar siempre por el camino corto.
	let angulo = 180;
	const giro = $derived.by(() => {
		const antes = angulo;
		const cual = dial.elegida === undefined ? 180 : (lugares[dial.elegida] ?? 180);
		angulo = caminoCorto(antes, cual);
		const recorrido = Math.abs(angulo - antes);
		return { angulo, pasos: dientes(recorrido), saltos: Math.max(1, Math.round(recorrido / 45)) };
	});
	const luz = $derived(luzDeLaAguja(giro.angulo));

	const arco = (radio: number, desde: number, hasta: number) => {
		const [x1, y1] = polar(radio, desde);
		const [x2, y2] = polar(radio, hasta);
		return `M${x1} ${y1}A${radio} ${radio} 0 0 1 ${x2} ${y2}`;
	};
	// Las 100 marcas de la esfera: largas cada 10 y medianas cada 5.
	const marcas = (cuales: (i: number) => boolean, largo: number) =>
		Array.from({ length: 100 }, (_, i) => i)
			.filter(cuales)
			.map((i) => `M${polar(88, i * 3.6).join(' ')}L${polar(88 - largo, i * 3.6).join(' ')}`)
			.join('');
	const LARGAS = marcas((i) => i % 10 === 0, 14);
	const MEDIANAS = marcas((i) => i % 5 === 0 && i % 10 !== 0, 10);
	const CORTAS = marcas((i) => i % 5 !== 0, 6);
	const NUMEROS = Array.from({ length: 10 }, (_, i) => {
		const [x, y] = polar(62, i * 36);
		return { x, y, giro: `rotate(${i * 36} ${x} ${y})`, texto: i * 10 };
	});
	/** Los tornillos del bisel, donde nunca va ninguna opción. */
	const TORNILLOS = [112, 146, 214, 248];

	// --- Girar el mando con el ratón o con el dedo ------------------------------------------------------

	let dibujo: SVGSVGElement;
	let girando = $state(false);

	function agarrar(e: PointerEvent) {
		if (!alElegir || e.button !== 0) return;
		girando = true;
		(e.currentTarget as Element).setPointerCapture(e.pointerId);
	}

	function arrastrar(e: PointerEvent) {
		if (!girando) return;
		const { left, top, width, height } = dibujo.getBoundingClientRect();
		const x = e.clientX - left - width / 2;
		const y = e.clientY - top - height / 2;
		// Encima del pomo, un temblor de la mano lo mandaría a cualquier sitio.
		if (Math.hypot(x, y) < width * 0.08) return;
		const cual = masCercana(lugares, anguloDe(x, y));
		if (cual !== dial.elegida) alElegir?.(cual);
	}
</script>

<div
	class="dial"
	class:girando
	style:--borde-del-dibujo={borde}
	aria-hidden="true"
	data-testid="dial"
	data-elegida={dial.elegida}
>
	<div class="bisel"></div>
	<div class="anillo" style:background-color={pintura.color} style:--encima={pintura.encima ?? 'none'}></div>
	<svg bind:this={dibujo} viewBox="{-borde} {-borde} {borde * 2} {borde * 2}" focusable="false">
		<defs>
			<radialGradient id="{id}-esfera" cy=".54" r=".52">
				<stop offset=".72" stop-color="#000" stop-opacity="0" />
				<stop offset=".93" stop-color="#000" stop-opacity=".1" />
				<stop offset="1" stop-color="#000" stop-opacity=".34" />
			</radialGradient>
			<radialGradient id="{id}-pomo" cx=".34" cy=".28" r=".85">
				<stop offset="0" stop-color="#fff" stop-opacity=".75" />
				<stop offset=".3" stop-color="#fff" stop-opacity=".12" />
				<stop offset=".62" stop-color="#000" stop-opacity=".04" />
				<stop offset="1" stop-color="#000" stop-opacity=".42" />
			</radialGradient>
			<linearGradient id="{id}-cristal" x1="0" y1="0" x2="1" y2="1">
				<stop offset="0" stop-color="#fff" stop-opacity=".5" />
				<stop offset=".42" stop-color="#fff" stop-opacity="0" />
			</linearGradient>
		</defs>

		{#each sectores as { texto, desde, hasta, elegido } (texto)}
			<path id="{id}-{desde}" d={arco(140, desde, hasta)} fill="none" />
			<g class:elegido>
				<path class="raya" d={arco(131, desde + 3, hasta - 3)} />
				<text class="sector"><textPath href="#{id}-{desde}" startOffset="50%">{texto}</textPath></text>
			</g>
		{/each}

		<!-- El labio de latón entre el esmalte y la esfera. -->
		<circle class="labio" r="94.5" /><circle class="canto-del-labio" r="97.4" />

		{#each TORNILLOS as donde (donde)}
			{@const [x, y] = polar(109, donde)}
			<g class="tornillo" transform="translate({x} {y}) rotate({donde * 2.3})">
				<circle r="4.2" /><path d="M-3 0H3" />
			</g>
		{/each}

		<circle r={ESFERA} fill="var(--marfil-esfera)" />
		<g
			style:--giro="{giro.angulo}deg"
			style:--saltos={giro.saltos}
			style:--trinquete="steps({giro.pasos}, end)"
		>
			<g class="giro">
				<g stroke="var(--tinta-esfera)">
					<path d={CORTAS} stroke-width="1.1" />
					<path d={MEDIANAS} stroke-width="1.7" />
					<path d={LARGAS} stroke-width="2.6" />
				</g>
				{#each NUMEROS as n (n.texto)}
					<text class="numero" x={n.x} y={n.y} transform={n.giro}>{n.texto}</text>
				{/each}
			</g>
			<circle r={ESFERA} fill="url(#{id}-esfera)" />
			<!-- La sombra se aparta siempre hacia abajo a la derecha, mire adonde mire la aguja. -->
			<g transform="translate(4 7)">
				<path class="giro sombra" d="M0-90 13-29A32 32 0 1 1-13-29Z" />
			</g>
			<g class="giro aguja">
				<path class="cuerpo" d="M0-90 13-29A32 32 0 1 1-13-29Z" />
				<g class="cara" style:--luz={luz.izquierda}>
					<path class="claro" d="M0-88V-24L-12.4-28.4Z" /><path class="oscuro" d="M0-88V-24L-12.4-28.4Z" />
				</g>
				<g class="cara" style:--luz={luz.derecha}>
					<path class="claro" d="M0-88V-24L12.4-28.4Z" /><path class="oscuro" d="M0-88V-24L12.4-28.4Z" />
				</g>
				<circle class="moleteado" r="24.5" />
			</g>
			<g class="pomo">
				<circle r="21" fill="var(--metal)" />
				<circle r="21" fill="url(#{id}-pomo)" />
				<circle r="12" fill="none" stroke="#000" stroke-opacity=".16" stroke-width="1.2" />
				<circle r="21" fill="none" stroke="var(--metal-sombra)" stroke-width="1.2" />
			</g>
		</g>
		<!-- El cristal: un brillo quieto por encima de todo. -->
		<path class="cristal" d="M-88 0A88 88 0 0 1 0-88C-30-70-62-44-88 0Z" fill="url(#{id}-cristal)" />

		<!-- El teclado y el lector de pantalla tienen las mismas opciones en el grupo de al lado. -->
		{#if alElegir}
			<!-- svelte-ignore a11y_no_static_element_interactions -->
			<circle
				class="mango"
				r="36"
				onpointerdown={agarrar}
				onpointermove={arrastrar}
				onpointerup={() => (girando = false)}
				onpointercancel={() => (girando = false)}
			/>
		{/if}
		{#each lugares as lugar, i (i)}
			{@const [x, y] = polar(109, lugar)}
			<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
			<g
				class={['marca', i === dial.elegida && 'elegida']}
				class:pulsable={!!alElegir}
				transform="translate({x} {y})"
				onclick={() => alElegir?.(i)}
			>
				{#if alElegir}<circle r="21" fill="transparent" />{/if}
				{#if i === dial.elegida}<circle class="aro" r="17" />{/if}
				<circle class="chapa" r="14" />
				<text y="6">{dial.cifras ? i : i + 1}</text>
			</g>
		{/each}

		{#if resultado}
			<!-- El piloto: un círculo con ✓ o un octógono con ✕. -->
			<g class="piloto {resultado}" transform="translate(0 109)">
				<circle class="casquillo" r="17" />
				{#if resultado === 'bien'}
					<circle class="lampara" r="13" /><path d="M-5.5.5-1.5 4.5 6-4" />
				{:else}
					<path class="lampara" d="M-5.4-13H5.4L13-5.4V5.4L5.4 13H-5.4L-13 5.4V-5.4Z" />
					<path d="M-4.6-4.6 4.6 4.6M4.6-4.6-4.6 4.6" />
				{/if}
			</g>
		{/if}
	</svg>
</div>

<style>
	.dial {
		position: relative;
		aspect-ratio: 1;
	}
	svg {
		position: absolute;
		inset: 0;
		display: block;
		width: 100%;
		height: 100%;
		overflow: visible;
		user-select: none;
	}
	/* El latón torneado: los brillos salen del centro, como en una tapa cepillada en redondo. Va fuera del SVG,
	   que no sabe hacer un degradado cónico. */
	.bisel {
		position: absolute;
		inset: calc(50% - 50% * 126 / var(--borde-del-dibujo));
		border-radius: 50%;
		background:
			radial-gradient(
				closest-side,
				transparent 71.5%,
				rgb(0 0 0 / 0.5) 72.5%,
				rgb(0 0 0 / 0.16) 75%,
				transparent 78%,
				transparent 93%,
				rgb(255 255 255 / 0.4) 95.5%,
				transparent 98%
			),
			conic-gradient(
				from -45deg,
				var(--metal-luz),
				var(--metal) 7%,
				var(--metal-medio) 17%,
				var(--metal) 25%,
				var(--metal-claro) 31%,
				var(--metal-medio) 40%,
				color-mix(in oklab, var(--metal-medio), var(--metal-sombra) 55%) 50%,
				var(--metal-medio) 58%,
				var(--metal-claro) 68%,
				var(--metal) 75%,
				var(--metal-medio) 84%,
				var(--metal) 93%,
				var(--metal-luz)
			);
		box-shadow:
			inset 0 0 0 1px var(--metal-sombra),
			0 3px 0 var(--metal-sombra),
			0 5px 0 var(--sombra-chapa),
			0 18px 22px -10px var(--sombra-puerta);
	}
	/* El anillo esmaltado (plan 3.11.1): lo único del dial que cambia de color. Está hundido en el latón, y la luz
	   le da siempre desde el mismo lado. Encima no hay nada que leer: los números van en sus chapas. */
	.anillo {
		position: absolute;
		inset: calc(50% - 50% * 120 / var(--borde-del-dibujo));
		border-radius: 50%;
		background:
			conic-gradient(
				from -45deg,
				rgb(255 255 255 / 0.5),
				rgb(255 255 255 / 0.06) 9%,
				rgb(0 0 0 / 0.16) 30%,
				rgb(255 255 255 / 0.08) 42%,
				rgb(255 255 255 / 0.2) 50%,
				rgb(0 0 0 / 0.12) 60%,
				rgb(0 0 0 / 0.16) 80%,
				rgb(255 255 255 / 0.06) 92%,
				rgb(255 255 255 / 0.5)
			),
			var(--encima);
		box-shadow:
			inset 0 0 0 1px rgb(0 0 0 / 0.5),
			inset 0 2px 4px rgb(0 0 0 / 0.42);
		/* Al abrir una partida, el que se lleva puesto se sabe un momento después. */
		transition: background-color var(--dur-tema);
	}
	.labio {
		fill: none;
		stroke: var(--metal);
		stroke-width: 6;
	}
	.canto-del-labio {
		fill: none;
		stroke: var(--metal-luz);
		stroke-opacity: 0.8;
		stroke-width: 0.8;
	}
	.giro {
		transform: rotate(var(--giro));
		transition: transform calc(var(--dur-salto-dial) * var(--saltos)) var(--trinquete);
	}
	text {
		text-anchor: middle;
	}
	.numero {
		fill: var(--tinta-esfera);
		font: 700 15px var(--fuente-titulos);
		dominant-baseline: central;
	}
	/* Bronce y no latón: una aguja de latón no se distinguiría bien sobre el marfil (1,48:1). */
	.cuerpo {
		fill: var(--bronce);
		stroke: var(--metal);
		stroke-width: 2.5;
		stroke-linejoin: round;
		paint-order: stroke;
	}
	.sombra {
		fill: rgb(0 0 0 / 0.26);
	}
	/* Las dos caras de la aguja, a un lado y otro del lomo: brilla la que mira a la lámpara. */
	.claro,
	.oscuro {
		transition: opacity calc(var(--dur-salto-dial) * var(--saltos)) linear;
	}
	.claro {
		fill: rgb(255 255 255 / 0.42);
		opacity: max(0, var(--luz));
	}
	.oscuro {
		fill: rgb(0 0 0 / 0.36);
		opacity: max(0, -1 * var(--luz));
	}
	.moleteado {
		fill: none;
		stroke: var(--metal);
		stroke-width: 6;
		stroke-dasharray: 2.4 1.45;
	}
	.cristal {
		pointer-events: none;
	}
	.tornillo circle {
		fill: var(--metal-medio);
		stroke: var(--metal-sombra);
	}
	.tornillo path {
		stroke: var(--metal-sombra);
		stroke-width: 1.4;
	}
	.mango {
		fill: transparent;
		cursor: grab;
		/* Solo aquí el dedo gira el mando; en el resto del dial sigue moviendo la página. */
		touch-action: none;
	}
	.girando .mango {
		cursor: grabbing;
	}
	.chapa {
		fill: var(--marfil-esfera);
		stroke: var(--metal-sombra);
		stroke-width: 1.8;
	}
	.marca text {
		fill: var(--tinta-esfera);
		font: 700 17px var(--fuente-texto);
	}
	.pulsable {
		cursor: pointer;
	}
	.pulsable:hover .chapa {
		stroke-width: 3;
	}
	/* La elegida se hunde en tinta y le sale un segundo aro: se ve sin distinguir el color. */
	.elegida .chapa {
		fill: var(--tinta-esfera);
		stroke: none;
	}
	.aro {
		fill: var(--marfil-esfera);
		stroke: var(--tinta-esfera);
		stroke-width: 1.5;
	}
	.elegida text {
		fill: var(--metal-claro);
	}
	.piloto path {
		fill: none;
		stroke-width: 3;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.casquillo {
		fill: var(--metal-sombra);
		stroke: var(--metal-claro);
	}
	.bien .lampara {
		fill: var(--exito);
	}
	.bien path {
		stroke: var(--exito-fondo);
	}
	.mal .lampara {
		fill: var(--error);
	}
	.mal path:not(.lampara) {
		stroke: var(--error-fondo);
	}
	.sector {
		fill: var(--texto-tenue);
		font: 600 18px var(--fuente-texto);
	}
	.raya {
		fill: none;
		stroke: var(--borde);
		stroke-width: 2;
		stroke-linecap: round;
	}
	.elegido .sector {
		fill: var(--texto);
		font-weight: 700;
	}
	.elegido .raya {
		stroke: var(--laton);
		stroke-width: 5;
	}
	:global(:root[data-contraste='alto']) .bisel {
		background: var(--metal);
		box-shadow: 0 0 0 2px var(--texto);
	}
	:global(:root[data-contraste='alto']) .anillo {
		background: none;
		box-shadow: none;
	}
	:global(:root[data-contraste='alto']) .cristal {
		display: none;
	}
</style>
