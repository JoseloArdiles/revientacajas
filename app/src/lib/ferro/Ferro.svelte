<script lang="ts">
	// Ferro señala algo (CMP-27): llega andando de lado, levanta la pinza y deja al lado una etiqueta con el consejo.
	// No se lleva el foco ni tapa lo que señala ni, si hay otro sitio, un botón. Se va con «Entendido» o al usarlo, y el foco
	// vuelve a donde estaba. Con las animaciones reducidas aparece sin andar; con las mínimas, o si se le pide que no ande,
	// lo señala un marco de latón.
	//
	// Va una sola vez, en el marco del juego. Qué se puede señalar lo dice cada pantalla: `consejos.svelte.ts`.
	import { tick } from 'svelte';
	import { afterNavigate } from '$app/navigation';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { explorado } from '#lib/estado/lecturas.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import { consejos, type Consejo } from './consejos.svelte.ts';
	import FerroDeCasa from './FerroDeCasa.svelte';

	/** Lo que mide él, el aire que deja y lo que tarda en llegar. */
	const TAM = 64;
	const AIRE = 10;
	const CAMINO = 600;
	/** Lo que se pulsa o se rellena. De una opción cuenta su etiqueta entera: el círculo solo es una parte. */
	const MANDOS = 'a[href], button, input, select, textarea, summary, label, [contenteditable="true"]';

	type Lado = 'derecha' | 'debajo' | 'encima';

	const actual = $derived(consejos.actual);
	const donde = $derived(actual?.donde);
	const sale = $derived(ajustes.valores.ferroCamina && ajustes.resuelto?.movimiento !== 'ninguno');

	let x = $state(0);
	let y = $state(0);
	let ancho = $state(0);
	let alto = $state(0);
	let lado = $state<Lado>('derecha');
	let andando = $state(false);
	let grupo = $state<HTMLElement>();
	let cangrejo = $state<HTMLElement>();

	/** Su esquina en la ventana, si se pone en ese lado de lo que señala. */
	function esquina(cual: Lado, t: DOMRect) {
		const { clientWidth } = document.documentElement;
		const desde = t.left + Math.min(t.width / 3, 96);
		return {
			x: cual === 'derecha' ? t.right + AIRE : Math.max(AIRE, Math.min(desde, clientWidth - ancho - AIRE)),
			y: {
				derecha: t.top + Math.min(t.height / 2, 48) - 16,
				debajo: t.bottom + AIRE,
				encima: t.top - alto - AIRE
			}[cual]
		};
	}

	/**
	 * A la derecha de lo que señala, si cabe; si no, debajo; y si ahí no se vería, encima. De esos sitios, el primero que
	 * no tape ningún botón: debajo puede ir siempre, aunque para leerla entera haya que bajar. Si todos tapan algo, como
	 * en una pantalla estrecha, el primero.
	 */
	function elegirSitio() {
		if (!donde) return;
		const suyo = donde;
		const t = suyo.getBoundingClientRect();
		const { clientWidth, clientHeight } = document.documentElement;
		const cabe = {
			derecha: t.right + ancho + 2 * AIRE <= clientWidth,
			debajo: t.bottom + alto + 2 * AIRE <= clientHeight,
			encima: t.top > alto + 2 * AIRE
		};
		const mandos = [...document.querySelectorAll(MANDOS)]
			.filter((m) => !grupo?.contains(m) && !suyo.contains(m))
			.map((m) => m.getBoundingClientRect());
		/** Rozar un borde no es taparlo. */
		const roce = AIRE / 2;
		const libre = (cual: Lado) => {
			const { x, y } = esquina(cual, t);
			return !mandos.some(
				(m) =>
					m.right > x + roce && m.left < x + ancho - roce && m.bottom > y + roce && m.top < y + alto - roce
			);
		};
		const lados = (['derecha', 'debajo', 'encima'] as const).filter((cual) => cabe[cual]);
		lado = [...lados, 'debajo' as const].find(libre) ?? lados[0] ?? 'debajo';
		colocar();
	}
	function colocar() {
		if (!donde) return;
		const suya = esquina(lado, donde.getBoundingClientRect());
		x = suya.x;
		y = scrollY + suya.y;
	}

	$effect(() => {
		void [ancho, alto];
		if (!donde || !grupo) return;
		elegirSitio();
		// Lo de alrededor puede crecer después: la letra que llega, una lámina que se dibuja… Se espera al dibujo siguiente:
		// moverse mientras se mide cambia el alto de la página, y el navegador avisa de que se persigue la cola.
		let pedido = 0;
		const vigia = new ResizeObserver(() => {
			cancelAnimationFrame(pedido);
			pedido = requestAnimationFrame(elegirSitio);
		});
		vigia.observe(document.body);
		vigia.observe(donde);
		// Lo que se queda quieto al desplazar la página, como el dial, se mueve respecto a ella.
		addEventListener('scroll', colocar, { capture: true, passive: true });
		return () => {
			vigia.disconnect();
			cancelAnimationFrame(pedido);
			removeEventListener('scroll', colocar, { capture: true });
		};
	});

	// Al salir uno nuevo: el camino, si anda, y el marco, si no sale.
	$effect(() => {
		// El mismo al limpiar: para entonces `donde` ya es otro, o ninguno.
		const sitio = donde;
		if (!sitio) return;
		if (!sale) {
			sitio.dataset.senalado = '';
			return () => delete sitio.dataset.senalado;
		}
		if (!cangrejo || ajustes.resuelto?.movimiento !== 'completo') return;
		andando = true;
		const parar = sonido.bucle('ferro_pasos');
		const camino = cangrejo.animate([{ translate: `${Math.min(innerWidth / 2, 420)}px 0` }, { translate: '0 0' }], {
			duration: CAMINO
		});
		const llegar = () => {
			parar();
			andando = false;
		};
		camino.finished.then(llegar, llegar);
		return () => camino.cancel();
	});

	// Usar lo que señala también vale: ya se ha entendido.
	$effect(() => {
		const cual = actual?.cual;
		if (!cual || !donde) return;
		const usado = new AbortController();
		for (const gesto of ['click', 'keydown'] as const) {
			donde.addEventListener(gesto, () => consejos.entendido(cual), { signal: usado.signal, once: true });
		}
		return () => usado.abort();
	});

	afterNavigate(({ from, to, shallow }) => {
		// Pasar de una rueda a la siguiente solo cambia la dirección, y ampliar una lámina, también.
		if (!shallow && from?.route.id !== to?.route.id) consejos.otraPantalla();
	});

	/** Con el ratón o el dedo, el foco se queda donde está: puede ser en una rueda a medio escribir. */
	const sinFoco = (e: MouseEvent) => e.preventDefault();
	/** Dónde estaba el foco antes de llegar aquí con el teclado. */
	let antes: HTMLElement | undefined;
	function entra(e: FocusEvent) {
		const de = e.relatedTarget;
		if (de instanceof HTMLElement && !grupo?.contains(de)) antes = de;
	}
	async function entendido(cual: Consejo) {
		const estabaAqui = grupo?.contains(document.activeElement);
		const sitio = donde;
		consejos.entendido(cual);
		if (!estabaAqui) return;
		await tick();
		(antes?.isConnected ? antes : sitio)?.focus();
	}

	/** Le hace gracia. Y a quien le toca cinco veces seguidas, también. */
	function tocar() {
		sonido.tocar('ui_tecla');
		cangrejo?.animate([{ translate: '0 0' }, { translate: '0 -6px' }, { translate: '0 0' }], {
			duration: ajustes.resuelto?.movimiento === 'completo' ? 180 : 0
		});
		explorado({ tipo: 'ToqueFerro' });
	}
