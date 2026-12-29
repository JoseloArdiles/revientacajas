<script lang="ts">
	// El aro de una parada con sus llaves colgando, sobre la mesa (plan 3.7.6). El aro es la anilla que se lleve puesta.
	// Pasa por el ojal de cada llave: llega por detrás de su cabeza, sale por el agujero y se va por delante.
	//
	// Las estrellitas de las que estuvieron pulidas se quedan en la lista: aquí se pisarían unas a otras.
	//
	// Es un dibujo: con el teclado y con el lector de pantalla, las llaves se eligen en la lista de al lado. Con el
	// puntero, además, se puede tocar la llave.
	import Anilla from '#lib/coleccion/Anilla.svelte';
	import { CENTRO, RADIO } from '#lib/coleccion/anillas.ts';
	import Llave from '#lib/interfaz/Llave.svelte';
	import type { VistaLlave } from '#lib/nucleo/motor.ts';

	interface Props {
		/** Cuál de las anillas del catálogo. */
		anilla: string;
		llaves: VistaLlave[];
		/** Lo que pone en la chapa que cuelga en medio. */
		chapa: string;
		elegida?: string;
		alElegir: (concepto: string) => void;
	}

	let { anilla, llaves, chapa, elegida, alElegir }: Props = $props();

	// Todo se mide en radios del aro, y se coloca en tantos por ciento: así crece con su sitio.
	const LADO = 0.8;
	/** De la llave, dónde está el centro del ojal, y hacia dónde apunta sin girarla. Ver `Llave.svelte`. */
	const OJAL = { x: 12.6 / 48, y: 13.2 / 48 };
	const APUNTA = 41;
	/** Del ojal a la punta, y el grueso de media cabeza. */
	const LARGO = LADO * 0.86;
	const CABEZA = LADO * 0.25;
	/** Las consolidadas tienen la cabeza maciza: cuelgan del borde. */
	const FUERA = LADO * 0.15;

	/** Entre una y la siguiente, en grados: lo que mide una cabeza, para que no se pisen. */
	const PASO = 21;
	/** Lo que ocupan, desde el centro del ojal, el agujero y la cabeza entera. */
	const AGUJERO = 5;
	const HASTA_EL_BORDE = 10.5;

	const enRadianes = (grados: number) => (grados * Math.PI) / 180;

	/** Repartidas alrededor del punto más bajo. Hasta nueve caben sin subir de la mitad; con más, van dando la vuelta. */
	const puestas = $derived.by(() => {
		const paso = Math.min(PASO, 340 / llaves.length);
		return llaves.map((llave, i) => {
			const angulo = 90 + (i - (llaves.length - 1) / 2) * -paso;
			const lejos = 1 + (llave.talla === 'consolidada' ? FUERA : 0);
			const x = Math.cos(enRadianes(angulo));
			const y = Math.sin(enRadianes(angulo));
			return { llave, angulo, x: x * lejos, y: y * lejos, arriba: y * (lejos + LARGO) };
		});
	});
	const MEDIO = 1 + LARGO + FUERA;
	/** Con pocas llaves, por encima del aro no hay nada: se recorta. */
	const techo = $derived(Math.min(-1.2, ...puestas.map((p) => p.arriba - CABEZA)));
	const alto = $derived(MEDIO - techo);
	const enTantos = (cuanto: number, de: number) => `${((cuanto / de) * 100).toFixed(2)}%`;

	const tramos = $derived(
		puestas.map(({ angulo, llave }): [number, number] =>
			llave.talla === 'consolidada'
				? [angulo - 3, angulo + 3]
				: [angulo - AGUJERO, angulo + HASTA_EL_BORDE]
		)
	);

	function tocar(e: MouseEvent) {
		const cual = e.target instanceof Element && e.target.closest<HTMLElement>('[data-llave]')?.dataset.llave;
		if (cual) alElegir(cual);
	}
</script>

<!-- El clic es un atajo para el puntero: los botones son los de la lista. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="aro" aria-hidden="true" style:aspect-ratio="{2 * MEDIO} / {alto}" onclick={tocar}>
	{#snippet elAro(cuales?: [number, number][])}
		<span
			class="anilla"
			style:width={enTantos((2 * CENTRO) / RADIO, 2 * MEDIO)}
			style:top={enTantos(-techo - CENTRO / RADIO, alto)}
		>
			<Anilla id={anilla} tramos={cuales} />
		</span>
	{/snippet}

	{@render elAro()}
	<span class="chapa" style:top={enTantos(-techo, alto)}>{chapa}</span>
	{#each puestas as { llave, angulo, x, y } (llave.concepto)}
		<span
			class={['llave', { elegida: llave.concepto === elegida }]}
			data-llave={llave.concepto}
			style:width={enTantos(LADO, 2 * MEDIO)}
			style:left={enTantos(MEDIO + x - LADO * OJAL.x, 2 * MEDIO)}
			style:top={enTantos(y - techo - LADO * OJAL.y, alto)}
			style:transform-origin="{OJAL.x * 100}% {OJAL.y * 100}%"
			style:rotate="{(angulo - APUNTA).toFixed(1)}deg"
		>
			<Llave
				talla={llave.talla}
				dientes={llave.dientes}
				oxido={llave.oxido}
				muda
				llena
			/>
		</span>
	{/each}
	{@render elAro(tramos)}
</div>

<style>
	/* Acompaña a la lista mientras se baja por ella. */
	.aro {
		position: sticky;
		top: var(--esp-4);
		container-type: inline-size;
		width: min(100%, 15rem);
		margin-inline: auto;
	}
	.anilla {
		position: absolute;
		left: 50%;
		translate: -50% 0;
		pointer-events: none;
	}
	.llave {
		position: absolute;
		pointer-events: none;
	}
	/* Se toca el dibujo, no su cuadro: los de las de al lado se pisan. */
	.llave :global(path) {
		pointer-events: auto;
		cursor: pointer;
	}
	.elegida {
		scale: 1.14;
		filter: drop-shadow(0 0 3px var(--laton)) drop-shadow(0 0 1px var(--laton));
	}
	/* Una chapita de esmalte con el número de su parada. */
	.chapa {
		position: absolute;
		left: 50%;
		display: grid;
		place-items: center;
		width: 17%;
		aspect-ratio: 1;
		translate: -50% -50%;
		border-radius: 50%;
		background: var(--marfil-esfera);
		box-shadow:
			0 0 0 2px var(--placa),
			0 0 0 3px var(--placa-canto);
		color: var(--tinta-esfera);
		font-family: var(--fuente-titulos);
		font-size: 7.5cqi;
		font-weight: 700;
		line-height: 1;
	}
</style>
