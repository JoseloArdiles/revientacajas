<script lang="ts" module>
	import type { TipoDeCaja } from './apertura.ts';

	export type TipoDibujado = Exclude<TipoDeCaja, 'caja-fuerte' | 'camara'>;

	/** El dibujo entero, el hueco de la puerta y la propia puerta, en las mismas unidades. */
	export const MEDIDAS = {
		hucha: { ancho: 480, alto: 440, hueco: [112, 132, 262, 214], puerta: 248, dial: [124, 116, 47] },
		distrito: { ancho: 480, alto: 600, hueco: [98, 140, 286, 364], puerta: 272, dial: [136, 142, 58] }
	} as const;

	/** Un filete con las esquinas en chaflán hacia dentro, a `d` del borde. */
	function filete(d: number, ancho: number, alto: number): string {
		const c = 9;
		const [r, b] = [ancho - d, alto - d];
		return `M${d + c} ${d}H${r - c}A${c} ${c} 0 0 0 ${r} ${d + c}V${b - c}A${c} ${c} 0 0 0 ${r - c} ${b}H${d + c}A${c} ${c} 0 0 0 ${d} ${b - c}V${d + c}A${c} ${c} 0 0 0 ${d + c} ${d}Z`;
	}
</script>

<script lang="ts">
	// La hucha y la caja del distrito, dibujadas: es lo que se ve si no llegan los fotogramas de su render, y la del
	// distrito hace también de caja fuerte. Llevan los mismos materiales: la chapa esmaltada, el latón y la luz de dentro.
	//
	// El cuerpo y lo de dentro son un SVG quieto. La puerta es una plancha con su grueso, que gira de verdad sobre
	// la bisagra con las transformaciones 3D de CSS: por delante lleva el dial y la manivela; por detrás, la
	// contrapuerta de latón.
	import type { Snippet } from 'svelte';
	import './materiales.css';

	interface Props {
		tipo: TipoDibujado;
		/** Los grados que está abierta la puerta. */
		grados: number;
		/** Lo que tarda en llegar a ellos, en milisegundos. Con 0 ya está. */
		tarda?: number;
		/** La manivela, girada. */
		girada?: boolean;
		/** «Reducidas»: en vez de girar, la puerta cerrada se desvanece sobre la abierta. */
		fundida?: boolean;
		/** El dial va en la puerta y se abre con ella. */
		dial: Snippet;
	}

	let { tipo, grados, tarda = 0, girada = false, fundida = false, dial }: Props = $props();

	const id = $props.id();
	const m = $derived(MEDIDAS[tipo]);
	const [x, y, w, h] = $derived(m.hueco);
	const [dialX, dialY, dialR] = $derived(m.dial);
	/** El SVG del dial mide 200 y su anillo, 95 de radio. */
	const lado = $derived((dialR * 200) / 95);
	const abierta = $derived(grados > 0);

	/** Los remaches del marco: `cuantos` repartidos de `a` a `b`. */
	const reparte = (a: number, b: number, cuantos: number) =>
		Array.from({ length: cuantos }, (_, i) => Math.round(a + ((b - a) * i) / (cuantos - 1)));
	const REMACHES = [
		...reparte(96, 384, 8).flatMap((cx) => [
			[cx, 123],
			[cx, 521]
		]),
		...reparte(160, 484, 9).flatMap((cy) => [
			[80, cy],
			[400, cy]
		])
	];
	/** Los lingotes, de abajo arriba: dónde está la esquina de cada uno. */
	const LINGOTES = [
		[206, 308],
		[254, 308],
		[302, 308],
		[230, 288],
		[278, 288],
		[254, 268]
	];
	/** Las pilas de monedas: dónde va cada una y cuántas tiene. */
	const PILAS = [
		[222, 7],
		[262, 11],
		[302, 5],
		[340, 8]
	];
</script>