</script>

<div aria-live="polite">
	{#if actual}
		{#key actual.cual}
			<div
				class="ferro"
				bind:this={grupo}
				bind:clientWidth={ancho}
				bind:clientHeight={alto}
				style:left="{x}px"
				style:top="{y}px"
				style:--tam="{TAM}px"
				style:gap="{AIRE}px"
				onfocusin={entra}
			>
				{#if sale}
					<button
						bind:this={cangrejo}
						type="button"
						class="cangrejo"
						aria-label="Tocar a Ferro"
						onmousedown={sinFoco}
						onclick={tocar}
					>
						<FerroDeCasa {andando} senala={!andando} />
					</button>
				{/if}
				<div class={['etiqueta', { espera: andando }]}>
					<p><span class="solo-lector">Consejo de Ferro: </span>{actual.texto}</p>
					<button
						type="button"
						class="boton boton--secundario"
						onmousedown={sinFoco}
						onclick={() => void entendido(actual.cual)}
					>
						Entendido
					</button>
				</div>
			</div>
		{/key}
	{/if}
</div>

<style>
	.ferro {
		position: absolute;
		z-index: 30;
		display: flex;
		align-items: flex-start;
		width: max-content;
		/* Deja pasar los clics por los huecos: solo se tocan él y su etiqueta. */
		pointer-events: none;
	}
	.cangrejo {
		flex: none;
		width: var(--tam);
		padding: 0;
		border: 0;
		background: none;
		cursor: pointer;
		pointer-events: auto;
		filter: drop-shadow(0 4px 5px rgb(0 0 0 / 0.4));
	}
	/* De papel, con su cordel, como las de equipaje. */
	.etiqueta {
		width: max-content;
		max-width: min(17rem, calc(100vw - var(--tam) - 2.5rem));
		padding: var(--esp-3);
		border-radius: var(--radio-ficha);
		border-top: 3px solid var(--laton);
		background: var(--papel);
		box-shadow: var(--ficha);
		color: var(--texto);
		font-size: 1rem;
		line-height: 1.45;
		pointer-events: auto;
		transition: opacity var(--dur-base);
	}
	/* La etiqueta la trae él: hasta que llega, no se ve. */
	.espera {
		opacity: 0;
	}
	p {
		margin: 0 0 var(--esp-2);
		hyphens: manual;
	}
	:global(:root[data-movimiento='reducido']) .ferro {
		animation: aparecer 120ms linear;
	}
	@keyframes aparecer {
		from {
			opacity: 0;
		}
	}
	:global([data-senalado]) {
		outline: 3px solid var(--laton);
		outline-offset: 5px;
		border-radius: var(--radio-ficha);
	}
</style>
