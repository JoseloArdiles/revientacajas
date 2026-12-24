<script lang="ts" module>
	/** Solo hay una abierta a la vez: al abrir otra, esta se cierra. */
	let cerrarLaOtra: (() => void) | undefined;
</script>

<script lang="ts">
	// Un término del glosario con su etiqueta de equipaje (CMP-14). Sale al pasar por encima, al llegar con Tab o al
	// tocarlo; se puede llevar el puntero encima para leerla, y Escape la cierra sin mover el foco (WCAG 1.4.13).
	//
	// La definición está siempre en la página: el lector de pantalla la dice como descripción del término. Se pinta
	// en la capa de encima del navegador (`popover`), así que ningún panel la recorta.
	import type { Snippet } from 'svelte';
	import Texto from '#lib/texto/Texto.svelte';

	interface Props {
		/** La definición, corta. Puede llevar `código` y las demás marcas del contenido. */
		definicion: string;
		/** Al pulsar el término: abrir su página en el cuaderno, por ejemplo. Sin esto, abre y cierra la etiqueta. */
		alPulsar?: () => void;
		/** El término, como se lee en la frase. */
		children: Snippet;
	}

	let { definicion, alPulsar, children }: Props = $props();

	const id = $props.id();
	/** El aire entre el término y la etiqueta, donde se ve el cordel. */
	const HILO = 14;
	const MARGEN = 8;
	/** A cuánto del borde de la etiqueta está el ojal. */
	const OJAL = 24;

	let termino: HTMLElement;
	let etiqueta: HTMLElement;
	let abierta = $state(false);
	let arriba = $state(false);
	let x = $state(0);
	let y = $state(0);
	let cordel = $state(OJAL);
	let espera: ReturnType<typeof setTimeout> | undefined;

	function colocar() {
		const t = termino.getBoundingClientRect();
		const { offsetWidth: ancho, offsetHeight: alto } = etiqueta;
		const { clientWidth, clientHeight } = document.documentElement;
		const cabeDebajo = t.bottom + HILO + alto + MARGEN <= clientHeight;
		arriba = !cabeDebajo && t.top - HILO - alto >= MARGEN;
		// El cordel sale del principio del término, y la etiqueta se corre si no cabe a la derecha.
		const nudo = t.left + Math.min(t.width / 2, OJAL);
		x = Math.max(MARGEN, Math.min(nudo - OJAL, clientWidth - ancho - MARGEN));
		y = arriba ? t.top - HILO - alto : t.bottom + HILO;
		cordel = nudo - x;
	}

	function abrir() {
		clearTimeout(espera);
		if (abierta) return;
		cerrarLaOtra?.();
		cerrarLaOtra = cerrar;
		etiqueta.showPopover();
		colocar();
		abierta = true;
	}

	function cerrar() {
		clearTimeout(espera);
		if (!abierta) return;
		etiqueta.hidePopover();
		abierta = false;
		if (cerrarLaOtra === cerrar) cerrarLaOtra = undefined;
	}

	/** Con un poco de calma: ni salen todas al cruzar el párrafo, ni se va al llevar el puntero hacia ella. */
	function dentroDe(ms: number, hacer: () => void) {
		clearTimeout(espera);
		espera = setTimeout(hacer, ms);
	}

	function salir(e: PointerEvent) {
		if (e.pointerType !== 'touch' && document.activeElement !== termino) dentroDe(200, cerrar);
	}

	$effect(() => cerrar);
</script>

<svelte:window
	onkeydowncapture={(e) => {
		if (!abierta || e.key !== 'Escape') return;
		// Que Escape no cierre además el diálogo en el que está el término.
		e.preventDefault();
		e.stopPropagation();
		cerrar();
	}}
	onpointerdowncapture={({ target }) => {
		if (target instanceof Node && !termino.contains(target) && !etiqueta.contains(target)) cerrar();
	}}
	onscrollcapture={() => abierta && colocar()}
	onresize={() => abierta && colocar()}
/>

