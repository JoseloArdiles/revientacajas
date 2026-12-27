<script lang="ts">
	// La puerta de la cámara del Banco Central (plan 4.4.1): el objeto que se recuerda del juego. Alrededor, sus 15
	// pestillos, uno por parada: echado, el pasador de hierro cruza la junta; retirado, se ha metido en la puerta y
	// por el hueco sale la luz de dentro; dorado, además es de pan de oro. La aguja del dial apunta al menú.
	//
	// Está dibujada entera, sin imágenes. Son dos dibujos, el cerco empotrado en la pared y la hoja que gira, para que
	// también se la vea abrirse: los pestillos se retiran uno detrás de otro y la hoja gira sobre su bisagra. Es de
	// adorno: quien la usa escribe debajo cuántos van.
	import '#lib/caja/materiales.css';
	import { esmalteDe, puesto } from '#lib/coleccion/puesto.svelte.ts';
	import type { VistaPartida } from '#lib/nucleo/motor.ts';

	interface Props {
		/** Sin partida, todos echados. */
		vista?: VistaPartida;
		/** Se ha tocado la esfera del dial: en el cero, o en otro sitio. */
		alTocarElDial?: (enElCero: boolean) => void;
		/** Todos echados o todos retirados, diga lo que diga la partida: es como están mientras se abre. */
		todos?: 'echado' | 'retirado';
		/** La hoja, girada del todo. Sin decirlo, es una puerta que no se abre. */
		abierta?: boolean;
		/** Lo que dura cada cosa, en milisegundos. Sin esto, ya está todo en su sitio. */
		tarda?: { dial: number; entrePestillos: number; puerta: number };
		/** La aguja del dial, en el cero. */
		alCero?: boolean;
	}
	let { vista, alTocarElDial, todos, abierta, tarda, alCero = false }: Props = $props();

	const id = $props.id();
	/**
	 * Lo que mide, para la perspectiva de la hoja. Con `cqw`, Chrome la cambiaba a mitad del giro: la hoja daba un estirón.
	 */
	let ancho = $state(0);
	const pestillos = $derived(
		Array.from({ length: 15 }, (_, i) => {
			const pestillo = todos ?? vista?.paradas.find((p) => p.parada === i + 1)?.pestillo;
			return !pestillo || pestillo === 'ninguno' ? 'echado' : pestillo;
		})
	);
	/** El centro del dial, su radio, y el del dedo alrededor del cero, en las medidas del dibujo. */
	const DIAL = { x: 300, y: 302, radio: 106, cero: 242, dedo: 30 };
	function tocada(e: MouseEvent & { currentTarget: HTMLElement }) {
		if (abierta) return;
		const { left, top, width } = e.currentTarget.getBoundingClientRect();
		const x = ((e.clientX - left) * 600) / width;
		const y = ((e.clientY - top) * 600) / width;
		if (Math.hypot(x - DIAL.x, y - DIAL.y) > DIAL.radio) return;
		alTocarElDial?.(Math.hypot(x - DIAL.x, y - DIAL.cero) <= DIAL.dedo);
	}
	const NUMEROS = Array.from({ length: 10 }, (_, i) => i * 10);
	/** Las planchas que hacen el grueso de la hoja, de atrás adelante. */
	const PLANCHAS = [6, 5, 4, 3, 2, 1];
</script>

