<script lang="ts">
	// La vista Ciudad del plano (P05, plan 4.5.1): Herrumbre en maqueta, con cada parada en su edificio. Son los mismos
	// enlaces de la vista Plano, en el mismo orden y con el mismo nombre: aquí solo cambia dónde está cada uno.
	//
	// Se descarga al abrirla. Se mueve arrastrando, con la rueda, con el dedo o con los botones de debajo.
	import { onMount, tick, untrack } from 'svelte';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import { explorado } from '#lib/estado/lecturas.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Disco from '#lib/plano/Disco.svelte';
	import { recorrer, type ParadaDelPlano } from '#lib/plano/paradas.ts';
	import Rotulo from '#lib/plano/Rotulo.svelte';
	import { rutaDeParada } from '#lib/rutas.ts';
	import Maqueta from './Maqueta.svelte';
	import { lasObras } from './obras.ts';
	import Obras from './Obras.svelte';
	import { ALTO, ANCHO, huecoDe } from './suelo.ts';

	interface Props {
		paradas: readonly ParadaDelPlano[];
		elegida?: Parada;
		alElegir?: (e: MouseEvent, parada: ParadaDelPlano) => void;
	}

	let { paradas, elegida, alElegir }: Props = $props();

	const conObra = $derived(
		new Set(lasObras(puesto.trastienda?.cosmeticos).flatMap((o) => (o.pagada ? [o.parada] : [])))
	);
	/** La que se acaba de pagar: su edificio se señala un momento. */
	let recien = $state<Parada>();
	/** El foco va a su edificio, y con él la maqueta: es donde se ve lo que se ha pagado. */
	async function verla(parada: Parada) {
		recien = parada;
		await tick();
		const enlace = ventana?.querySelectorAll('li')[paradas.findIndex((p) => p.parada === parada)]?.querySelector('a');
		enlace?.scrollIntoView({ block: 'center', inline: 'center' });
		enlace?.focus({ preventScroll: true });
	}

	/** Cuánto se acerca: 1 es la ciudad entera. */
	const CERCA = [1, 1.5, 2.25, 3.25];
	let cerca = $state(0);
	let ventana = $state<HTMLElement>();
	let ancho = $state(0);

	/** Con menos sitio, de los edificios solo se lee el número: se empieza ya de cerca, donde se está. */
	const PARA_LEER = 54;
	onMount(() => {
		explorado({ tipo: 'VistaCiudad' });
		const rem = parseFloat(getComputedStyle(document.documentElement).fontSize);
		const suficiente = CERCA.findIndex((c) => ancho * c >= PARA_LEER * rem);
		void acercar(suficiente === -1 ? CERCA.length - 1 : suficiente, centroDe(untrack(() => paradas.find((p) => p.aqui) ?? paradas[0])));
	});

	type Centro = readonly [number, number];
	/** El medio de un edificio, en partes del ancho y del alto de la ciudad. */
	function centroDe(p: ParadaDelPlano | undefined): Centro {
		if (!p) return [0.5, 0.5];
		const { x, y, ancho: w, alto: h } = huecoDe(p.parada);
		return [(x + w / 2) / ANCHO, (y + h / 2) / ALTO];
	}

	async function acercar(cual: number, centro?: Centro) {
		const v = ventana;
		if (!v) return;
		const [cx, cy] = centro ?? [
			(v.scrollLeft + v.clientWidth / 2) / v.scrollWidth,
			(v.scrollTop + v.clientHeight / 2) / v.scrollHeight
		];
		cerca = Math.max(0, Math.min(CERCA.length - 1, cual));
		await tick();
		v.scrollTo(cx * v.scrollWidth - v.clientWidth / 2, cy * v.scrollHeight - v.clientHeight / 2);
	}

	/** Mover el plano media ventana. Sin animación si se ha pedido menos movimiento. */
	function mover(dx: number, dy: number) {
		const quieto = document.documentElement.dataset.movimiento !== 'completo';
		ventana?.scrollBy({
			left: (dx * ventana.clientWidth) / 2,
			top: (dy * ventana.clientHeight) / 2,
			behavior: quieto ? 'instant' : 'smooth'
		});
	}
	const FLECHAS = [
		['atras', 'Mover a la izquierda', -1, 0],
		['subir', 'Mover hacia arriba', 0, -1],
		['bajar', 'Mover hacia abajo', 0, 1],
		['adelante', 'Mover a la derecha', 1, 0]
	] as const;

	// Arrastrar con el ratón. Con el dedo ya lo hace el navegador.
	let agarre: { x: number; y: number; izquierda: number; arriba: number } | undefined;
	let arrastrando = $state(false);
	function agarrar(e: PointerEvent) {
		if (e.pointerType !== 'mouse' || e.button !== 0 || !ventana) return;
		agarre = { x: e.clientX, y: e.clientY, izquierda: ventana.scrollLeft, arriba: ventana.scrollTop };
	}
	function arrastrar(e: PointerEvent) {
		if (!agarre || !ventana) return;
		const [dx, dy] = [e.clientX - agarre.x, e.clientY - agarre.y];
		// Unos pocos píxeles son un clic con la mano poco firme.
		if (!arrastrando && Math.hypot(dx, dy) < 6) return;
		arrastrando = true;
		ventana.scrollTo(agarre.izquierda - dx, agarre.arriba - dy);
	}
	function soltar() {
		agarre = undefined;
		// El clic llega después de soltar, y no era un clic: se había arrastrado.
		setTimeout(() => (arrastrando = false));
	}
	function elegir(e: MouseEvent, parada: ParadaDelPlano) {
		if (arrastrando) e.preventDefault();
		else alElegir?.(e, parada);
	}
