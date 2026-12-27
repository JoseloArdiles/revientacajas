<script lang="ts">
	// La caja que se abre al girar la manivela (P13). Se pone en cuanto la caja está lista, sin que se vea: así
	// los fotogramas se descargan mientras se lee el resultado, y se abre al momento.
	//
	// La de la caja del distrito y la de la cámara del Banco Central es la apertura completa, a pantalla entera; en la
	// cámara, con su puerta redonda y sus quince pestillos. Las demás tienen la corta, en el sitio de la mesa. Aquí se
	// decide cuál toca y qué enseña, con lo que ha dicho el núcleo; cuánto dura y qué suena lo lleva el director.
	import Apertura, { type Botin, type Grabado } from '#lib/caja/Apertura.svelte';
	import { saltaCon, tipoDeCaja } from '#lib/caja/apertura.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import type { Evento } from '#lib/nucleo/motor.ts';

	interface Props {
		abriendo: boolean;
		/** Los del golpe con el que se ha terminado la caja. */
		eventos?: readonly Evento[];
		/** Ya está abierta y no se mueve nada: se queda para leer lo que pone, y se sigue solo con el botón. */
		espera?: boolean;
		alSaltar: () => void;
	}

	let { abriendo, eventos = [], espera: quieta = false, alSaltar }: Props = $props();

	const camara = $derived(eventos.some(({ tipo }) => tipo === 'CamaraAbierta'));
	const entera = $derived(
		ajustes.valores.apertura === 'completa' &&
			(camara || eventos.some(({ tipo }) => tipo === 'CajaDistritoAbierta'))
	);
	const grabados = $derived<Grabado[]>(
		camara
			? (juego.indice?.distritos.flatMap(({ pestillo, nombre }) =>
					pestillo ? { texto: pestillo, distrito: nombre } : []
				) ?? [])
			: []
	);
	const enJuego = $derived(juego.vista?.en_juego);
	const cerradura = $derived(enJuego?.cerradura);
	const ruedas = $derived(cerradura?.tipo === 'Taquilla' ? cerradura.cifras : cerradura?.ruedas.length);
	/** Las llaves que ha pedido la caja: el nombre corto, el de su placa. */
	const conceptos = $derived.by(() => {
		if (cerradura?.tipo !== 'Ruedas') return [];
		const nombres = cerradura.llaves.flatMap(
			(id) => juego.indice?.conceptos.find((c) => c.id === id)?.llave ?? []
		);
		return [...new Set(nombres)];
	});
	const botin = $derived.by((): Botin | undefined => {
		if (!entera) return undefined;
		const ganado: Botin = { monedas: 0, insignias: [] };
		for (const e of eventos) {
			if (e.tipo === 'BotinCobrado') ganado.monedas += e.monedas + e.prima;
			else if (e.tipo === 'PestilloRetirado' && e.parada !== 'banco') {
				ganado.pestillo = { parada: e.parada, dorado: e.dorado };
			} else if (e.tipo === 'InsigniaConseguida') {
				const nombre = juego.motor.estuche().find((i) => i.id === e.logro)?.texto?.nombre;
				if (nombre) ganado.insignias?.push(nombre);
			}
		}
		return ganado;
	});

	// Se salta con cualquier tecla o tocando en cualquier sitio (K59). Se empieza a escuchar un momento después:
	// si no, la propia pulsación de «Girar la manivela» llegaría aquí y se la saltaría.
	$effect(() => {
		if (!abriendo || quieta) return;
		const oyentes = new AbortController();
		const { signal } = oyentes;
		const espera = setTimeout(() => {
			addEventListener('click', () => alSaltar(), { signal });
			addEventListener(
				'keydown',
				(e) => {
					// Una tecla que se ha quedado pulsada desde antes no cuenta: venía de «Girar la manivela».
					if (e.repeat || !saltaCon(e)) return;
					// Si no, la misma pulsación haría algo en la pantalla de después.
					e.preventDefault();
					alSaltar();
				},
				{ signal, capture: true }
			);
		});
		return () => {
			clearTimeout(espera);
			oyentes.abort();
		};
	});
</script>

<div class={['escena', { entera, camara }]} hidden={!abriendo}>
	<Apertura
		modo={ajustes.resuelto?.tema ?? 'noche'}
		movimiento={ajustes.resuelto?.movimiento ?? 'completo'}
		version={entera ? 'completa' : 'corta'}
		tipo={camara ? 'camara' : tipoDeCaja(enJuego?.caja?.clase)}
		{ruedas}
		{conceptos}
		{grabados}
		{botin}
		{abriendo}
	/>
	{#if abriendo}
		<p>
			<!-- svelte-ignore a11y_autofocus -->
			<button autofocus class="boton boton--secundario" onclick={quieta ? alSaltar : undefined}>
				{quieta ? 'Seguir' : 'Saltar la animación'}
			</button>
		</p>
	{/if}
</div>

<style>
	.escena {
		--alto-de-la-caja: calc(100dvh - 19rem);
	}
	p {
		display: flex;
		justify-content: center;
		max-width: none;
		margin: var(--esp-4) 0 0;
	}
	/* La completa tapa toda la pantalla, por encima de los paneles y por debajo de los avisos (plan 4.13.5). No
	   es un diálogo modal: dejaría muda la región en la que se anuncia lo que pasa. */
	.entera:not([hidden]) {
		position: fixed;
		inset: 0;
		z-index: 70;
		display: grid;
		align-content: center;
		overflow: hidden;
		padding: var(--esp-4);
		background: radial-gradient(ellipse at 50% 38%, var(--esmalte-alto), var(--esmalte) 70%);
		--ancho-de-la-caja: 35rem;
		--alto-de-la-caja: calc(100dvh - 17.5rem);
		animation: entrar var(--dur-base) var(--curva-salida) both;
	}
	/* La puerta de la cámara y sus quince pestillos: en estrecho, los nombres necesitan más sitio que el botín. */
	.entera.camara {
		container: apertura / inline-size;
		overflow: auto;
		--alto-de-la-caja: max(8rem, 100dvh - 36rem);
	}
	@media (min-width: 62rem) {
		.entera.camara {
			--alto-de-la-caja: calc(100dvh - 8rem);
			--ancho-de-la-caja: 38rem;
		}
	}
	@keyframes entrar {
		from {
			opacity: 0;
		}
	}
	.entera p {
		justify-content: end;
		/* Lo que mide la voluta de la esquina del marco. */
		padding-right: clamp(3.5rem, 14vmin, 6rem);
	}
</style>
