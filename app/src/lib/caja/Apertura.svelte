<script lang="ts" module>
	import type { Escala, Formato, Modo } from './apertura.ts';

	/** Lo que mide el componente: lo enseña `/dev/apertura` y lo leen las pruebas. */
	export interface MedidaPreparar {
		modo: Modo;
		escala: Escala;
		formato: Formato;
		fotogramas: number;
		bytes: number;
		msDescarga: number;
		msListos: number;
	}
</script>

<script lang="ts">
	// La caja fuerte con su apertura (spike S6): capas de 3.15 de la sección de arte.
	//
	//   z0  la capa frontal sin dial (AVIF con WebP de respaldo), del modo que se ve
	//   z1  el dial en SVG, en el anclaje que calcula Blender (nítido y girable)
	//   z3  el <canvas> de la apertura, oculto hasta que se pinta el fotograma 01
	//   z4  la luz que sale de dentro: degradado radial en modo «screen»
	//
	// Al montarse (al entrar en la caja) prepara los fotogramas del modo que se ve. «Girar la
	// manivela» los pinta según el reloj; un clic, Espacio, Intro, Escape o cualquier tecla saltan
	// al final (K59). Con movimiento «Reducidas», fundido de 200 ms al estado abierto; con
	// «Mínimas», el estado abierto sin más (5.7.5). El lienzo y el dial son decorativos
	// (`aria-hidden`): lo que pasa se anuncia una sola vez en texto.
	import { onDestroy, tick, untrack } from 'svelte';
	import {
		cargarManifiesto,
		elegirEscala,
		liberar,
		pintar,
		preparar,
		reproducir,
		type Manifiesto,
		type Reproduccion
	} from './apertura.ts';
	import dialSvg from './dial.svg?raw';

	interface Props {
		modo: Modo;
		movimiento: 'completo' | 'reducido' | 'ninguno';
		/** «corta»: los fotogramas 1 a 5 (cajas normales); «completa»: los 24. */
		version?: 'completa' | 'corta';
		escala?: Escala | 'auto';
		formato?: Formato | 'auto';
		/** Enseña el fotograma 01 (con el dial 3D) en lugar de la capa y el dial SVG, para compararlos. */
		compararDial?: boolean;
		base?: string;
		/**
		 * La manda otra pantalla: no enseña botones ni dice nada, y se abre al ponerla a `true`. Quien la
		 * usa se ocupa de «Girar la manivela», de «Saltar la animación» y del anuncio.
		 */
		abriendo?: boolean;
		alPreparar?: (m: MedidaPreparar) => void;
		alReproducir?: (r: Reproduccion) => void;
	}

	let {
		modo,
		movimiento,
		version = 'completa',
		escala = 'auto',
		formato = 'auto',
		compararDial = false,
		base = '/arte/caja-fuerte',
		abriendo,
		alPreparar,
		alReproducir
	}: Props = $props();

	const FRONTAL = 'comun_caja-fuerte-frontal';
	const APERTURA = 'comun_caja-fuerte-apertura';
	const FOTOGRAMAS_CORTA = 5;

	type Estado = 'cargando' | 'lista' | 'abriendo' | 'abierta' | 'error';
	let estado = $state<Estado>('cargando');
	let error = $state('');
	let anuncio = $state('');
	let manifiesto = $state<Manifiesto | null>(null);
	let mapas: ImageBitmap[] = [];
	let lienzo = $state<HTMLCanvasElement>();
	let botonSaltar = $state<HTMLButtonElement>();
	let botonGirar = $state<HTMLButtonElement>();
	let botonCerrar = $state<HTMLButtonElement>();
	/** El lienzo tapa la capa y el dial (fotograma pintado). */
	let lienzoVisible = $state(false);
	/** Fundido de «Reducidas»: el lienzo entra con opacidad. */
	let fundiendo = $state(false);
	let luzEncendida = $state(false);
	let saltarAhora: (() => void) | null = null;

	const escalaUsada = $derived<Escala>(escala === 'auto' ? elegirEscala() : escala);
	const frontal = $derived(manifiesto?.recursos[FRONTAL]);
	const apertura = $derived(manifiesto?.recursos[APERTURA]);
	const hasta = $derived(version === 'corta' ? FOTOGRAMAS_CORTA : (apertura?.fotogramas ?? 24));
	const tam = $derived(apertura?.[escalaUsada === '2x' ? 'tam_2x' : 'tam_1x'] ?? [480, 600]);

	// Dónde va el dial: el anclaje está en píxeles de la imagen a 2x. El radio del anillo fijo del
	// SVG mide 95 unidades de las 200 de ancho, así que el SVG entero mide r × 200 / 95.
	const dial = $derived.by(() => {
		const a = frontal?.anclajes?.dial;
		const [w, h] = frontal?.anclajes_base ?? [960, 1200];
		if (!a?.r) return null;
		const lado = (a.r * 200) / 95;
		return {
			izquierda: ((a.x - lado / 2) / w) * 100,
			arriba: ((a.y - lado / 2) / h) * 100,
			ancho: (lado / w) * 100
		};
	});

	function archivo(recurso: string, m: Modo, e: Escala, f: Formato) {
		const a = manifiesto?.recursos[recurso]?.modos[m][e][f].archivos[0];
		return a ? `${base}/${a}` : '';
	}

	// 1. El manifiesto (otra vez solo si cambia la carpeta).
	const control = new AbortController();
	$effect(() => {
		cargarManifiesto(base, control.signal).then(
			(m) => (manifiesto = m),
			(e) => {
				if (!control.signal.aborted) {
					error = String(e);
					estado = 'error';
				}
			}
		);
	});
	onDestroy(() => {
		control.abort();
		vez++;
		saltarAhora?.();
		quitarEscuchas();
		liberar(mapas);
	});

	// 2. Preparar los fotogramas al entrar y cada vez que cambia el modo, la escala, el formato o
	//    la versión. Lo de antes se libera.
	let vez = 0;
	async function prepararTodo() {
		const recurso = apertura;
		if (!recurso) return;
		const mia = ++vez;
		saltarAhora?.();
		saltarAhora = null;
		quitarEscuchas();
		liberar(mapas);
		estado = 'cargando';
		lienzoVisible = false;
		luzEncendida = false;
		anuncio = '';
		try {
			const p = await preparar(base, recurso, modo, escalaUsada, formato, hasta, control.signal);
			if (mia !== vez) return liberar(p.mapas);
			mapas = p.mapas;
			// Calentar el lienzo: el primer dibujo crea el contexto y sube la imagen a la tarjeta
			// gráfica. Sin esto, Chromium se quedaba más de un segundo parado en el primer fotograma.
			if (lienzo && mapas[0]) pintar(lienzo, mapas[0]);
			estado = 'lista';
			alPreparar?.({
				modo,
				escala: escalaUsada,
				formato: p.formato,
				fotogramas: p.mapas.length,
				bytes: p.bytes,
				msDescarga: p.msDescarga,
				msListos: p.msListos
			});
			precargarOtroModo();
		} catch (e) {
			if (mia !== vez || control.signal.aborted) return;
			error = String(e);
			estado = 'error';
		}
	}
	$effect(() => {
		void [apertura, modo, escalaUsada, formato, hasta];
		prepararTodo();
	});

	// Comparar el dial: el fotograma 01 encima, o la capa y el SVG.
	$effect(() => {
		if (estado !== 'lista') return;
		if (compararDial) mostrarFotograma(0);
		else lienzoVisible = false;
	});

	const mandada = $derived(abriendo !== undefined);
	$effect(() => {
		if (abriendo && estado === 'lista') untrack(girar);
	});

	function mostrarFotograma(i: number) {
		if (!lienzo || !mapas[i]) return;
		pintar(lienzo, mapas[i]);
		lienzoVisible = true;
	}

	/** En reposo, la capa frontal del otro modo, para que el cambio de modo no espere (5.9). */
	function precargarOtroModo() {
		const otro: Modo = modo === 'noche' ? 'dia' : 'noche';
		const url = archivo(FRONTAL, otro, escalaUsada, 'avif');
		if (!url) return;
		const ric = (globalThis as { requestIdleCallback?: (f: () => void) => number }).requestIdleCallback;
		const tarea = () => void fetch(url, { priority: 'low' } as RequestInit).catch(() => {});
		if (ric) ric(tarea);
		else setTimeout(tarea, 500);
	}

	// 3. «Girar la manivela».
	async function girar() {
		if (estado !== 'lista' || !lienzo || !apertura) return;
		const fps = apertura.fps ?? 30;
		const ultimo = Math.min(hasta, mapas.length) - 1;
		if (movimiento !== 'completo') {
			// Reducidas: fundido de 200 ms al estado abierto y la luz cálida al instante.
			// Mínimas: el estado abierto sin más.
			pintar(lienzo, mapas[ultimo]!);
			fundiendo = movimiento === 'reducido';
			lienzoVisible = true;
			luzEncendida = true;
			terminar({
				pintados: [ultimo],
				saltados: 0,
				peorHuecoMs: 0,
				huecosMs: [],
				duracionMs: 0,
				esperadoMs: 0,
				saltada: false
			});
			return;
		}
		estado = 'abriendo';
		fundiendo = false;
		lienzoVisible = true;
		const r = reproducir(lienzo, mapas, fps, {
			hasta,
			alPintar: (i) => {
				// La luz empieza a salir cuando la puerta se despega del marco.
				if (i >= 2) luzEncendida = true;
			}
		});
		saltarAhora = r.saltar;
		const mia = vez;
		await tick();
		botonSaltar?.focus(); // P13: el foco pasa a «Saltar la animación»
		// Escuchar el salto después de este clic, para que no salte nada más empezar. Se escucha
		// `click` y no `pointerdown`: si no, el botón que aparece debajo del puntero al terminar
		// («Volver a cerrar») recibiría el clic de después.
		setTimeout(() => {
			if (estado === 'abriendo' && mia === vez && !mandada) {
				addEventListener('keydown', alSaltar, true);
				addEventListener('click', alSaltar, true);
			}
		});
		const resultado = await r.terminada;
		// Si mientras tanto se ha vuelto a preparar (cambio de modo), lo de antes ya está liberado.
		if (mia === vez) terminar(resultado);
	}

	function quitarEscuchas() {
		removeEventListener('keydown', alSaltar, true);
		removeEventListener('click', alSaltar, true);
	}

	function alSaltar(e: Event) {
		if (e instanceof KeyboardEvent && ['Shift', 'Control', 'Alt', 'Meta', 'Tab'].includes(e.key)) return;
		e.preventDefault();
		saltarAhora?.();
	}

	async function terminar(r: Reproduccion) {
		quitarEscuchas();
		saltarAhora = null;
		luzEncendida = true;
		estado = 'abierta';
		anuncio = 'Caja abierta.';
		alReproducir?.(r);
		// La memoria se libera al terminar: el lienzo se queda con el último fotograma.
		liberar(mapas);
		await tick();
		if (botonSaltar === document.activeElement || document.activeElement === document.body) {
			botonCerrar?.focus();
		}
	}

	async function cerrar() {
		await prepararTodo();
		await tick();
		botonGirar?.focus();
	}
