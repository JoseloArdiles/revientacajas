<script lang="ts">
	// Una pieza que se puede coger: una etiqueta de equipaje o, en el casino, la placa de una puerta. Es un botón; con
	// el ratón, además, se arrastra hasta cualquier cosa que lleve `data-sitio`. Con el dedo se toca la pieza y después
	// el sitio: arrastrar chocaría con mover la página.
	import Icono from '#lib/interfaz/Icono.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import type { Mesa } from './mesa.svelte.ts';

	let { mesa, cual }: { mesa: Mesa; cual: number } = $props();

	const pieza = $derived(mesa.vista.piezas[cual]!);
	const cogida = $derived(mesa.cogida === cual);

	/** Con menos que esto es un clic con el pulso flojo. */
	const UMBRAL = 6;
	let desde: { x: number; y: number } | undefined;
	let arrastre = $state<{ x: number; y: number }>();
	/** Al soltar tras arrastrar, el navegador manda también un clic. */
	let sinClic = false;

	function bajar(e: PointerEvent & { currentTarget: HTMLElement }) {
		sinClic = false;
		if (e.pointerType === 'touch' || e.button !== 0) return;
		// Desde ya: con el ratón deprisa, el primer movimiento cae fuera de la pieza.
		e.currentTarget.setPointerCapture(e.pointerId);
		desde = { x: e.clientX, y: e.clientY };
	}

	function mover(e: PointerEvent) {
		if (!desde) return;
		const [x, y] = [e.clientX - desde.x, e.clientY - desde.y];
		if (!arrastre && Math.hypot(x, y) < UMBRAL) return;
		if (!arrastre && !cogida) mesa.coger(cual);
		arrastre = { x, y };
	}

	function subir(e: PointerEvent & { currentTarget: HTMLElement }) {
		desde = undefined;
		if (!arrastre) return;
		arrastre = undefined;
		sinClic = true;
		setTimeout(() => (sinClic = false));
		// Debajo del puntero está también la propia pieza, que sigue siendo del sitio del que salió.
		const { currentTarget: esta } = e;
		const sitio = document
			.elementsFromPoint(e.clientX, e.clientY)
			.filter((el) => !esta.contains(el))
			.map((el) => el.closest<HTMLElement>('[data-sitio]'))
			.find(Boolean)?.dataset.sitio;
		if (sitio === 'mano') mesa.quitar(cual);
		else if (sitio !== undefined && mesa.sitios.includes(Number(sitio))) mesa.poner(Number(sitio));
		else mesa.devolver();
	}

	function dejar() {
		if (arrastre) mesa.devolver();
		desde = arrastre = undefined;
	}
</script>

<button
	class={['pieza', pieza.clase, { cogida, mal: pieza.mal, arrastrada: !!arrastre }]}
	data-pieza={cual}
	aria-pressed={cogida}
	style:translate={arrastre && `${arrastre.x}px ${arrastre.y}px`}
	onclick={() => sinClic || mesa.coger(cual)}
	onpointerdown={bajar}
	onpointermove={mover}
	onpointerup={subir}
	onpointercancel={dejar}
	ondragstart={(e) => e.preventDefault()}
>
	<span><Texto texto={pieza.nombre} /></span>
	{#if pieza.mal}<span class="aviso"><Icono nombre="error" tam={20} /><span class="solo-lector"> (no cuadra)</span></span>{/if}
</button>

<style>
	.pieza {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		width: 100%;
		min-height: var(--zona-pulsable);
		/* A la izquierda, el agujero por el que pasa el cordel. */
		padding: var(--esp-2) var(--esp-3) var(--esp-2) 2rem;
		border: 0;
		border-radius: var(--radio-ficha);
		background: var(--hoja);
		box-shadow: var(--ficha);
		color: var(--texto);
		text-align: left;
		cursor: grab;
		transition: box-shadow var(--dur-base) var(--curva-salida);
	}
	.pieza::before {
		content: '';
		position: absolute;
		left: 0.75rem;
		width: 0.625rem;
		height: 0.625rem;
		border: 2px solid var(--laton);
		border-radius: 50%;
	}
	.pieza:hover {
		box-shadow:
			inset 0 0 0 2px var(--laton),
			var(--ficha);
	}
	.cogida {
		border: var(--borde-elegido, 0);
		box-shadow:
			inset 0 0 0 3px var(--laton),
			var(--ficha);
	}
	.arrastrada {
		z-index: 2;
		cursor: grabbing;
		transition: none;
	}
	.mal {
		box-shadow:
			inset 4px 0 0 var(--error),
			var(--ficha);
	}
	.aviso {
		margin-left: auto;
		color: var(--error);
	}
	.aviso :global(svg) {
		display: block;
	}
</style>