</script>

<svelte:window onpointermove={arrastrar} onpointerup={soltar} onpointercancel={soltar} />

<div class="vista">
	<!-- Dentro hay enlaces, y el foco la desplaza sola: no hace falta que ella lo reciba. -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div
		class={['ventana', { deCerca: cerca > 0, arrastrando }]}
		bind:this={ventana}
		bind:clientWidth={ancho}
		onpointerdown={agarrar}
		ondragstart={(e) => e.preventDefault()}
	>
		<div class="ciudad" style:--cerca={CERCA[cerca]}>
			<Maqueta {paradas} {conObra} />
			<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
			<ol aria-labelledby="titulo-linea" role="list" onkeydown={recorrer}>
				{#each paradas as parada (parada.parada)}
					{@const h = huecoDe(parada.parada)}
					<li
						class={{ aqui: parada.aqui, elegida: parada.parada === elegida, recien: parada.parada === recien }}
						style:left="{(h.x / ANCHO) * 100}%"
						style:top="{(h.y / ALTO) * 100}%"
						style:width="{(h.ancho / ANCHO) * 100}%"
						style:height="{(h.alto / ALTO) * 100}%"
						style:--medio="{((h.letrero[0] - h.x) / h.ancho) * 100}%"
					>
						<a
							href={rutaDeParada(parada.parada)}
							aria-current={parada.aqui ? 'location' : undefined}
							onclick={(e) => elegir(e, parada)}
						>
							<span class="letrero">
								<Disco
									parada={parada.parada}
									estado={parada.parada === 'banco' && !parada.enServicio ? 'bloqueada' : parada.estado}
									actual={parada.aqui}
									cajas={parada.cajas || undefined}
									abiertas={parada.abiertas}
									blindada={parada.blindada}
									dorado={parada.dorado}
								/>
								<span class="rotulo"><Rotulo {parada} breve /></span>
							</span>
						</a>
					</li>
				{/each}
			</ol>
		</div>
	</div>
	<div class="mandos">
		<p>Cada parada tiene su edificio. Para recorrerlas en orden, usa la vista Plano.</p>
		<div class="mando" role="group" aria-label="Mover el plano">
			{#each FLECHAS as [icono, nombre, dx, dy] (icono)}
				<button class="boton boton--secundario" aria-label={nombre} aria-disabled={cerca === 0} onclick={() => mover(dx, dy)}>
					<Icono nombre={icono} />
				</button>
			{/each}
		</div>
		<div class="mando">
			<button class="boton boton--secundario" aria-disabled={cerca === CERCA.length - 1} onclick={() => acercar(cerca + 1)}>
				<span aria-hidden="true">+</span>Acercar
			</button>
			<button class="boton boton--secundario" aria-disabled={cerca === 0} onclick={() => acercar(cerca - 1)}>
				<span aria-hidden="true">−</span>Alejar
			</button>
		</div>
	</div>
	<Obras alPagar={verla} />
</div>

<style>
	.ventana {
		container-type: inline-size;
		overflow: auto;
		background: var(--esmalte-alto);
		overscroll-behavior: auto;
	}
	/* De cerca, la ventana mide lo mismo que la ciudad entera; en un móvil, que sería una rendija, algo más. */
	.deCerca {
		max-height: max(62.5cqi, min(70vh, 36rem));
		cursor: grab;
	}
	.arrastrando {
		cursor: grabbing;
		user-select: none;
	}
	.ciudad {
		container-type: inline-size;
		position: relative;
		width: calc(100cqi * var(--cerca));
		aspect-ratio: 1600 / 1000;
	}
	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		position: absolute;
		max-width: none;
		pointer-events: none;
	}
	a {
		display: block;
		height: 100%;
		border-radius: var(--radio-ficha);
		color: var(--texto);
		text-decoration: none;
		pointer-events: auto;
	}
	.letrero {
		position: absolute;
		top: 100%;
		left: var(--medio);
		display: flex;
		align-items: center;
		gap: 0.3rem;
		padding: 2px;
		border-radius: 2rem;
		background: var(--esmalte-alto);
		box-shadow: 0 0 0 1px var(--borde), 0 2px 4px var(--sombra-caida);
		translate: -50% 0;
		width: max-content;
		white-space: nowrap;
	}
	.letrero > :global(.disco) {
		flex: none;
		width: 1.75rem;
		height: 1.75rem;
	}
	.rotulo {
		font-size: 0.9375rem;
		font-stretch: 78%;
		line-height: 1.15;
	}
	@container (max-width: 47.9rem) {
		.rotulo {
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
	}
	@container (min-width: 48rem) {
		.letrero {
			padding-right: 0.6rem;
		}
	}
	/* Con la maqueta encogida (la ficha al lado, una tableta), los nombres largos van en dos líneas, para no pisar al vecino. */
	@container (min-width: 48rem) and (max-width: 71.9rem) {
		.rotulo {
			max-width: 6.4rem;
			line-height: 1.05;
			hyphens: manual;
			white-space: normal;
		}
	}
	.aqui .letrero {
		box-shadow: 0 0 0 2px var(--laton), 0 2px 4px var(--sombra-caida);
	}
	a:hover .letrero,
	.elegida .letrero {
		/* Con contorno el letrero no cambia de tamaño, y no pisa al vecino. El foco va en el enlace. */
		outline: var(--borde-elegido, none);
		box-shadow: 0 0 0 3px var(--laton), 0 2px 4px var(--sombra-caida);
	}
	/* La obra recién pagada: un cerco de luz de sodio que se apaga solo. */
	.recien a {
		animation: senalar 2.4s ease-out 1;
	}
	@keyframes senalar {
		from {
			box-shadow: 0 0 0 4px var(--luz-sodio), 0 0 28px 10px rgb(246 198 107 / 0.55);
		}
		to {
			box-shadow: 0 0 0 4px transparent, 0 0 28px 10px transparent;
		}
	}
	.mandos {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-5);
		padding: var(--esp-3) var(--esp-5);
	}
	@container linea (max-width: 42.9rem) {
		.mandos {
			padding-inline: 0;
		}
	}
	.mandos p {
		flex: 1 1 20rem;
		margin: 0;
	}
	.mando {
		display: flex;
		gap: var(--esp-2);
	}
	.mando [aria-label] {
		padding-inline: 11px;
	}
</style>