</script>

<div class="apertura modo-{modo}">
	<div
		class="caja"
		role="img"
		aria-label={estado === 'abierta' ? 'La caja fuerte de Ferrán y Cía., abierta' : 'La caja fuerte de Ferrán y Cía., cerrada'}
		data-estado={estado}
		style:aspect-ratio="{tam[0]} / {tam[1]}"
		class:abierta={estado === 'abierta' || estado === 'abriendo'}
	>
		{#if frontal}
			<picture>
				<source
					type="image/avif"
					srcset="{archivo(FRONTAL, modo, '1x', 'avif')} 1x, {archivo(FRONTAL, modo, '2x', 'avif')} 2x"
				/>
				<img
					class="capa"
					src={archivo(FRONTAL, modo, '1x', 'webp')}
					srcset="{archivo(FRONTAL, modo, '1x', 'webp')} 1x, {archivo(FRONTAL, modo, '2x', 'webp')} 2x"
					width={frontal.tam_1x[0]}
					height={frontal.tam_1x[1]}
					alt=""
				/>
			</picture>
		{/if}
		{#if dial}
			<div
				class="dial-capa"
				aria-hidden="true"
				style:left="{dial.izquierda}%"
				style:top="{dial.arriba}%"
				style:width="{dial.ancho}%"
			>
				<!-- El SVG sale de arte/scripts/generar_svg.py: archivo propio, sin datos del jugador. -->
				{@html dialSvg}
			</div>
		{/if}
		<canvas
			bind:this={lienzo}
			class="lienzo"
			class:visible={lienzoVisible}
			class:fundido={fundiendo}
			width={tam[0]}
			height={tam[1]}
			aria-hidden="true"
		></canvas>
		<div class="luz" class:encendida={luzEncendida} aria-hidden="true"></div>
	</div>

	{#if !mandada}
		<div class="mandos">
			{#if estado === 'abriendo'}
				<button bind:this={botonSaltar} type="button" class="boton boton--secundario" onclick={() => saltarAhora?.()}
					>Saltar la animación</button
				>
			{:else if estado === 'abierta'}
				<button bind:this={botonCerrar} type="button" class="boton boton--secundario" onclick={cerrar}
					>Volver a cerrar</button
				>
			{:else}
				<button
					bind:this={botonGirar}
					type="button"
					class="boton boton--principal"
					disabled={estado !== 'lista'}
					onclick={girar}>Girar la manivela</button
				>
			{/if}
		</div>
		<p class="estado" role="status">{estado === 'error' ? `No se ha podido preparar la apertura: ${error}` : anuncio}</p>
	{/if}
</div>

<style>
	.apertura {
		display: grid;
		gap: var(--esp-4);
		justify-items: center;
	}
	.caja {
		position: relative;
		width: min(480px, 100%);
		isolation: isolate;
	}
	.capa {
		display: block;
		width: 100%;
		height: auto;
	}
	.dial-capa {
		position: absolute;
		z-index: 1;
		aspect-ratio: 1;
	}
	.dial-capa :global(svg) {
		display: block;
		width: 100%;
		height: 100%;
		overflow: visible;
	}
	/* El dial lleva colores de material (no cambian con el modo) y un tinte de luz por modo para
	   casar con el latón del render: de noche, bajo el sodio, el latón tira a ámbar (5.9). */
	.dial-capa :global(.dial) {
		--dial-laton: #e2bc5e;
		--dial-esfera: var(--marfil-esfera);
		--dial-tinta: var(--tinta-esfera);
		--dial-granate: #7a1f2b;
		--dial-luz: #fff6d6;
		--dial-laton-sombra: #8a6a1e;
		--dial-sombra: rgb(19 40 31 / 0.28);
	}
	.modo-noche .dial-capa :global(.dial) {
		--dial-laton: #d9a24a;
		--dial-esfera: #efe0bf;
		--dial-luz: #ffe1a0;
		--dial-laton-sombra: #6e4a12;
		--dial-sombra: rgb(4 16 13 / 0.55);
	}
	.dial-capa :global(.dial-esfera) {
		fill: var(--dial-esfera);
	}
	.dial-capa :global(.dial-tinta) {
		fill: var(--dial-tinta);
	}
	.dial-capa :global(.dial-trazo) {
		stroke: var(--dial-tinta);
	}
	.dial-capa :global(.dial-granate) {
		fill: var(--dial-granate);
	}
	.dial-capa :global(.dial-sombra) {
		fill: var(--dial-sombra);
		fill-opacity: 1;
	}
	.dial-capa :global(.dial-luz) {
		stop-color: var(--dial-luz);
	}
	.dial-capa :global(.dial-laton) {
		stop-color: var(--dial-laton);
	}
	.dial-capa :global(.dial-laton-sombra) {
		stop-color: var(--dial-laton-sombra);
	}
	.lienzo {
		position: absolute;
		inset: 0;
		z-index: 3;
		width: 100%;
		height: 100%;
		visibility: hidden;
	}
	.lienzo.visible {
		visibility: visible;
	}
	/* «Reducidas»: el estado abierto entra con un fundido de 200 ms (--dur-base). */
	.lienzo.fundido.visible {
		animation: entrar var(--dur-base) var(--curva-salida) both;
	}
	@keyframes entrar {
		from {
			opacity: 0;
		}
	}
	/* La luz de dentro: un único fundido hacia más cálido, sin vuelta atrás (nada parpadea). */
	.luz {
		position: absolute;
		inset: -12%;
		z-index: 4;
		pointer-events: none;
		mix-blend-mode: screen;
		opacity: 0;
		/* Capa propia desde el principio: si no, el navegador la pinta por primera vez justo cuando
		   empieza a encenderse, en mitad de la apertura, y se pierde un fotograma (medido en Chromium). */
		will-change: opacity;
		background: radial-gradient(
			ellipse 46% 40% at 55% 42%,
			color-mix(in srgb, var(--luz-sodio) 38%, transparent),
			transparent 70%
		);
	}
	.modo-dia .luz {
		/* De día, la luz de una ventana: más neutra. */
		background: radial-gradient(ellipse 46% 40% at 55% 42%, rgb(255 248 228 / 0.3), transparent 70%);
	}
	.luz.encendida {
		opacity: 1;
		transition: opacity 600ms var(--curva-salida);
	}
	:global(:root[data-movimiento='reducido']) .luz.encendida,
	:global(:root[data-movimiento='ninguno']) .luz.encendida {
		transition: none;
	}
	.mandos {
		min-height: var(--zona-pulsable);
	}
	.estado {
		min-height: 1.5em;
		margin: 0;
	}
</style>
