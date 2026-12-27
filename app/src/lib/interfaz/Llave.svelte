<script lang="ts">
	// La llave de un concepto (CMP-07, ART-U14). Dice dos cosas a la vez (canon K66):
	//
	// - la **talla**, cuánto se domina: en bruto (hierro, sin dientes), tallada (de 1 a 3 dientes), pulida (latón
	//   con brillo) y consolidada (la cabeza maciza, con el grabado de su distrito);
	// - el **óxido**, si toca repasarla: puntitos en la punta, manchas o manchas grandes, siempre con grano.
	//
	// Y una estrellita en la cabeza si estuvo pulida alguna vez, que no se pierde nunca. Cada estado cambia la
	// forma, no solo el color. No se balancea nunca.
	import '#lib/caja/materiales.css';
	import type { Talla, VistaLlave } from '#lib/nucleo/motor.ts';
	import { comoEstaLaLlave, frases } from '#lib/textos.ts';

	type Oxido = VistaLlave['oxido'];

	interface Props {
		talla: Talla;
		/** De 0 a 3. Solo cuentan los de la tallada: las pulidas tienen siempre los tres. */
		dientes?: number;
		oxido?: Oxido;
		estuvoPulida?: boolean;
		/** En píxeles con el texto a su tamaño: crece con él. */
		tam?: 48 | 24 | 16;
		/** Lo que se graba en la consolidada: el número de su parada. A 48 px, que es donde se lee. */
		grabado?: string | number;
		/** El nombre del concepto, para decirlo todo junto: «Préstamos: tallada, 2 de 3 dientes. Óxido leve». */
		nombre?: string;
		/** Lo que significa ya está escrito al lado: el lector de pantalla se la salta. */
		muda?: boolean;
		/** Llena su sitio, mida lo que mida. `tam` dice entonces solo cuánto detalle lleva. */
		llena?: boolean;
		/** El óxido que se le acaba de quitar: se ve irse con una pasada de lija (plan 3.7.3). */
		lijada?: Oxido;
	}

	let {
		talla,
		dientes = 0,
		oxido = 'ninguno',
		estuvoPulida = false,
		tam = 48,
		grabado,
		nombre,
		muda = false,
		llena = false,
		lijada = 'ninguno'
	}: Props = $props();

	const id = $props.id();
	const OXIDOS: Record<Oxido, string | null> = {
		ninguno: null,
		leve: 'Óxido leve',
		medio: 'Óxido medio',
		fuerte: 'Óxido fuerte'
	};
	const cuantos = $derived(talla === 'en_bruto' ? 0 : talla === 'tallada' ? dientes : 3);
	const brilla = $derived(talla === 'pulida' || talla === 'consolidada');
	const estado = $derived(comoEstaLaLlave(talla, dientes));
	const texto = $derived(
		frases(
			nombre ? `${nombre}: ${estado}` : estado.charAt(0).toLocaleUpperCase('es') + estado.slice(1),
			OXIDOS[oxido],
			estuvoPulida && !brilla ? 'Estuvo pulida' : null
		)
	);

	// La llave se dibuja tumbada, con el centro del ojal en el 0, y se gira entera: en diagonal es más larga y
	// los dientes se distinguen también a 16 px.
	const DIENTES = ['M35 4V13H40V4Z', 'M28 4V11H33V4Z', 'M21 4V13.5H26V4Z'];
	const CABEZA = 'M0-12A12 12 0 0 1 11-4.8H14.5V-6.2H18V-3.6H41.5L44 0 41.5 3.6H18V6.2H14.5V4.8H11A12 12 0 1 1 0-12Z';
	const OJAL = 'M0-5.6A5.6 5.6 0 1 0 0 5.6 5.6 5.6 0 1 0 0-5.6Z';
	const ESTRELLA = 'M0-4.2 1.2-1.4 4.2-1.3 1.9.6 2.7 3.6 0 1.9-2.7 3.6-1.9.6-4.2-1.3-1.2-1.4Z';

	/** Manchas de óxido: siempre las mismas y en el mismo sitio, para que la llave se reconozca. */
	const MANCHAS: Record<Exclude<Oxido, 'ninguno'>, string> = {
		leve: 'M38-4.5h7v9h-5l-1-3 1.5-2Z',
		medio: 'M37-4.5h8v9h-6l-2-3 2-2.5ZM22-4l6-.5 2 2-2.5 3.5-5-1ZM-9-9l6-3 2 3.5-4 3-1 4-5-1Z',
		fuerte:
			'M33-4.5h12v18H33l1.5-6-2.5-4 2-3ZM17-7l11 2 2 5-3 5 1 9-6-.5-1-6-5-3.5ZM-12-7l7-5.5 5 1 3 5-6 2.5-1.5 5L-8 7l-5-5ZM3 5l5-2 4 3-4 6-6-.5Z'
	};
	/** El grano: puntos sueltos que se ven aunque no se distinga el color. */
	const GRANO: Record<Exclude<Oxido, 'ninguno'>, string> = {
		leve: 'M39.5-2v.01M42 .8v.01M36.6 1.6v.01M34.2-1.4v.01',
		medio:
			'M39.5-2v.01M42 .8v.01M36.6 1.6v.01M34.2-1.4v.01M24.5-1.8v.01M27-.4v.01M23 1.6v.01M30.5 1.6v.01M-6.5-8v.01M-9-4v.01M-4.4-10v.01',
		fuerte:
			'M39.5-2v.01M42 .8v.01M36.6 1.6v.01M37.5 8v.01M38 11v.01M34.4-1.4v.01M24.5-1.8v.01M27-.4v.01M23 1.6v.01M20-4v.01M24 8v.01M23 11v.01M30.5 1.6v.01M-6.5-8v.01M-9-4v.01M-4.4-10v.01M-9.4 1.4v.01M0-9v.01M6.8 6.4v.01M4.4 9v.01M9 4.4v.01'
	};
	// Una llave de 16 px con todo lo que tiene la de 48 sería un borrón: se queda con la forma.
	const fino = $derived(tam === 48);