{#snippet lingote(lx: number, ly: number)}
	<g transform="translate({lx} {ly})">
		<path d="M8 0H36L44 18H0Z" fill="var(--metal)" /><path d="M8 0H36L34 4H10Z" fill="var(--metal-luz)" />
		<path d="M36 0 44 18H38L33 4Z" fill="var(--metal-sombra)" />
	</g>
{/snippet}

{#snippet hoja(angulo: number, sale: boolean)}
	<div
		class={['hoja', sale && 'sale']}
		style:left="{(x / m.ancho) * 100}%"
		style:top="{(y / m.alto) * 100}%"
		style:width="{(m.puerta / m.ancho) * 100}%"
		style:height="{(h / m.alto) * 100}%"
		style:--grados="{-angulo}deg"
		style:--tarda="{tarda}ms"
	>
		<div class="cara detras"></div>
		<div class="canto">
			{#each [16, 50, 84] as alto (alto)}<i style:top="{alto}%"></i>{/each}
		</div>
		<div class="cara delante">
			<svg viewBox="0 0 {m.puerta} {h}" focusable="false">
				<rect width={m.puerta} height={h} rx="7" fill="url(#{id}-chapa)" />
				<rect class="filo" x="1.5" y="1.5" width={m.puerta - 3} height={h - 3} rx="6" />
				<!-- El panel, un escalón por encima, y sus filetes de pan de oro. -->
				<rect class="sombra" x="15" y="17" width={m.puerta - 26} height={h - 28} rx="6" />
				<rect x="13" y="13" width={m.puerta - 26} height={h - 26} rx="6" fill="url(#{id}-panel)" />
				<rect class="filo" x="14" y="14" width={m.puerta - 28} height={h - 28} rx="5" />
				<path class="filete" d={filete(23, m.puerta, h)} stroke-width="2" />
				<path class="filete" d={filete(28, m.puerta, h)} stroke-width=".9" />

				{#if tipo === 'distrito'}
					<g transform="translate(136 56)">
						<path class="sombra" d="M-77-13H77L83-7V13L77 19H-77L-83 13V-7Z" />
						<path d="M-77-17H77L83-11V11L77 17H-77L-83 11V-11Z" fill="url(#{id}-laton)" stroke="var(--metal-sombra)" />
						<circle cx="-73" r="2.4" class="agujero" /><circle cx="73" r="2.4" class="agujero" />
						<text y="4.8" font-size="13.5" letter-spacing=".9">FERRÁN Y CÍA.</text>
					</g>
					<!-- El volante: cinco brazos, porque cierra cinco cerraduras a la vez. -->
					<g transform="translate(136 268)">
						<g class="volante sombreado" class:girada>
							{#each { length: 5 }, i (i)}<path d="M0 0V-46" transform="rotate({i * 72})" />{/each}
							<circle r="32" />
						</g>
						<g class="volante" class:girada>
							<g stroke="var(--metal-sombra)" stroke-width="8">
								{#each { length: 5 }, i (i)}<path d="M0 0V-46" transform="rotate({i * 72})" />{/each}
								<circle r="32" />
							</g>
							<g stroke="var(--metal)" stroke-width="5">
								{#each { length: 5 }, i (i)}<path d="M0 0V-46" transform="rotate({i * 72})" />{/each}
								<circle r="32" />
							</g>
							{#each { length: 5 }, i (i)}
								<circle class="bola" cy="-48" r="6.5" transform="rotate({i * 72})" fill="url(#{id}-bola)" />
							{/each}
						</g>
						<circle class="bola" r="13" fill="url(#{id}-bola)" />
					</g>
					{#each [46, 226] as cx (cx)}
						<g transform="translate({cx} 268)">
							<circle class="bola" r="12" fill="url(#{id}-bola)" /><path class="agujero" d="M-3-2a3.6 3.6 0 1 1 6 0L4.5 7h-9Z" />
						</g>
					{/each}
				{:else}
					<g transform="translate(124 45)">
						<path d="M-56-10H56L61-5V5L56 10H-56L-61 5V-5Z" fill="url(#{id}-laton)" stroke="var(--metal-sombra)" />
						<circle cx="-53" r="1.9" class="agujero" /><circle cx="53" r="1.9" class="agujero" />
						<text y="3.6" font-size="10" letter-spacing=".5">FERRÁN Y CÍA.</text>
					</g>
					<!-- Una hucha no lleva volante: un tirador, que baja. -->
					<g transform="translate(206 116)">
						<g class="tirador" class:girada>
							<path class="sombra" d="M-1 5a7 7 0 0 1 14 0V45a7 7 0 0 1-14 0Z" />
							<path d="M-6.5 0a6.5 6.5 0 0 1 13 0V40a6.5 6.5 0 0 1-13 0Z" fill="url(#{id}-laton)" stroke="var(--metal-sombra)" />
						</g>
						<circle class="bola" r="10" fill="url(#{id}-bola)" />
					</g>
					<g transform="translate(42 116)">
						<circle class="bola" r="10.5" fill="url(#{id}-bola)" /><path class="agujero" d="M-2.6-2a3.2 3.2 0 1 1 5.2 0L4 6h-8Z" />
					</g>
				{/if}
			</svg>
			<div
				class="sitio-del-dial"
				style:left="{((dialX - lado / 2) / m.puerta) * 100}%"
				style:top="{((dialY - lado / 2) / h) * 100}%"
				style:width="{(lado / m.puerta) * 100}%"
			>
				{@render dial()}
			</div>
		</div>
	</div>
{/snippet}

<div class={['mueble', tipo]} aria-hidden="true">
	<svg class="cuerpo" viewBox="0 0 {m.ancho} {m.alto}" focusable="false">
		<defs>
			<linearGradient id="{id}-chapa" x2=".9" y2="1">
				<stop offset="0" stop-color="var(--chapa-luz)" />
				<stop offset=".22" stop-color="var(--chapa)" />
				<stop offset="1" stop-color="var(--chapa-sombra)" />
			</linearGradient>
			<linearGradient id="{id}-panel" x2=".7" y2="1">
				<stop offset="0" stop-color="var(--chapa-luz)" />
				<stop offset=".45" stop-color="var(--chapa)" />
				<stop offset="1" stop-color="color-mix(in oklab, var(--chapa), var(--chapa-sombra) 45%)" />
			</linearGradient>
			<linearGradient id="{id}-laton" x2="0" y2="1">
				<stop offset="0" stop-color="var(--metal-luz)" />
				<stop offset=".45" stop-color="var(--metal)" />
				<stop offset="1" stop-color="var(--metal-medio)" />
			</linearGradient>
			<radialGradient id="{id}-bola" cx=".34" cy=".28" r=".85">
				<stop offset="0" stop-color="var(--metal-luz)" />
				<stop offset=".45" stop-color="var(--metal)" />
				<stop offset="1" stop-color="var(--metal-sombra)" />
			</radialGradient>
			<radialGradient id="{id}-fondo" cx=".6" cy=".1" r="1">
				<stop offset="0" stop-color="var(--dentro-luz)" />
				<stop offset=".5" stop-color="var(--dentro)" />
				<stop offset="1" stop-color="var(--dentro-sombra)" />
			</radialGradient>
			<radialGradient id="{id}-suelo">
				<stop offset="0" stop-color="#000" stop-opacity=".42" />
				<stop offset="1" stop-color="#000" stop-opacity="0" />
			</radialGradient>
			<!-- La luz de la farola, arriba a la izquierda, sobre todo el cuerpo. -->
			<radialGradient id="{id}-farola" cx=".1" cy="0" r="1">
				<stop offset="0" stop-color="var(--luz-sodio)" stop-opacity=".34" />
				<stop offset=".6" stop-color="var(--luz-sodio)" stop-opacity="0" />
			</radialGradient>
		</defs>

		{#if tipo === 'distrito'}
			<ellipse cx="240" cy="584" rx="214" ry="14" fill="url(#{id}-suelo)" />
			{#each [92, 388] as cx (cx)}
				<path class="pata" d="M{cx - 20} 556H{cx + 20}L{cx + 13} 572A15 12 0 1 1 {cx - 13} 572Z" fill="url(#{id}-bola)" />
			{/each}
			<!-- El remate de arriba, con el medallón del distrito. -->
			<path d="M104 86C150 86 150 34 240 30S330 86 376 86Z" fill="url(#{id}-chapa)" />
			<path class="filete" d="M122 80C160 78 164 42 240 39S320 78 358 80" stroke-width="2" />
			<circle class="bola" cx="240" cy="62" r="17" fill="url(#{id}-bola)" />
			<path d="M240 50.500l3.400 7.200 7.900.9-5.900 5.300 1.600 7.800-7-3.900-7 3.900 1.600-7.800-5.900-5.300 7.900-.9Z" fill="var(--metal-sombra)" />
			<rect x="52" y="98" width="376" height="446" rx="14" fill="url(#{id}-chapa)" />
			<rect x="42" y="84" width="396" height="20" rx="6" fill="url(#{id}-panel)" />
			<rect x="42" y="540" width="396" height="20" rx="6" fill="url(#{id}-chapa)" />
			<path class="filete" d="M48 101H432M48 543H432" stroke-width="2.4" />
			<path class="canto-de-luz" d="M48 85.500H432M55 108V536M48 541.500H432" />
			<rect class="canto-de-sombra" x="68" y="112" width="344" height="420" rx="10" />
			{#each REMACHES as [cx, cy] (`${cx} ${cy}`)}<circle {cx} {cy} r="3.6" fill="url(#{id}-bola)" />{/each}
			<rect x="42" y="30" width="396" height="530" fill="url(#{id}-farola)" clip-path="url(#{id}-silueta)" />
			<clipPath id="{id}-silueta">
				<path d="M42 84H104C150 86 150 34 240 30S330 86 376 84H438V104H428V540H438V560H42V540H52V104H42Z" />
			</clipPath>
		{:else}
			<ellipse cx="240" cy="418" rx="190" ry="13" fill="url(#{id}-suelo)" />
			{#each [112, 368] as cx (cx)}<ellipse class="pata" {cx} cy="402" rx="20" ry="16" fill="url(#{id}-bola)" />{/each}
			<!-- El asa y, delante, la ranura con una moneda a medio entrar. -->
			<path class="asa" d="M176 88V64A24 24 0 0 1 200 40H280A24 24 0 0 1 304 64V88" />
			<path class="asa clara" d="M176 88V64A24 24 0 0 1 200 40H280A24 24 0 0 1 304 64V88" />
			<rect x="66" y="84" width="348" height="310" rx="38" fill="url(#{id}-chapa)" />
			<path class="canto-de-luz" d="M104 86H376M69 126V352" />
			<path class="filete" d="M104 97H376A25 25 0 0 1 401 122V356A25 25 0 0 1 376 381H104A25 25 0 0 1 79 356V122A25 25 0 0 1 104 97Z" stroke-width="2" />
			<path class="filete" d="M104 102H376A20 20 0 0 1 396 122V356A20 20 0 0 1 376 376H104A20 20 0 0 1 84 356V122A20 20 0 0 1 104 102Z" stroke-width=".9" />
			<circle class="bola" cx="240" cy="94" r="17" fill="url(#{id}-bola)" />
			<circle cx="240" cy="94" r="11.500" fill="none" stroke="var(--metal-sombra)" stroke-width="1.5" />
			<rect x="204" y="100" width="72" height="19" rx="6" fill="url(#{id}-laton)" stroke="var(--metal-sombra)" />
			<rect x="214" y="106" width="52" height="7" rx="3" fill="var(--hueco)" />
			<rect x="66" y="84" width="348" height="310" rx="38" fill="url(#{id}-farola)" />
		{/if}

		<!-- El hueco de la puerta y lo que guarda. -->
		<rect class="marco-del-hueco" x={x - 5} y={y - 5} width={w + 10} height={h + 10} rx="11" />
		<rect {x} {y} width={w} height={h} rx="7" fill={abierta ? `url(#${id}-fondo)` : 'var(--hueco)'} />
		{#if abierta}
			{#if tipo === 'distrito'}
				<path class="junta" d="M{x + w - 16} {y}V{y + h}M{x} {y + 14}H{x + w}" />
				<rect class="balda" {x} y="326" width={w} height="10" />
				{#each LINGOTES as [lx, ly] (`${lx} ${ly}`)}{@render lingote(lx!, ly!)}{/each}
				<rect {x} y="336" width={w} height={y + h - 336} class="bajo" />
				{#each [352, 424] as cy (cy)}
					<rect class="cajon" x={x + 34} y={cy} width={w - 62} height="60" rx="5" />
					<circle class="bola" cx={x + 34 + (w - 62) / 2} cy={cy + 30} r="6" fill="url(#{id}-bola)" />
				{/each}
			{:else}
				<path class="junta" d="M{x + w - 14} {y}V{y + h}M{x} {y + 12}H{x + w}" />
				<rect class="balda" {x} y={y + h - 22} width={w} height="22" />
				{#each PILAS as [cx, cuantas] (cx)}
					{#each { length: cuantas! }, i (i)}
						<g transform="translate({cx! + (i % 3) - 1} {y + h - 26 - i * 9})">
							<path d="M-18-3V3A18 6 0 0 0 18 3V-3Z" fill="var(--metal-medio)" stroke="var(--metal-sombra)" stroke-width=".8" />
							<ellipse cy="-3" rx="18" ry="6" fill={i === cuantas! - 1 ? 'var(--metal-luz)' : 'var(--metal)'} stroke="var(--metal-sombra)" stroke-width=".8" />
						</g>
					{/each}
				{/each}
			{/if}
		{/if}
	</svg>

	<div class="fondo-3d">
		{@render hoja(grados, false)}
		{#if fundida}{@render hoja(0, true)}{/if}
	</div>

	<!-- Los goznes, delante de la puerta: son del cuerpo y no se mueven. -->
	<svg class="cuerpo goznes" viewBox="0 0 {m.ancho} {m.alto}" focusable="false">
		{#each [y + h * 0.14, y + h * 0.7] as cy (cy)}
			<g transform="translate({x - 7} {cy})">
				<rect class="sombra" x="1" y="4" width="13" height={h * 0.16} rx="4" />
				<rect x="-3" width="13" height={h * 0.16} rx="4" fill="url(#{id}-gozne)" stroke="var(--metal-sombra)" />
				<circle class="bola" cx="3.5" cy="-2" r="4.500" fill="url(#{id}-bola)" />
				<circle class="bola" cx="3.5" cy={h * 0.16 + 2} r="4.500" fill="url(#{id}-bola)" />
			</g>
		{/each}
		<defs>
			<linearGradient id="{id}-gozne">
				<stop offset="0" stop-color="var(--metal-medio)" /><stop offset=".35" stop-color="var(--metal-luz)" />
				<stop offset="1" stop-color="var(--metal-sombra)" />
			</linearGradient>
		</defs>
	</svg>
</div>

<style>
	.mueble {
		position: relative;
		/* La luz de dentro: de noche, sodio; de día, la de una ventana. La cambia quien la usa. */
		--dentro: color-mix(in oklab, var(--luz-sodio), black 44%);
		--dentro-luz: color-mix(in oklab, var(--luz-sodio), white 18%);
		--dentro-sombra: color-mix(in oklab, var(--luz-sodio), black 74%);
	}
	:global(.modo-dia) .mueble {
		--dentro: color-mix(in oklab, var(--marfil-esfera), black 36%);
		--dentro-luz: color-mix(in oklab, var(--marfil-esfera), white 25%);
		--dentro-sombra: color-mix(in oklab, var(--marfil-esfera), black 66%);
	}
	svg {
		display: block;
		width: 100%;
		height: auto;
		overflow: visible;
	}
	.goznes {
		position: absolute;
		inset: 0;
		z-index: 2;
	}
	.filete {
		fill: none;
		stroke: var(--pan-de-oro);
	}
	.filo {
		fill: none;
		stroke: rgb(255 255 255 / 0.2);
		stroke-width: 1.4;
	}
	.sombra {
		fill: rgb(0 0 0 / 0.34);
	}
	.canto-de-luz {
		fill: none;
		stroke: rgb(255 255 255 / 0.24);
		stroke-width: 2;
		stroke-linecap: round;
	}
	.canto-de-sombra {
		fill: none;
		stroke: rgb(0 0 0 / 0.3);
		stroke-width: 1.5;
	}
	.bola {
		stroke: rgb(0 0 0 / 0.4);
		stroke-width: 0.8;
	}
	.pata {
		stroke: rgb(0 0 0 / 0.35);
	}
	.asa {
		fill: none;
		stroke: var(--metal-sombra);
		stroke-width: 13;
	}
	.asa.clara {
		stroke: var(--metal);
		stroke-width: 8;
	}
	.agujero {
		fill: var(--hueco);
	}
	text {
		fill: var(--tinta-esfera);
		font-family: var(--fuente-titulos);
		font-weight: 700;
		text-anchor: middle;
	}
	.marco-del-hueco {
		fill: var(--hueco);
		stroke: rgb(255 255 255 / 0.16);
	}
	.junta {
		fill: none;
		stroke: rgb(0 0 0 / 0.24);
		stroke-width: 1.4;
	}
	.balda {
		fill: color-mix(in oklab, var(--baquelita), var(--luz-sodio) 26%);
	}
	.bajo {
		fill: var(--dentro-sombra);
	}
	.cajon {
		fill: var(--chapa);
		stroke: rgb(0 0 0 / 0.55);
		stroke-width: 1.5;
	}

	/* --- La puerta ------------------------------------------------------------------------------------- */
	.fondo-3d {
		position: absolute;
		inset: 0;
		z-index: 1;
		perspective: 68rem;
		perspective-origin: 62% 42%;
	}
	.hoja {
		position: absolute;
		transform-origin: 0 50%;
		transform-style: preserve-3d;
		transform: rotateY(var(--grados));
		transition: transform var(--tarda) var(--curva-mecanica);
		--grueso: 1.5rem;
	}
	.sale {
		animation: salir var(--dur-base) linear both;
	}
	@keyframes salir {
		to {
			opacity: 0;
		}
	}
	.cara {
		position: absolute;
		inset: 0;
		backface-visibility: hidden;
	}
	.cara svg {
		height: 100%;
	}
	/* La contrapuerta: latón cepillado con su marco de chapa. */
	.detras {
		border: 0.9rem solid var(--chapa-sombra);
		border-radius: 7px;
		background:
			linear-gradient(90deg, rgb(0 0 0 / 0.5), transparent 30%, rgb(255 255 255 / 0.2) 70%, transparent),
			var(--metal-medio);
		box-shadow: inset 0 0 0 2px rgb(0 0 0 / 0.4);
		transform: translateZ(calc(-1 * var(--grueso))) rotateY(180deg);
	}
	/* El grueso de la plancha, con los tres agujeros por los que han salido los pestillos. */
	.canto {
		position: absolute;
		inset: 0 0 0 auto;
		width: var(--grueso);
		background: linear-gradient(90deg, var(--chapa-sombra), var(--chapa) 60%, var(--chapa-luz));
		transform-origin: 100% 50%;
		transform: rotateY(-90deg);
	}
	.canto i {
		position: absolute;
		left: 50%;
		width: 0.7rem;
		aspect-ratio: 1;
		border-radius: 50%;
		background: var(--metal);
		box-shadow: inset 0 1px 3px rgb(0 0 0 / 0.7);
		translate: -50% -50%;
	}
	.sitio-del-dial {
		position: absolute;
		aspect-ratio: 1;
	}
	.volante {
		fill: none;
		stroke-linecap: round;
		transition: transform var(--dur-media) var(--curva-mecanica);
	}
	.volante.girada {
		transform: rotate(72deg);
	}
	/* La sombra se aparta siempre hacia el mismo lado: gira ella, no el sitio donde cae. */
	.sombreado {
		stroke: rgb(0 0 0 / 0.32);
		stroke-width: 8;
		transform: translate(4px, 7px) rotate(0deg);
	}
	.sombreado.girada {
		transform: translate(4px, 7px) rotate(72deg);
	}
	.tirador {
		transition: transform var(--dur-media) var(--curva-mecanica);
	}
	.tirador.girada {
		transform: rotate(62deg);
	}
	:global(:root[data-movimiento='reducido']) :is(.volante, .tirador) {
		transition: none;
	}
</style>
