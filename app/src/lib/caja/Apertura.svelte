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

	/** Lo que se gana al abrirla. Solo sale en la versión completa. */
	export interface Botin {
		monedas: number;
		/** El pestillo del Banco Central que se retira al terminar un distrito. */
		pestillo?: { parada: number; dorado: boolean };
		/** Los nombres de las insignias nuevas. */
		insignias?: string[];
	}

	/** Un pestillo de la cámara: lo que lleva grabado y el distrito que lo retiró. */
	export interface Grabado {
		texto: string;
		distrito: string;
	}
</script>

<script lang="ts">
	// Una caja y su apertura (P13, plan 4.7.5 y 5.7.4). Las capas, de abajo arriba:
	//
	//   z0  la caja cerrada: la capa frontal sin dial (AVIF, con WebP de respaldo), del modo que se ve
	//   z1  el dial en SVG, en el anclaje que calcula Blender (nítido y girable)
	//   z2  los pestillos que asoman por la junta de la puerta
	//   z3  el <canvas> de la apertura, oculto hasta que se pinta el fotograma 01
	//   z4  la luz que sale de dentro: un degradado radial en modo «screen»
	//   z5  el sello del Escribano
	//
	// Si en mitad de una partida no se pueden traer los fotogramas, en su lugar va `CajaDibujada`, que trae la puerta con
	// su dial. Debajo de la caja está la cartela: las ruedas con su cerca, lo que abrió cada pestillo y el botín.
	//
	// La cámara del Banco Central es la puerta redonda de la portada. En su cartela están los quince pestillos con lo
	// que llevan grabado, y cada placa se vuelve de latón cuando se retira el suyo.
	//
	// Al montarse (al entrar en la caja) prepara los fotogramas del modo que se ve. «Girar la manivela» sigue la
	// partitura de `apertura.ts`; un clic, Espacio, Intro, Escape o cualquier tecla saltan al final (K59). Con
	// movimiento «Reducidas», fundido de 200 ms al estado abierto; con «Mínimas», el estado abierto sin más
	// (5.7.5). Todo lo que se mueve es decorativo (`aria-hidden`): lo que pasa se anuncia una sola vez en texto.
	import { onDestroy, tick, untrack } from 'svelte';
	import { cubicOut } from 'svelte/easing';
	import { Tween } from 'svelte/motion';
	import { esmalteDe, puesto } from '#lib/coleccion/puesto.svelte.ts';
	import Fileteado from '#lib/interfaz/Fileteado.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Sello from '#lib/interfaz/Sello.svelte';
	import PuertaCamara from '#lib/plano/PuertaCamara.svelte';
	import * as textos from '#lib/textos.ts';
	import { esmaltar } from './anillo.ts';
	import {
		cargarManifiesto,
		COMPASES,
		elegirEscala,
		liberar,
		NOMBRES_DE_CAJA,
		partituraDe,
		pintar,
		preparar,
		RENDERS,
		reproducir,
		saltaCon,
		seguirPartitura,
		type Compas,
		type Manifiesto,
		type Reproduccion,
		type TipoDeCaja,
		type Version
	} from './apertura.ts';
	import CajaDibujada, { MEDIDAS } from './CajaDibujada.svelte';
	import dialSvg from './dial.svg?raw';
	import './materiales.css';
	import Mecanismo from './Mecanismo.svelte';
	import Pestillo, { GRABADOS } from './Pestillo.svelte';

	interface Props {
		modo: Modo;
		movimiento: 'completo' | 'reducido' | 'ninguno';
		/** «completa», la de la caja del distrito; «corta», la de las demás. */
		version?: Version;
		tipo?: TipoDeCaja;
		/** Cuántas ruedas tiene la caja: se ven alineadas a través del cristal. */
		ruedas?: number;
		/** Lo que ha abierto cada pestillo de la puerta. Caben tres. */
		conceptos?: string[];
		/** Lo que llevan grabado los pestillos de la cámara, por orden. */
		grabados?: Grabado[];
		botin?: Botin;
		escala?: Escala | 'auto';
		formato?: Formato | 'auto';
		/** Enseña el fotograma 01 (con el dial 3D) en lugar de la capa y el dial SVG, para compararlos. */
		compararDial?: boolean;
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
		tipo = 'caja-fuerte',
		ruedas = 5,
		conceptos = [],
		grabados = [],
		botin,
		escala = 'auto',
		formato = 'auto',
		compararDial = false,
		abriendo,
		alPreparar,
		alReproducir
	}: Props = $props();

	/** Los grados que se abre la puerta dibujada: 105, como en el render; en la corta queda entreabierta. */
	const GRADOS: Record<Version, number> = { completa: 105, corta: 38 };

	let carga = $state<'cargando' | 'lista' | 'error'>('cargando');
	let marcha = $state<'quieta' | 'abriendo' | 'abierta'>('quieta');
	/** Hasta dónde se ha llegado de la partitura: el puesto en `COMPASES` del último que ha entrado. */
	let vaPor = $state(-1);
	/** Se ha puesto como queda al final, sin animarlo. */
	let deGolpe = $state(false);
	let error = $state('');
	let anuncio = $state('');
	let manifiesto = $state<Manifiesto | null>(null);
	let mapas: ImageBitmap[] = [];
	let lienzo = $state<HTMLCanvasElement>();
	let capaDelDial = $state<HTMLElement>();
	let botonSaltar = $state<HTMLButtonElement>();
	let botonGirar = $state<HTMLButtonElement>();
	let botonCerrar = $state<HTMLButtonElement>();
	/** El lienzo tapa la capa y el dial (fotograma pintado). */
	let lienzoVisible = $state(false);
	/** Fundido de «Reducidas»: el lienzo entra con opacidad. */
	let fundiendo = $state(false);
	let saltarAhora: (() => void) | null = null;

	const mandada = $derived(abriendo !== undefined);
	const render = $derived(RENDERS[tipo]);
	/** Si no se han podido traer los fotogramas, en el juego se abre la dibujada: nadie se queda sin apertura. */
	const conRender = $derived(render !== undefined && !(mandada && carga === 'error'));
	/** De la caja fuerte no hay dibujo: en su lugar va el de la caja del distrito, que es el que se le parece. */
	const vista = $derived<TipoDeCaja>(!conRender && tipo === 'caja-fuerte' ? 'distrito' : tipo);
	const estado = $derived(marcha !== 'quieta' ? marcha : conRender ? carga : 'lista');
	const partitura = $derived(partituraDe(tipo, version));
	/** ¿Ha entrado ya este compás? En la versión corta no están todos. */
	const ha = (compas: Compas) =>
		partitura.entra[compas] !== undefined && vaPor >= COMPASES.indexOf(compas);

	const escalaUsada = $derived<Escala>(escala === 'auto' ? elegirEscala() : escala);
	const frontal = $derived(render && manifiesto?.recursos[render.frontal]);
	const apertura = $derived(manifiesto?.recursos[partitura.secuencia]);
	/** El ancho y el alto de lo que se ve: el render mide lo mismo que el dibujo de su caja. */
	const tam = $derived.by<readonly [number, number]>(() => {
		if (vista === 'camara') return [600, 600];
		if (vista === 'caja-fuerte') return [480, 600];
		return [MEDIDAS[vista].ancho, MEDIDAS[vista].alto];
	});
	/** Lo que mide el lienzo por dentro y, en tantos por ciento de la caja, dónde va: los fotogramas pueden ser un trozo. */
	const enElLienzo = $derived.by(() => {
		const [ancho, alto] = apertura?.[escalaUsada === '2x' ? 'tam_2x' : 'tam_1x'] ?? tam;
		const [w, h] = apertura?.anclajes_base ?? [960, 1200];
		const [x0, y0, x1, y1] = apertura?.recorte ?? [0, 0, w, h];
		const donde = [x0 / w, y0 / h, (x1 - x0) / w, (y1 - y0) / h].map((parte) => `${parte * 100}%`);
		return { ancho, alto, donde: `left:${donde[0]};top:${donde[1]};width:${donde[2]};height:${donde[3]}` };
	});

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

	/** La junta entre la puerta y el marco, por donde asoman los pestillos. En tantos por ciento de la caja. */
	const junta = $derived.by(() => {
		// Los de la cámara van en su puerta.
		if (vista === 'camara') return undefined;
		if (conRender) {
			const { junta: hueco, ...los } = frontal?.anclajes ?? {};
			const [w, h] = frontal?.anclajes_base ?? [960, 1200];
			// En la caja fuerte, medido sobre los fotogramas: a la altura de los tres agujeros del canto.
			if (!hueco?.r) return { x: 85, ancho: 4, alto: 4.2, alturas: [25.6, 45, 64] };
			const pestillos = [los.pestillo_1, los.pestillo_2, los.pestillo_3];
			return {
				x: ((hueco.x - hueco.r) / w) * 100,
				ancho: ((hueco.r * 2) / w) * 100,
				alto: (((pestillos[0]?.r ?? 0) * 2) / h) * 100,
				alturas: pestillos.map((p) => ((p?.y ?? 0) / h) * 100)
			};
		}
		if (vista === 'caja-fuerte') return undefined;
		const { ancho, alto, hueco, puerta } = MEDIDAS[vista];
		const [x, y, w, h] = hueco;
		return {
			x: ((x + puerta - 1) / ancho) * 100,
			ancho: ((w - puerta + 6) / ancho) * 100,
			alto: (24 / alto) * 100,
			alturas: [0.16, 0.5, 0.84].map((parte) => ((y + h * parte) / alto) * 100)
		};
	});

	/** La sombra en el suelo, por debajo de las patas. En la caja fuerte, medida sobre su capa. */
	const suelo = $derived.by(() => {
		const { x, y, r = 0 } = frontal?.anclajes?.suelo ?? { x: 527, y: 1093, r: 347 };
		const [w, h] = frontal?.anclajes_base ?? [960, 1200];
		return `left:${((x - r * 1.2) / w) * 100}%;top:${(y / h) * 100}%;width:${((r * 2.4) / w) * 100}%`;
	});

	const monedas = new Tween(0, { easing: cubicOut });

	/** La capa frontal de un modo. */
	function capa(m: Modo, e: Escala, f: Formato) {
		const a = frontal?.modos[m][e][f].archivos[0];
		return a && render ? `${render.base}/${a}` : '';
	}

	// 1. El manifiesto (otra vez solo si cambia la caja). Las dibujadas no necesitan nada.
	const control = new AbortController();
	$effect(() => {
		const base = render?.base;
		manifiesto = null;
		if (!base) return;
		let vale = true;
		cargarManifiesto(base, control.signal).then(
			(m) => {
				if (vale) manifiesto = m;
			},
			(e) => {
				if (vale && !control.signal.aborted) {
					error = String(e);
					carga = 'error';
				}
			}
		);
		return () => (vale = false);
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
	function cerrada() {
		saltarAhora?.();
		saltarAhora = null;
		quitarEscuchas();
		liberar(mapas);
		marcha = 'quieta';
		vaPor = -1;
		deGolpe = false;
		lienzoVisible = false;
		fundiendo = false;
		anuncio = '';
	}
	async function prepararTodo() {
		const mia = ++vez;
		cerrada();
		if (!render) return;
		carga = 'cargando';
		const recurso = apertura;
		if (!recurso) {
			// Si el manifiesto ya está y no la trae, no va a llegar: se abre la dibujada.
			if (manifiesto) {
				error = `el manifiesto no tiene ${partitura.secuencia}`;
				carga = 'error';
			}
			return;
		}
		try {
			const p = await preparar(
				render.base,
				recurso,
				modo,
				escalaUsada,
				formato,
				partitura.elegidos,
				control.signal
			);
			if (mia !== vez) return liberar(p.mapas);
			mapas = p.mapas;
			// Calentar el lienzo: el primer dibujo crea el contexto y sube la imagen a la tarjeta
			// gráfica. Sin esto, Chromium se quedaba más de un segundo parado en el primer fotograma.
			if (lienzo && mapas[0]) pintar(lienzo, mapas[0]);
			conSuEsmalte(0);
			carga = 'lista';
			// Han llegado tarde, con la puerta ya abriéndose: se ve al menos cómo queda.
			if (ha('puerta')) abiertaSinMas(true);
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
			carga = 'error';
		}
	}
	$effect(() => {
		void [apertura, modo, escalaUsada, formato, version, tipo];
		untrack(() => void prepararTodo());
	});

	// Comparar el dial: el fotograma 01 encima, o la capa y el SVG.
	$effect(() => {
		if (estado !== 'lista' || !conRender) return;
		if (compararDial && lienzo && mapas[0]) {
			pintar(lienzo, mapas[0]);
			conSuEsmalte(0);
		}
		lienzoVisible = compararDial;
	});

	$effect(() => {
		if (abriendo) untrack(() => void girar());
	});

	/** En reposo, la capa frontal del otro modo, para que el cambio de modo no espere (5.9). */
	function precargarOtroModo() {
		const otro: Modo = modo === 'noche' ? 'dia' : 'noche';
		const url = capa(otro, escalaUsada, 'avif');
		if (!url) return;
		const ric = (globalThis as { requestIdleCallback?: (f: () => void) => number }).requestIdleCallback;
		const tarea = () => void fetch(url, { priority: 'low' } as RequestInit).catch(() => {});
		if (ric) ric(tarea);
		else setTimeout(tarea, 500);
	}

	// 3. «Girar la manivela».

	/** Encima de un fotograma, el anillo del dial con el esmalte que se lleva puesto: en el render es de latón. */
	function conSuEsmalte(pintado: number) {
		const anillo = capaDelDial?.querySelector('#dial-anillo-fijo circle + circle');
		if (!lienzo || !apertura || !anillo) return;
		const fotograma = (partitura.elegidos?.[pintado] ?? pintado + 1) - 1;
		esmaltar(lienzo, apertura, fotograma, getComputedStyle(anillo).stroke);
	}

	/** Pinta la puerta como queda al final, si es de las de fotogramas. */
	function abiertaSinMas(conFundido: boolean) {
		const ultimo = mapas.at(-1);
		if (!conRender || !lienzo || !ultimo) return;
		pintar(lienzo, ultimo);
		fundiendo = conFundido;
		lienzoVisible = true;
	}

	/** Lo que se apunta cuando la secuencia no ha llegado a empezar: solo se ve el último fotograma. */
	const sinSecuencia = (saltada: boolean): Reproduccion => ({
		pintados: conRender ? [partitura.fotogramas - 1] : [],
		saltados: 0,
		peorHuecoMs: 0,
		huecosMs: [],
		duracionMs: 0,
		esperadoMs: 0,
		saltada
	});

	async function girar() {
		// Mandada por otra pantalla no espera a los fotogramas: el dial, la cerca y los pestillos no los necesitan.
		if (marcha !== 'quieta' || (!mandada && estado !== 'lista')) return;
		if (movimiento !== 'completo') {
			// Reducidas: fundido de 200 ms al estado abierto y la luz cálida al instante.
			// Mínimas: el estado abierto sin más.
			fundiendo = movimiento === 'reducido';
			abiertaSinMas(fundiendo);
			terminar(sinSecuencia(false));
			return;
		}
		marcha = 'abriendo';
		const mia = vez;
		let puerta: ReturnType<typeof reproducir> | undefined;
		const sigue = seguirPartitura(partitura, (compas) => {
			vaPor = COMPASES.indexOf(compas);
			if (compas === 'puerta' && conRender && lienzo && mapas.length > 0) {
				// El fotograma 01 trae el dial 3D en la misma posición que el SVG: se cambian sin que se note.
				lienzoVisible = true;
				puerta = reproducir(lienzo, mapas, partitura.fps, { alPintar: conSuEsmalte });
			}
			if (compas === 'botin') void monedas.set(botin?.monedas ?? 0, { duration: 420 });
		});
		saltarAhora = sigue.saltar;
		await tick();
		botonSaltar?.focus(); // P13: el foco pasa a «Saltar la animación»
		// Escuchar el salto después de este clic, para que no salte nada más empezar. Se escucha
		// `click` y no `pointerdown`: si no, el botón que aparece debajo del puntero al terminar
		// («Volver a cerrar») recibiría el clic de después.
		setTimeout(() => {
			if (marcha === 'abriendo' && mia === vez && !mandada) {
				addEventListener('keydown', alSaltar, true);
				addEventListener('click', alSaltar, true);
			}
		});
		const saltada = await sigue.terminada;
		// Si mientras tanto se ha vuelto a preparar (cambio de modo), lo de antes ya está liberado.
		if (mia !== vez) return;
		if (saltada) puerta?.saltar();
		const resultado = await puerta?.terminada;
		if (mia !== vez) return;
		if (!resultado) abiertaSinMas(false);
		terminar(resultado ? { ...resultado, saltada } : sinSecuencia(saltada), saltada);
	}

	function quitarEscuchas() {
		removeEventListener('keydown', alSaltar, true);
		removeEventListener('click', alSaltar, true);
	}

	function alSaltar(e: Event) {
		if (e instanceof KeyboardEvent && !saltaCon(e)) return;
		e.preventDefault();
		saltarAhora?.();
	}

	async function terminar(r: Reproduccion, sinAnimar = true) {
		quitarEscuchas();
		saltarAhora = null;
		deGolpe = sinAnimar;
		vaPor = COMPASES.length;
		if (sinAnimar) void monedas.set(botin?.monedas ?? 0, { duration: 0 });
		marcha = 'abierta';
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
		void monedas.set(0, { duration: 0 });
		await prepararTodo();
		await tick();
		botonGirar?.focus();
	}
</script>

{#snippet elDial()}
	<div
		class={['dibujo-del-dial', { gira: ha('dial') && !deGolpe, esmaltado: !conRender || apertura?.grados }]}
		style:--esmalte-del-dial={esmalteDe(puesto.esmalte).color}
	>
		<!-- El SVG sale de arte/scripts/generar_svg.py: archivo propio, sin datos del jugador. -->
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		{@html dialSvg}
	</div>
{/snippet}

<div
	class={['apertura', `modo-${modo}`, version, vista, { dibujada: !conRender, 'de-golpe': deGolpe }]}
	style:--dura-el-dial="{partitura.entra.cerca}ms"
>
	{#if version === 'completa'}
		<!-- Toda la interfaz se calienta un poco con la luz que sale. -->
		<div class="resplandor" class:encendida={ha('puerta')} aria-hidden="true"></div>
		<div class="marco"><Fileteado /></div>
	{/if}
	<div
		class="caja"
		role="img"
		aria-label="{NOMBRES_DE_CAJA[vista]}{vista === 'camara' ? '' : ' de Ferrán y Cía.'}, {estado === 'abierta' ? 'abierta' : 'cerrada'}"
		data-estado={estado}
		style:--proporcion={tam[0] / tam[1]}
		style:--rendija={vista === 'hucha' ? '68% 53%' : '76% 45%'}
		style:--dentro-esta={vista === 'hucha' ? '55% 55%' : '55% 42%'}
	>
		{#if vista === 'camara'}
			<div class={{ fundida: fundiendo && ha('puerta') }}>
				<PuertaCamara
					todos={ha('pestillos') ? 'retirado' : 'echado'}
					abierta={ha('puerta')}
					alCero={ha('dial')}
					tarda={deGolpe || marcha === 'quieta'
						? undefined
						: {
								dial: partitura.entra.cerca ?? 0,
								entrePestillos: partitura.entrePestillos,
								puerta: version === 'corta' ? 400 : 800
							}}
				/>
			</div>
		{:else if !conRender && vista !== 'caja-fuerte'}
			<CajaDibujada
				tipo={vista}
				grados={ha('puerta') ? GRADOS[version] : 0}
				tarda={deGolpe ? 0 : version === 'corta' ? 400 : 800}
				girada={ha('cerca')}
				fundida={fundiendo && ha('puerta')}
				dial={elDial}
			/>
		{:else}
			{#if frontal}
				<div class="suelo" style={suelo}></div>
				<picture>
					<source type="image/avif" srcset="{capa(modo, '1x', 'avif')} 1x, {capa(modo, '2x', 'avif')} 2x" />
					<img
						class="capa"
						src={capa(modo, '1x', 'webp')}
						srcset="{capa(modo, '1x', 'webp')} 1x, {capa(modo, '2x', 'webp')} 2x"
						width={frontal.tam_1x[0]}
						height={frontal.tam_1x[1]}
						alt=""
					/>
				</picture>
			{/if}
			{#if dial}
				<div
					bind:this={capaDelDial}
					class="dial-capa"
					aria-hidden="true"
					style:left="{dial.izquierda}%"
					style:top="{dial.arriba}%"
					style:width="{dial.ancho}%"
				>
					{@render elDial()}
				</div>
			{/if}
			<canvas
				bind:this={lienzo}
				class="lienzo"
				class:visible={lienzoVisible}
				class:fundido={fundiendo}
				style={enElLienzo.donde}
				width={enElLienzo.ancho}
				height={enElLienzo.alto}
				aria-hidden="true"
			></canvas>
		{/if}

		{#if !lienzoVisible && junta}
			<div class="junta" class:retirados={ha('pestillos') || (version === 'corta' && ha('cerca'))} aria-hidden="true">
				{#each junta.alturas as altura, i (i)}
					<span
						class="cerradero"
						class:sin-luz={ha('puerta')}
						style:left="{junta.x}%"
						style:top="{altura}%"
						style:width="{junta.ancho}%"
						style:height="{junta.alto}%"
						style:--espera="{i * partitura.entrePestillos}ms"
					>
						<i class="lengua"></i>
					</span>
				{/each}
			</div>
		{/if}
		<div class="luz" class:encendida={ha('puerta')} aria-hidden="true"></div>
		{#if ha('sello')}<div class="ficha" aria-hidden="true"><Sello texto="Conforme" /></div>{/if}
	</div>

	<div class="cartela" aria-hidden="true">
		<div class="mecanismo" class:fuera={ha('botin') && botin && vista !== 'camara'}>
			{#if vista !== 'camara'}
				<div class="cristal-de-ruedas">
					<Mecanismo ruedas={Array(ruedas).fill('Alineada')} cae={ha('cerca')} />
				</div>
			{/if}
			{#if version === 'completa' && vista === 'camara'}
				<ol>
					{#each grabados as { texto, distrito }, i (i)}
						<li class:retirado={ha('pestillos')} style:--espera="{i * partitura.entrePestillos}ms">
							<b>{i + 1}</b><span>{texto}</span><small>{distrito}</small>
						</li>
					{/each}
				</ol>
			{:else if version === 'completa' && conceptos.length > 0}
				<ul>
					{#each conceptos.slice(0, partitura.cuantosPestillos) as concepto, i (i)}
						<li class:retirado={ha('pestillos')} style:--espera="{i * partitura.entrePestillos}ms">
							<span>{textos.sinMarcas(concepto)}</span>
						</li>
					{/each}
				</ul>
			{/if}
		</div>
		{#if version === 'completa' && botin}
			<!-- Está desde el principio, sin verse: así la caja no se mueve cuando sale. -->
			<div class="botin" class:sale={ha('botin')}>
				<p class="cifra">
					<Icono nombre="moneda" tam={36} />+{textos.numero(Math.round(monedas.current))}
					<small>{botin.monedas === 1 ? 'moneda' : 'monedas'}</small>
				</p>
				{#if botin.pestillo}
					{@const { parada, dorado } = botin.pestillo}
					<p class="del-banco">
						<span class="uno">
							<Pestillo estado={dorado ? 'dorado' : 'retirado'} grabado={GRABADOS[parada - 1]} recien={ha('botin') && !deGolpe} />
						</span>
						{textos.pestilloRetirado(parada)}
					</p>
				{/if}
				{#each botin.insignias ?? [] as insignia (insignia)}
					<p class="insignia"><Icono nombre="insignia" tam={28} />{insignia}</p>
				{/each}
			</div>
		{/if}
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
		/* Quien la usa puede limitar el alto, para que quepa entera con lo que lleve debajo. */
		width: min(var(--ancho-de-la-caja, 480px), 100%, var(--alto-de-la-caja, 100vh) * var(--proporcion));
		aspect-ratio: var(--proporcion);
		isolation: isolate;
	}
	/* La sombra bajo las patas: el render no la trae, porque su fondo es transparente. */
	.suelo {
		position: absolute;
		aspect-ratio: 13;
		translate: 0 -50%;
		background: radial-gradient(closest-side, rgb(0 0 0 / 0.42), transparent);
	}
	.capa {
		position: relative;
		display: block;
		width: 100%;
		height: auto;
	}

	/* --- El dial ---------------------------------------------------------------------------------------- */
	.dial-capa {
		position: absolute;
		z-index: 1;
		aspect-ratio: 1;
	}
	.dibujo-del-dial :global(svg) {
		display: block;
		width: 100%;
		height: 100%;
		overflow: visible;
	}
	/* El dial lleva colores de material (no cambian con el modo) y un tinte de luz por modo para
	   casar con el latón del render: de noche, bajo el sodio, el latón tira a ámbar (5.9). */
	.dibujo-del-dial :global(.dial) {
		--dial-laton: var(--placa);
		--dial-esfera: var(--marfil-esfera);
		--dial-tinta: var(--tinta-esfera);
		--dial-granate: var(--granate);
		--dial-luz: #fff6d6;
		--dial-laton-sombra: var(--metal-sombra);
		--dial-sombra: rgb(0 0 0 / 0.28);
	}
	.modo-noche .dibujo-del-dial :global(.dial) {
		--dial-laton: #d9a24a;
		--dial-esfera: #efe0bf;
		--dial-luz: #ffe1a0;
		--dial-laton-sombra: #6e4a12;
		--dial-sombra: rgb(4 16 13 / 0.55);
	}
	.dibujo-del-dial :global(.dial-esfera) {
		fill: var(--dial-esfera);
	}
	.dibujo-del-dial :global(.dial-tinta) {
		fill: var(--dial-tinta);
	}
	.dibujo-del-dial :global(.dial-trazo) {
		stroke: var(--dial-tinta);
	}
	/* El anillo lleva el esmalte que se ha puesto (plan 3.11.2), y los fotogramas también (`anillo.ts`). Los de la caja
	   fuerte no dicen dónde cae el dial: ahí el anillo es de latón, para que al abrirse no se vea cambiar de color. */
	.esmaltado :global(#dial-anillo-fijo circle + circle) {
		stroke: var(--esmalte-del-dial);
		stroke-opacity: 1;
		stroke-width: 13;
	}
	.dibujo-del-dial :global(.dial-granate) {
		fill: var(--dial-granate);
	}
	.dibujo-del-dial :global(.dial-sombra) {
		fill: var(--dial-sombra);
		fill-opacity: 1;
	}
	.dibujo-del-dial :global(.dial-luz) {
		stop-color: var(--dial-luz);
	}
	.dibujo-del-dial :global(.dial-laton) {
		stop-color: var(--dial-laton);
	}
	.dibujo-del-dial :global(.dial-laton-sombra) {
		stop-color: var(--dial-laton-sombra);
	}
	/* Una vuelta hasta el cero en tres saltos de trinquete, uno por cada «clic». El pomo está dentro de lo que
	   gira, así que se le da la vuelta contraria: su brillo no se mueve, porque la lámpara tampoco. */
	.dibujo-del-dial :global(:is(.dial-giro, #dial-pomo-grupo)) {
		transform-origin: 100px 100px;
	}
	.gira :global(:is(.dial-giro, #dial-pomo-grupo)) {
		--sentido: 1;
		animation: al-cero var(--dura-el-dial) var(--curva-mecanica) both;
	}
	.gira :global(#dial-pomo-grupo) {
		--sentido: -1;
	}
	@keyframes al-cero {
		from {
			transform: rotate(calc(var(--sentido) * -360deg));
		}
		37.5% {
			transform: rotate(calc(var(--sentido) * -240deg));
		}
		75% {
			transform: rotate(calc(var(--sentido) * -120deg));
		}
		to {
			transform: rotate(0deg);
		}
	}

	/* --- Los pestillos de la puerta ------------------------------------------------------------------------ */
	.junta {
		position: absolute;
		inset: 0;
		z-index: 2;
	}
	.cerradero {
		position: absolute;
		overflow: hidden;
		border-radius: 0 3px 3px 0;
		translate: 0 -50%;
		background: linear-gradient(90deg, var(--metal-luz), var(--luz-sodio) 45%, transparent);
		transition: opacity var(--dur-rapida) linear;
	}
	/* Con la puerta abriéndose, la luz ya sale por toda la junta. */
	.sin-luz {
		opacity: 0;
	}
	.lengua {
		position: absolute;
		inset: 0;
		border-radius: 0 3px 3px 0;
		background: linear-gradient(
			180deg,
			var(--hierro-luz),
			var(--hierro-claro) 28%,
			var(--hierro) 60%,
			var(--hierro-sombra)
		);
		box-shadow: inset -2px 0 1px rgb(0 0 0 / 0.35);
		transition: transform var(--dur-rapida) var(--curva-mecanica) var(--espera);
	}
	.retirados .lengua {
		transform: translateX(-102%);
	}

	/* --- La puerta y la luz ----------------------------------------------------------------------------------- */
	.lienzo {
		position: absolute;
		z-index: 3;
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
	.luz,
	.resplandor {
		pointer-events: none;
		opacity: 0;
		/* Capa propia desde el principio: si no, el navegador la pinta por primera vez justo cuando
		   empieza a encenderse, en mitad de la apertura, y se pierde un fotograma (medido en Chromium). */
		will-change: opacity;
	}
	.luz {
		position: absolute;
		inset: -12%;
		z-index: 4;
		mix-blend-mode: screen;
		background: radial-gradient(
			ellipse 46% 40% at var(--dentro-esta),
			color-mix(in srgb, var(--luz-sodio) 38%, transparent),
			transparent 70%
		);
	}
	.modo-dia .luz {
		/* De día, la luz de una ventana: más neutra. */
		background: radial-gradient(ellipse 46% 40% at var(--dentro-esta), rgb(255 248 228 / 0.3), transparent 70%);
	}
	/* En la corta, las dibujadas quedan entreabiertas: la luz solo asoma por la rendija que hay a la derecha de la puerta. */
	.corta.dibujada .luz {
		background: radial-gradient(
			ellipse 26% 42% at var(--rendija),
			color-mix(in srgb, var(--luz-sodio) 72%, transparent),
			color-mix(in srgb, var(--luz-sodio) 34%, transparent) 28%,
			color-mix(in srgb, var(--luz-sodio) 9%, transparent) 56%,
			transparent 82%
		);
	}
	/* De día no llega más allá de la caja: sobre el fondo claro, la luz se vería como una mancha. */
	.corta.modo-dia.dibujada .luz {
		background: radial-gradient(
			ellipse 15% 34% at var(--rendija),
			color-mix(in srgb, var(--luz-sodio) 60%, transparent),
			transparent
		);
	}
	.resplandor {
		position: fixed;
		inset: 0;
		background: radial-gradient(
			ellipse 62% 58% at 50% 42%,
			color-mix(in srgb, var(--luz-sodio) 30%, transparent),
			color-mix(in srgb, var(--luz-sodio) 9%, transparent) 60%,
			transparent
		);
	}
	/* El marco de la apertura (5.6.2), alrededor de la pantalla y por detrás de todo. */
	.marco {
		position: fixed;
		inset: var(--esp-2);
		z-index: -1;
		pointer-events: none;
		--lado-del-filete: clamp(3.5rem, 14vmin, 6rem);
	}
	.modo-dia .resplandor {
		background: radial-gradient(
			ellipse 62% 58% at 50% 42%,
			color-mix(in srgb, var(--luz-sodio) 17%, transparent),
			transparent
		);
	}
	:is(.luz, .resplandor).encendida {
		opacity: 1;
		transition: opacity 600ms var(--curva-salida);
	}
	.corta .luz.encendida {
		transition-duration: 400ms;
	}

	/* --- El sello del Escribano ------------------------------------------------------------------------------- */
	/* Sobre una ficha clara también de noche: le da de lleno la luz que sale de la caja. */
	.ficha {
		position: absolute;
		right: 0;
		bottom: 3%;
		z-index: 5;
		padding: 0.6rem 0.9rem 0.7rem;
		border-radius: var(--radio-ficha);
		background: var(--papel);
		box-shadow: 0 10px 14px 2px rgb(0 0 0 / 0.45);
		color-scheme: light;
		transform-origin: 100% 100%;
		animation: estampar 160ms var(--curva-entrada) both;
	}
	@media (min-width: 40rem) {
		.ficha {
			bottom: 7%;
			scale: 1.25;
		}
	}
	@keyframes estampar {
		from {
			transform: scale(1.5);
			opacity: 0;
		}
	}

	/* --- La cartela de debajo ------------------------------------------------------------------------------------ */
	/* Lo de antes y lo de después van en el mismo sitio, para que la caja no se mueva. */
	.cartela {
		display: grid;
		width: 100%;
		max-width: 40rem;
		justify-items: center;
		align-items: center;
	}
	.cartela > * {
		grid-area: 1 / 1;
	}
	.mecanismo {
		display: grid;
		gap: var(--esp-3);
		justify-items: center;
		width: 100%;
		transition: opacity var(--dur-base) linear;
	}
	.mecanismo.fuera {
		opacity: 0;
	}
	.cristal-de-ruedas {
		display: grid;
		justify-items: center;
		width: min(100%, 18rem);
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	/* Cada concepto, grabado en su pestillo: de hierro mientras está echado y con su chapa de latón después. */
	li {
		position: relative;
		overflow: hidden;
		padding: 5px 14px;
		border-radius: var(--radio-ficha);
		background: linear-gradient(180deg, var(--hierro-luz), var(--hierro-claro) 40%, var(--hierro));
		box-shadow:
			inset 0 0 0 1px var(--hierro-sombra),
			0 2px 0 var(--sombra-chapa);
		color: var(--tinta-esfera);
		font-family: var(--fuente-titulos);
		font-size: 1rem;
		font-weight: 600;
		line-height: 1.35;
		transition: transform var(--dur-rapida) var(--curva-mecanica) var(--espera);
	}
	li::before {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: inherit;
		background: linear-gradient(180deg, var(--metal-luz), var(--metal) 45%, var(--metal-medio));
		box-shadow: inset 0 0 0 1px var(--metal-sombra);
		opacity: 0;
		transition: opacity var(--dur-rapida) linear var(--espera);
	}
	li > * {
		position: relative;
	}
	li.retirado {
		transform: translateX(-6px);
	}
	li.retirado::before {
		opacity: 1;
	}
	/* --- La cámara --------------------------------------------------------------------------------------- */
	/* Los quince no se van al salir el botín: son todo lo que se ha hecho para llegar aquí. */
	.fundida {
		animation: entrar var(--dur-base) var(--curva-salida) both;
	}
	.camara .cartela {
		gap: var(--esp-4);
	}
	.camara .cartela > * {
		grid-area: auto;
	}
	ol {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
		gap: 4px 6px;
		width: 100%;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	ol li {
		display: flex;
		align-items: baseline;
		gap: 0.5em;
		padding: 3px 8px;
		font-size: 0.8125rem;
		text-align: left;
	}
	ol b {
		flex: none;
		min-width: 1.3em;
	}
	ol small {
		display: none;
		margin-left: auto;
		font: 500 0.875rem / 1.35 var(--fuente-texto);
	}
	/* Con sitio, la puerta a un lado y al otro los quince, uno debajo de otro. Lo que cuenta es el hueco que deja quien la
	   pone, que se llama `apertura`. */
	@container apertura (min-width: 60rem) {
		.camara.completa {
			grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
			align-items: center;
			gap: var(--esp-6);
			width: min(100%, 72rem);
			margin-inline: auto;
		}
		.camara.completa .cartela {
			max-width: 34rem;
		}
		.camara.completa ol {
			grid-template-columns: minmax(0, 1fr);
		}
		.camara.completa ol li {
			padding: 2px 12px;
			font-size: 1.0625rem;
		}
		.camara.completa ol small {
			display: block;
		}
	}
	.botin {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: var(--esp-2) var(--esp-5);
		visibility: hidden;
	}
	.botin.sale {
		visibility: visible;
		animation: aparecer var(--dur-base) var(--curva-salida) both;
	}
	@keyframes aparecer {
		from {
			opacity: 0;
			transform: translateY(12px);
		}
	}
	.botin p {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		margin: 0;
		font-weight: 600;
	}
	.cifra {
		color: var(--laton);
		font-size: 2.25rem;
		font-variant-numeric: tabular-nums;
		line-height: 1.2;
	}
	.cifra small {
		color: var(--texto);
		font-size: 1.125rem;
	}
	.uno {
		width: 2.6rem;
		--alto-pestillo: 7.5rem;
	}
	.sale .insignia {
		animation: clavar 160ms 200ms var(--curva-mecanica) both;
	}
	.insignia :global(svg) {
		color: var(--laton);
	}
	@keyframes clavar {
		from {
			opacity: 0;
			transform: scale(0.9);
		}
	}
	.mandos {
		min-height: var(--zona-pulsable);
	}
	.estado {
		min-height: 1.5em;
		margin: 0;
	}

	/* Saltada, o con menos movimiento: todo está ya como queda. */
	.de-golpe :is(.lengua, .cerradero, .luz, .resplandor, .mecanismo, li, li::before) {
		transition: none;
	}
	.de-golpe :is(.ficha, .botin.sale, .sale .insignia) {
		animation: none;
	}
</style>