</script>

<span class="llave" style:width={llena ? '100%' : `${tam / 16}rem`}>
	<svg
		class={[talla, `t${tam}`]}
		viewBox="0 0 48 48"
		aria-hidden="true"
		focusable="false"
		data-talla={talla}
		data-oxido={oxido}
	>
		<defs>
			<clipPath id="{id}-forma">
				<path d={CABEZA} />
				{#each DIENTES.slice(0, cuantos) as diente (diente)}<path d={diente} />{/each}
			</clipPath>
			{#if lijada !== 'ninguno'}
				<!-- Lo que queda por lijar: se va estrechando hacia la cabeza, por delante de la lija. -->
				<clipPath id="{id}-queda"><rect class="queda" x="-16" y="-16" width="64" height="34" /></clipPath>
			{/if}
			<linearGradient id="{id}-metal" gradientUnits="userSpaceOnUse" x1="0" y1="-12" x2="0" y2="13">
				<stop offset="0" stop-color="var(--claro)" />
				<stop offset=".48" stop-color="var(--medio)" />
				<stop offset="1" stop-color="var(--oscuro)" />
			</linearGradient>
		</defs>
		<g transform="translate(12.6 13.2) rotate(41) scale(.93)">
			<!-- El contorno va debajo y del color del texto: de día, el latón solo no se vería (1,39:1). -->
			<g class="contorno">
				<path d={CABEZA} />
				{#each DIENTES.slice(0, cuantos) as diente (diente)}<path d={diente} />{/each}
			</g>
			<g fill="url(#{id}-metal)">
				<path d={CABEZA} />
				{#each DIENTES.slice(0, cuantos) as diente (diente)}<path d={diente} />{/each}
			</g>

			{#if fino}
				<path class="canto" d="M-9.4-5.6A11 11 0 0 1 8.6-6.4M18.5-2.5H40.6" />
				<path class="hendidura" d="M16.2-5.6V5.6" />
				{#if talla !== 'en_bruto'}<path class="hendidura" d="M20 1.2H40" />{/if}
			{/if}

			{#if talla === 'consolidada'}
				<!-- Cabeza maciza: un medallón con el grabado del distrito. -->
				<circle class="medallon" r={fino ? 8.4 : 7} />
				{#if fino && grabado !== undefined}
					<text class="grabado" transform="rotate(-41)" y="3.6">{grabado}</text>
				{:else}
					<path class="rayos" d="M0-5.4V5.4M-5.4 0H5.4M-3.8-3.8 3.8 3.8M3.8-3.8-3.8 3.8" />
				{/if}
			{:else}
				<path class="ojal" d={OJAL} />
			{/if}

			{#if oxido !== 'ninguno'}
				<g clip-path="url(#{id}-forma)">
					<path class="mancha" d={MANCHAS[oxido]} />
					<path class="grano" d={GRANO[oxido]} />
				</g>
			{/if}

			{#if lijada !== 'ninguno'}
				<g class="se-va" clip-path="url(#{id}-queda)">
					<g clip-path="url(#{id}-forma)">
						<path class="mancha" d={MANCHAS[lijada]} />
						<path class="grano" d={GRANO[lijada]} />
					</g>
				</g>
				<g class="lija">
					<rect x="-5" y="-15" width="13" height="31" rx="1.5" />
					<path d="M-2-11v.01M3-8v.01M-1-4v.01M5-2v.01M1 2v.01M-2 7v.01M4 6v.01M1 12v.01M5-12v.01M5 11v.01" />
				</g>
			{/if}

			{#if brilla}
				<!-- El brillo del pulido: dos destellos en la cabeza y uno a lo largo de la caña. -->
				<path class="brillo" d="M-9.2-3.4A9.8 9.8 0 0 1-3.4-9.2M21-1.9H33" />
			{/if}
		</g>
		{#if brilla && tam !== 16}
			<path class="destello" d="M33 5.5q.6 4.4 5 5-4.4.6-5 5-.6-4.4-5-5 4.4-.6 5-5Z" />
		{/if}
		{#if estuvoPulida}
			<!-- Clavada al borde de la cabeza. En pequeño, más grande: si no, sería un punto. -->
			<g class="estrella" transform={fino ? 'translate(9 31) scale(1.25)' : 'translate(10 36) scale(1.9)'}>
				<circle r="5.6" /><path d={ESTRELLA} />
			</g>
		{/if}
	</svg>
	{#if !muda}<span class="solo-lector">{texto}</span>{/if}
</span>

<style>
	.llave {
		position: relative;
		display: inline-block;
		flex: none;
	}
	svg {
		display: block;
		width: 100%;
		height: auto;
		overflow: visible;
		--claro: var(--metal-claro);
		--medio: var(--metal-medio);
		--oscuro: var(--metal-sombra);
	}
	/* En bruto: hierro mate, sin un solo brillo. */
	.en_bruto {
		--claro: var(--hierro-claro);
		--medio: var(--hierro);
		--oscuro: var(--hierro-sombra);
	}
	.pulida,
	.consolidada {
		--claro: var(--metal-luz);
		--medio: var(--metal);
		--oscuro: var(--metal-medio);
	}
	.contorno {
		fill: var(--texto);
		stroke: var(--texto);
		stroke-width: 3;
		stroke-linejoin: round;
	}
	/* Vale 1,5 px a cada lado de la llave, también en pequeño. */
	.t24 .contorno {
		stroke-width: 5;
	}
	.t16 .contorno {
		stroke-width: 6;
	}
	.ojal {
		fill: var(--esmalte);
		stroke: var(--texto);
		stroke-width: 1.6;
	}
	.t24 .ojal,
	.t16 .ojal {
		stroke-width: 2.6;
	}
	.canto {
		fill: none;
		stroke: rgb(255 255 255 / 0.5);
		stroke-width: 1;
		stroke-linecap: round;
	}
	.hendidura {
		fill: none;
		stroke: rgb(0 0 0 / 0.4);
		stroke-width: 1.1;
		stroke-linecap: round;
	}
	.brillo {
		fill: none;
		stroke: rgb(255 255 255 / 0.9);
		stroke-width: 2;
		stroke-linecap: round;
	}
	.t16 .brillo {
		stroke-width: 3;
	}
	.destello {
		fill: var(--laton);
	}
	.medallon {
		fill: var(--tinta-esfera);
		stroke: var(--metal-luz);
		stroke-width: 1.2;
	}
	.rayos {
		stroke: var(--metal-claro);
		stroke-width: 1.5;
		stroke-linecap: round;
	}
	.t24 .rayos,
	.t16 .rayos {
		stroke-width: 2.4;
	}
	.grabado {
		fill: var(--metal-claro);
		font: 700 10px var(--fuente-titulos);
		text-anchor: middle;
	}
	.mancha {
		fill: var(--herrumbre);
		opacity: 0.88;
	}
	.grano {
		fill: none;
		stroke: color-mix(in oklab, var(--herrumbre), black 52%);
		stroke-width: 1.5;
		stroke-linecap: round;
	}
	.t24 .grano,
	.t16 .grano {
		stroke-width: 2.6;
	}
	/* La pasada: 400 ms de la punta a la cabeza, con el papel por delante de lo que ya brilla. */
	.queda {
		transform-origin: -16px 0;
		animation: queda 400ms linear both;
	}
	.se-va {
		animation: se-va 400ms step-end both;
	}
	.lija {
		animation: lija 400ms linear both;
	}
	.lija rect {
		fill: #a9825a;
		stroke: #4a3218;
		stroke-width: 1.4;
	}
	.lija path {
		fill: none;
		stroke: #4a3218;
		stroke-width: 1.8;
		stroke-linecap: round;
	}
	@keyframes queda {
		to {
			transform: scaleX(0);
		}
	}
	@keyframes se-va {
		to {
			opacity: 0;
		}
	}
	@keyframes lija {
		from {
			transform: translateX(46px);
		}
		90% {
			opacity: 1;
		}
		to {
			transform: translateX(-16px);
			opacity: 0;
		}
	}
	/* Con menos movimiento, el óxido se funde y ya está. */
	:global(:root:not([data-movimiento='completo'])) .queda {
		animation: none;
	}
	:global(:root:not([data-movimiento='completo'])) .se-va {
		animation: se-va 120ms linear both;
	}
	:global(:root:not([data-movimiento='completo'])) .lija {
		display: none;
	}
	.estrella circle {
		fill: var(--tinta-esfera);
		stroke: var(--metal-claro);
		stroke-width: 0.9;
	}
	.estrella path {
		fill: var(--metal-claro);
	}
</style>