<button
	bind:this={termino}
	type="button"
	class="termino"
	aria-describedby={id}
	onpointerenter={(e) => e.pointerType !== 'touch' && dentroDe(150, abrir)}
	onpointerleave={salir}
	onfocus={() => termino.matches(':focus-visible') && abrir()}
	onblur={cerrar}
	onclick={() => (alPulsar ? alPulsar() : abierta ? cerrar() : abrir())}>{@render children()}</button
><span
	bind:this={etiqueta}
	{id}
	class={['etiqueta', { arriba }]}
	role="tooltip"
	popover="manual"
	style:left="{x}px"
	style:top="{y}px"
	style:--cordel="{cordel}px"
	style:--hilo="{HILO}px"
	style:--ojal="{OJAL}px"
	onpointerenter={() => clearTimeout(espera)}
	onpointerleave={salir}
	><span class="cordel" aria-hidden="true"></span><span class="carton" aria-hidden="true"
	></span><span class="lazo" aria-hidden="true"></span><Texto texto={definicion} /></span
>

<style>
	.termino {
		display: inline;
		padding: 0;
		border: 0;
		border-radius: 2px;
		background: none;
		font-weight: inherit;
		line-height: inherit;
		text-align: inherit;
		text-decoration: underline dotted 2px var(--laton);
		text-underline-offset: 5px;
		cursor: help;
	}
	.termino:hover {
		color: var(--laton);
	}
	.etiqueta {
		position: fixed;
		inset: auto;
		width: max-content;
		max-width: min(21rem, calc(100vw - 16px));
		margin: 0;
		padding: var(--esp-3) var(--esp-4) var(--esp-3) calc(var(--ojal) * 2);
		border: 0;
		overflow: visible;
		background: none;
		color: var(--texto);
		font-family: var(--fuente-texto);
		font-size: 1rem;
		font-style: normal;
		font-weight: 400;
		line-height: 1.5;
		text-align: left;
		hyphens: auto;
	}
	.etiqueta:popover-open {
		animation: salir-etiqueta var(--dur-base) var(--curva-salida);
	}
	.etiqueta.arriba:popover-open {
		animation-name: subir-etiqueta;
	}
	/* El cartón, con el lado del ojal cortado en punta. */
	.carton {
		position: absolute;
		inset: 0;
		z-index: -1;
		filter: drop-shadow(0 1px 0 var(--sombra-chapa)) drop-shadow(0 8px 10px var(--sombra-caida));
	}
	.carton::before {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: 0 var(--radio-ficha) var(--radio-ficha) 0;
		background:
			radial-gradient(
				circle at var(--ojal) 50%,
				var(--tinta-esfera) 0 3px,
				var(--placa) 3.5px 6px,
				var(--placa-canto) 6.5px 7px,
				transparent 7.5px
			),
			var(--hoja);
		clip-path: polygon(16px 0, 100% 0, 100% 100%, 16px 100%, 0 calc(100% - 16px), 0 16px);
	}
	/* El cordel va del término al ojal. Si la etiqueta se ha corrido a un lado, pasa por detrás del cartón. */
	.cordel {
		position: absolute;
		z-index: -2;
		top: calc(-1 * var(--hilo) - 2px);
		left: calc(var(--cordel) - 1px);
		width: 2px;
		height: calc(var(--hilo) + 6px);
		border-radius: 1px;
		background: var(--laton);
	}
	.arriba .cordel {
		top: auto;
		bottom: calc(-1 * var(--hilo) - 2px);
	}
	.lazo {
		position: absolute;
		top: 0;
		left: calc(var(--ojal) - 1px);
		width: 2px;
		height: calc(50% - 2px);
		background: var(--laton);
	}
	.arriba .lazo {
		top: auto;
		bottom: 0;
	}
	@keyframes salir-etiqueta {
		from {
			opacity: 0;
			transform: translateY(-12px);
		}
	}
	@keyframes subir-etiqueta {
		from {
			opacity: 0;
			transform: translateY(12px);
		}
	}
	:global(:root[data-movimiento='reducido']) .etiqueta:popover-open {
		animation-name: aparecer;
	}
	@keyframes aparecer {
		from {
			opacity: 0;
		}
	}
	:global(:root[data-contraste='alto']) .carton {
		filter: drop-shadow(0 0 1px var(--texto)) drop-shadow(0 0 1px var(--texto));
	}
</style>