{#snippet cerradero()}
	<rect class="caja" x="281" y="26" width="38" height="70" rx="5" />
	<rect class="hueco" x="286" y="31" width="28" height="60" rx="3" />
{/snippet}

<!-- Con el teclado, lo mismo lo hace la tecla 0 en la portada. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	class={['puerta-camara', { abierta, 'se-mueve': tarda, 'al-cero': alCero }]}
	aria-hidden="true"
	onclick={tocada}
	bind:clientWidth={ancho}
	style:--ancho="{ancho || 480}px"
	style:--dial="{tarda?.dial ?? 0}ms"
	style:--entre="{tarda?.entrePestillos ?? 0}ms"
	style:--giro="{tarda?.puerta ?? 0}ms"
>
	<svg viewBox="0 0 600 600" focusable="false">
		<defs>
			<linearGradient id="{id}-chapa" x1=".15" y1="0" x2=".85" y2="1">
				<stop offset="0" stop-color="var(--chapa-luz)" /><stop offset=".3" stop-color="var(--chapa)" />
				<stop offset="1" stop-color="var(--chapa-sombra)" />
			</linearGradient>
			<linearGradient id="{id}-laton" x1=".15" y1="0" x2=".85" y2="1">
				<stop offset="0" stop-color="var(--metal-luz)" /><stop offset=".3" stop-color="var(--metal)" />
				<stop offset=".62" stop-color="var(--metal-medio)" /><stop offset=".8" stop-color="var(--metal-claro)" />
				<stop offset="1" stop-color="var(--metal-medio)" />
			</linearGradient>
			<linearGradient id="{id}-hierro">
				<stop offset="0" stop-color="var(--hierro-sombra)" /><stop offset=".35" stop-color="var(--hierro-luz)" />
				<stop offset=".7" stop-color="var(--hierro)" /><stop offset="1" stop-color="var(--hierro-sombra)" />
			</linearGradient>
			<linearGradient id="{id}-dorado">
				<stop offset="0" stop-color="var(--metal-sombra)" /><stop offset=".35" stop-color="var(--metal-luz)" />
				<stop offset=".7" stop-color="var(--pan-de-oro)" /><stop offset="1" stop-color="var(--metal-sombra)" />
			</linearGradient>
			<linearGradient id="{id}-esmalte" x1=".15" y1="0" x2=".85" y2="1">
				<stop offset="0" stop-color="#fff" stop-opacity=".5" /><stop offset=".35" stop-color="#fff" stop-opacity=".06" />
				<stop offset=".7" stop-color="#000" stop-opacity=".18" /><stop offset="1" stop-color="#fff" stop-opacity=".2" />
			</linearGradient>
			<clipPath id="{id}-canto"><circle cx="300" cy="300" r="231" /></clipPath>
			{#if abierta !== undefined}
				<radialGradient id="{id}-dentro">
					<stop offset="0" stop-color="var(--dentro-luz)" /><stop offset=".45" stop-color="var(--luz-sodio)" />
					<stop offset="1" stop-color="var(--dentro)" />
				</radialGradient>
			{/if}
		</defs>

		<!-- El cerco, empotrado en la pared, con sus remaches. -->
		<circle class="caida" cx="300" cy="308" r="290" />
		<circle cx="300" cy="300" r="292" fill="url(#{id}-chapa)" />
		<circle class="canto-de-luz" cx="300" cy="300" r="290.5" />
		<circle class="cerco" cx="300" cy="300" r="284" />
		<circle class="remaches" cx="300" cy="300" r="276" pathLength="60" stroke-dasharray="0 2" />

		<!-- Entre la hoja y el cerco, la junta por la que cruzan los pestillos. Detrás de la hoja, el grueso de la pared y la luz. -->
		<circle class="junta" cx="300" cy="300" r="236" />
		{#each pestillos as estado, i (i)}
			<g class={estado} transform="rotate({(i + 0.5) * 24} 300 300)" style:--cual={i}>{@render cerradero()}</g>
		{/each}
		{#if abierta !== undefined}
			<circle class="muro" cx="300" cy="300" r="231" /><circle class="muro hondo" cx="307" cy="300" r="214" />
			<circle cx="314" cy="300" r="198" fill="url(#{id}-dentro)" /><circle class="filete" cx="314" cy="300" r="198" />
		{/if}
	</svg>

	{#if abierta !== undefined}
		{#each PLANCHAS as fondo (fondo)}<i class="plancha" style:--fondo={fondo}></i>{/each}
	{/if}
	<svg class="hoja" viewBox="0 0 600 600" focusable="false">
		<circle cx="300" cy="300" r="231" fill="url(#{id}-chapa)" />
		<circle class="canto-de-luz" cx="300" cy="300" r="229.5" />

		{#each pestillos as estado, i (i)}
			<g class={estado} transform="rotate({(i + 0.5) * 24} 300 300)" style:--cual={i}>
				<g clip-path="url(#{id}-canto)">{@render cerradero()}</g>
				<g class="corre">
					<rect class="pasador" x="288" y="35" width="24" height="52" rx="4" fill="url(#{id}-hierro)" />
					<rect class="pasador chapado" x="288" y="35" width="24" height="52" rx="4" fill="url(#{id}-dorado)" />
				</g>
				{#if estado === 'dorado'}<path class="punta" d="M300 68L307 80L300 92L293 80Z" />{/if}
				<path class="guia" d="M279 97H321V116A212 212 0 0 0 279 116Z" fill="url(#{id}-laton)" />
				<circle class="tornillo" cx="286" cy="106" r="2.6" /><circle class="tornillo" cx="314" cy="106" r="2.6" />
			</g>
		{/each}

		<circle class="filete" cx="300" cy="300" r="172" stroke-width="2.6" />
		<circle class="filete" cx="300" cy="300" r="165" stroke-width="1" />
		<path class="rombos" d="M300 118L309 128 300 138 291 128ZM300 462L309 472 300 482 291 472ZM128 291L137 300 128 309 119 300ZM472 291L481 300 472 309 463 300Z" />

		<!-- La placa del fabricante y la bocallave. -->
		<g transform="translate(300 164)">
			<path class="caida" d="M-86-13H86L94-5V13L86 21H-86L-94 13V-5Z" />
			<path class="placa" d="M-86-17H86L94-9V9L86 17H-86L-94 9V-9Z" fill="url(#{id}-laton)" />
			<circle class="tornillo" cx="-84" r="2.6" /><circle class="tornillo" cx="84" r="2.6" />
			<text class="marca" y="5.5">FERRÁN Y CÍA.</text>
		</g>
		<path class="placa" d="M284 418H316L320 422V452L316 456H284L280 452V422Z" fill="url(#{id}-laton)" />
		<path class="bocallave" d="M295.5 438A7 7 0 1 1 304.5 438L307 449H293Z" />

		<!-- El dial. -->
		<circle class="caida" cx="304" cy="312" r="106" />
		<circle class="placa" cx="300" cy="302" r="106" fill="url(#{id}-laton)" />
		<!-- El anillo, con el esmalte que se lleva puesto. -->
		<circle class="anillo" cx="300" cy="302" r="96" style:stroke={esmalteDe(puesto.esmalte).color} />
		<circle class="luz-del-anillo" cx="300" cy="302" r="96" stroke="url(#{id}-esmalte)" />
		<circle class="esfera" cx="300" cy="302" r="87" />
		<g fill="none" stroke="var(--tinta-esfera)" transform="rotate(-90 300 302)">
			<circle cx="300" cy="302" r="80" stroke-width="6" pathLength="1000" stroke-dasharray="1.6 8.4" />
			<circle cx="300" cy="302" r="77" stroke-width="12" pathLength="1000" stroke-dasharray="4 96" />
		</g>
		{#each NUMEROS as n (n)}
			<text class="cifra" x="300" y="249" transform="rotate({n * 3.6} 300 302)">{n}</text>
		{/each}
		<!-- La aguja apunta a la izquierda y un poco arriba: a «Seguir el golpe». -->
		<g class="aguja">
			<path class="sombra-de-aguja" d="M300 232L322 296A24 24 0 1 1 288 296Z" transform="translate(9 5)" />
			<path class="placa" d="M300 226L316 288A24 24 0 1 1 284 288Z" fill="url(#{id}-laton)" />
			<path class="brillo" d="M300 236L291 290" />
		</g>
		<circle class="placa" cx="300" cy="302" r="17" fill="url(#{id}-laton)" />
		<circle class="bocallave" cx="300" cy="302" r="4" />
	</svg>
</div>

<style>
	.puerta-camara {
		position: relative;
		--dentro: color-mix(in oklab, var(--luz-sodio), black 44%);
		--dentro-luz: color-mix(in oklab, var(--luz-sodio), white 55%);
	}
	svg {
		display: block;
		width: 100%;
		height: auto;
	}
	/* La hoja: un disco de 231 de radio en un dibujo de 600. Gira sobre la bisagra, que está a su izquierda. */
	.hoja,
	.plancha {
		position: absolute;
		inset: 0;
		transform-origin: 11.5% 50%;
	}
	.hoja {
		overflow: visible;
	}
	.plancha {
		inset: 11.5%;
		border-radius: 50%;
		transform-origin: 0 50%;
		background: var(--metal-medio);
	}
	.plancha:nth-of-type(odd) {
		background: var(--metal-sombra);
	}
	.plancha,
	:is(.abierta, .se-mueve) .hoja {
		transform: perspective(calc(var(--ancho) * 2.3)) rotateY(var(--abre, 0deg))
			translateZ(calc(var(--ancho) * var(--fondo, 0) * -0.011));
	}
	.se-mueve :is(.hoja, .plancha) {
		transition: transform var(--giro) var(--curva-mecanica);
	}
	.abierta {
		--abre: -76deg;
	}
	.muro {
		fill: var(--chapa-sombra);
		stroke: var(--metal-sombra);
		stroke-width: 2;
	}
	.hondo {
		fill: var(--hueco);
	}
	.caida {
		fill: var(--sombra-caida);
	}
	.canto-de-luz {
		fill: none;
		stroke: rgb(255 255 255 / 0.22);
		stroke-width: 2;
	}
	.cerco {
		fill: none;
		stroke: rgb(0 0 0 / 0.28);
		stroke-width: 1.5;
	}
	.remaches {
		fill: none;
		stroke: var(--chapa-luz);
		stroke-width: 6;
		stroke-linecap: round;
	}
	.junta,
	.hueco {
		fill: var(--hueco);
	}
	.caja {
		fill: var(--chapa-sombra);
		stroke: rgb(0 0 0 / 0.4);
	}
	.pasador {
		stroke: rgb(0 0 0 / 0.5);
	}
	.chapado {
		opacity: 0;
	}
	:is(.retirado, .dorado) .chapado {
		opacity: 1;
	}
	:is(.retirado, .dorado) .corre {
		transform: translateY(27px);
	}
	/* Uno detrás de otro, en el orden de las paradas. */
	.se-mueve :is(.corre, .chapado, .hueco) {
		transition:
			transform var(--dur-rapida) var(--curva-mecanica),
			opacity var(--dur-rapida) linear,
			fill var(--dur-rapida) linear;
		transition-delay: calc(var(--cual) * var(--entre));
	}
	/* Retirado, por el cerradero sale la luz de dentro. */
	:is(.retirado, .dorado) .hueco {
		fill: var(--luz-sodio);
		stroke: color-mix(in srgb, var(--luz-sodio) 45%, transparent);
		stroke-width: 6;
	}
	.punta {
		fill: var(--metal-luz);
		stroke: var(--metal-sombra);
	}
	.guia,
	.placa {
		stroke: var(--metal-sombra);
		stroke-width: 1.4;
	}
	.tornillo {
		fill: var(--metal-sombra);
	}
	.filete {
		fill: none;
		stroke: var(--pan-de-oro);
	}
	.rombos {
		fill: var(--pan-de-oro);
	}
	text {
		fill: var(--tinta-esfera);
		font-family: var(--fuente-titulos);
		font-weight: 700;
		text-anchor: middle;
	}
	.marca {
		font-size: 15.5px;
		letter-spacing: 1px;
	}
	.cifra {
		font-size: 17px;
	}
	.esfera {
		fill: var(--marfil-esfera);
		stroke: var(--metal-sombra);
		stroke-width: 2;
	}
	.anillo,
	.luz-del-anillo {
		fill: none;
		stroke-width: 13;
	}
	/* Al abrir la partida, el que se lleva puesto se sabe un momento después. */
	.anillo {
		transition: stroke var(--dur-tema);
	}
	.aguja {
		transform: rotate(-66deg);
		transform-origin: 300px 302px;
	}
	.al-cero .aguja {
		transform: rotate(0deg);
	}
	/* Hasta el cero en tres saltos de trinquete, uno por cada «clic». */
	.se-mueve.al-cero .aguja {
		transition: transform var(--dial) steps(3, jump-start);
	}
	.sombra-de-aguja {
		fill: rgb(0 0 0 / 0.2);
	}
	.brillo {
		fill: none;
		stroke: rgb(255 255 255 / 0.55);
		stroke-width: 1.4;
	}
	.bocallave {
		fill: var(--hueco);
	}
</style>
