<script lang="ts">
	// La puerta de la cámara del Banco Central (plan 4.4.1): el objeto que se recuerda del juego. Alrededor, sus 15
	// pestillos, uno por parada: echado, el pasador de hierro cruza la junta; retirado, se ha metido en la puerta y
	// por el hueco sale la luz de dentro; dorado, además es de pan de oro. La aguja del dial apunta al menú.
	//
	// Está dibujada entera, sin imágenes, y quieta. Es de adorno: quien la usa escribe debajo cuántos van.
	import '#lib/caja/materiales.css';
	import { esmalteDe, puesto } from '#lib/coleccion/puesto.svelte.ts';
	import type { VistaPartida } from '#lib/nucleo/motor.ts';

	interface Props {
		/** Sin partida, todos echados. */
		vista?: VistaPartida;
		/** Se ha tocado la esfera del dial: en el cero, o en otro sitio. */
		alTocarElDial?: (enElCero: boolean) => void;
	}
	let { vista, alTocarElDial }: Props = $props();

	const id = $props.id();
	const pestillos = $derived(
		Array.from({ length: 15 }, (_, i) => {
			const pestillo = vista?.paradas.find((p) => p.parada === i + 1)?.pestillo;
			return !pestillo || pestillo === 'ninguno' ? 'echado' : pestillo;
		})
	);
	/** El centro del dial, su radio, y el del dedo alrededor del cero, en las medidas del dibujo. */
	const DIAL = { x: 300, y: 302, radio: 106, cero: 242, dedo: 30 };
	function tocada(e: MouseEvent & { currentTarget: SVGSVGElement }) {
		const { left, top, width } = e.currentTarget.getBoundingClientRect();
		const x = ((e.clientX - left) * 600) / width;
		const y = ((e.clientY - top) * 600) / width;
		if (Math.hypot(x - DIAL.x, y - DIAL.y) > DIAL.radio) return;
		alTocarElDial?.(Math.hypot(x - DIAL.x, y - DIAL.cero) <= DIAL.dedo);
	}
	const NUMEROS = Array.from({ length: 10 }, (_, i) => i * 10);
</script>

<!-- Con el teclado, lo mismo lo hace la tecla 0 en la portada. -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<svg viewBox="0 0 600 600" aria-hidden="true" focusable="false" onclick={tocada}>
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
	</defs>

	<!-- El cerco, empotrado en la pared, con sus remaches. -->
	<circle class="caida" cx="300" cy="308" r="290" />
	<circle cx="300" cy="300" r="292" fill="url(#{id}-chapa)" />
	<circle class="canto-de-luz" cx="300" cy="300" r="290.5" />
	<circle class="cerco" cx="300" cy="300" r="284" />
	<circle class="remaches" cx="300" cy="300" r="276" pathLength="60" stroke-dasharray="0 2" />

	<!-- La puerta. Entre ella y el cerco, la junta por la que cruzan los pestillos. -->
	<circle class="junta" cx="300" cy="300" r="236" />
	<circle cx="300" cy="300" r="231" fill="url(#{id}-chapa)" />
	<circle class="canto-de-luz" cx="300" cy="300" r="229.5" />

	{#each pestillos as estado, i (i)}
		<g class={estado} transform="rotate({(i + 0.5) * 24} 300 300)">
			<rect class="caja" x="281" y="26" width="38" height="70" rx="5" />
			<rect class="hueco" x="286" y="31" width="28" height="60" rx="3" />
			<rect
				class="pasador"
				x="288"
				y={estado === 'echado' ? 35 : 62}
				width="24"
				height="52"
				rx="4"
				fill="url(#{id}-{estado === 'echado' ? 'hierro' : 'dorado'})"
			/>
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
	<g transform="rotate(-66 300 302)">
		<path class="sombra-de-aguja" d="M300 232L322 296A24 24 0 1 1 288 296Z" transform="translate(9 5)" />
		<path class="placa" d="M300 226L316 288A24 24 0 1 1 284 288Z" fill="url(#{id}-laton)" />
		<path class="brillo" d="M300 236L291 290" />
	</g>
	<circle class="placa" cx="300" cy="302" r="17" fill="url(#{id}-laton)" />
	<circle class="bocallave" cx="300" cy="302" r="4" />
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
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
