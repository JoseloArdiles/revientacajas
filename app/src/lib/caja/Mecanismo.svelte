<script lang="ts" module>
	/** Cómo está una rueda. Son los estados de `VistaRueda`, sin sus datos. */
	export type EstadoDeRueda = 'PorJugar' | 'EnJuego' | 'EnEspera' | 'Alineada' | 'Fallada';
</script>

<script lang="ts">
	// Las ruedas de la cerradura a través de su cristal (ART-U06): discos de latón en su eje, con una muesca cada
	// uno, y la cerca apoyada encima. Cuando todas las muescas miran arriba, la cerca cae dentro y se puede abrir.
	//
	// Es solo el dibujo: lo usan las ruedas de la caja (`Ruedas.svelte`) y la apertura. Cada estado tiene su
	// forma, para que nada dependa del color: la alineada, la muesca arriba y un ✓; la de ahora, un aro a trazos y
	// una flecha; la que espera, un reloj; la que ya no vuelve, una ✕.
	import './materiales.css';

	interface Props {
		ruedas: readonly EstadoDeRueda[];
		/** La cerca ha caído en las muescas. */
		cae?: boolean;
	}

	let { ruedas, cae = false }: Props = $props();

	const id = $props.id();
	const PASO = 54;
	/** Cada rueda sin alinear mira a un sitio distinto. */
	const GIROS = [135, 220, 300, 60, 180, 250, 100, 320, 160, 40];

	const ancho = $derived(ruedas.length * PASO + 12);
	const DISCO = 'M5.5-21.3A22 22 0 1 1-5.5-21.3V-12.5H5.5Z';
	const SIN_ALINEAR: EstadoDeRueda[] = ['PorJugar', 'EnJuego', 'EnEspera', 'Fallada'];
</script>

<div class="cristal" style:--cuantas={ruedas.length} aria-hidden="true">
	<svg viewBox="0 0 {ancho} 74" focusable="false">
		<defs>
			<radialGradient id="{id}-luz" cx=".32" cy=".26" r=".9">
				<stop offset="0" stop-color="#fff" stop-opacity=".62" />
				<stop offset=".34" stop-color="#fff" stop-opacity=".08" />
				<stop offset=".62" stop-color="#000" stop-opacity=".04" />
				<stop offset="1" stop-color="#000" stop-opacity=".4" />
			</radialGradient>
			<linearGradient id="{id}-barra" x2="0" y2="1">
				<stop offset="0" stop-color="var(--metal-luz)" />
				<stop offset=".4" stop-color="var(--metal)" />
				<stop offset="1" stop-color="var(--metal-sombra)" />
			</linearGradient>
			<linearGradient id="{id}-eje" x2="0" y2="1">
				<stop offset="0" stop-color="var(--hierro-luz)" />
				<stop offset="1" stop-color="var(--hierro-sombra)" />
			</linearGradient>
		</defs>

		<rect x="0" y="41" width={ancho} height="6" fill="url(#{id}-eje)" />
		{#each ruedas as estado, i (i)}
			<g
				class="rueda {estado}"
				transform="translate({6 + PASO * (i + 0.5)} 44)"
				style:--giro="{SIN_ALINEAR.includes(estado) ? GIROS[i % GIROS.length] : 0}deg"
			>
				{#if estado === 'EnJuego'}
					<circle class="ahora" r="25.4" />
					<path class="flecha" d="M-5.5 30.5h11L0 24.5Z" />
				{/if}
				<!-- El canto asoma siempre por abajo: gira el disco, no la luz. -->
				<g transform="translate(0 2.6)"><path class="canto gira" d={DISCO} /></g>
				<g class="gira">
					<path class="disco" d={DISCO} />
					<circle class="surco" r="16.5" />
					<path class="taladros" d="M0 12.5v.01M10.8-6.3v.01M-10.8-6.3v.01" />
				</g>
				<circle r="22" fill="url(#{id}-luz)" />
				{#if estado === 'Alineada'}
					<circle class="bien" r="8.6" /><path class="signo si" d="M-3.9.2-1 3.1 4.2-2.8" />
				{:else if estado === 'EnEspera'}
					<circle class="reloj" r="8.6" /><path class="signo" d="M0-5V0L3.4 2" />
				{:else if estado === 'Fallada'}
					<path class="mal" d="M-3.6-8.7H3.6L8.7-3.6V3.6L3.6 8.7H-3.6L-8.7 3.6V-3.6Z" />
					<path class="signo no" d="M-3-3 3 3M3-3-3 3" />
				{:else}
					<circle r="6.4" fill="var(--hierro-sombra)" />
					<circle r="5" cy="-.6" fill="url(#{id}-eje)" />
				{/if}
			</g>
		{/each}

		<!-- La cerca, con un diente para la muesca de cada rueda. -->
		<g class="cerca" class:cae>
			{#each ruedas as _, i (i)}
				<rect x={6 + PASO * (i + 0.5) - 4} y="11" width="8" height="10.4" rx="1.4" fill="url(#{id}-barra)" />
			{/each}
			<rect x="4" y="4" width={ancho - 8} height="9" rx="2.5" fill="url(#{id}-barra)" />
			<rect class="filo" x="4" y="4" width={ancho - 8} height="9" rx="2.5" />
		</g>
	</svg>
</div>

<style>
	.cristal {
		position: relative;
		width: 100%;
		max-width: calc(var(--cuantas) * 3.375rem + 0.75rem);
		overflow: hidden;
		border-radius: var(--radio-campo);
		background: linear-gradient(180deg, rgb(0 0 0 / 0.4), transparent 45%), var(--hueco);
		box-shadow:
			inset 0 0 0 1px rgb(0 0 0 / 0.5),
			0 1px 0 var(--luz-canto);
	}
	/* El reflejo del cristal, quieto y muy suave. */
	.cristal::after {
		content: '';
		position: absolute;
		inset: 0;
		background: linear-gradient(
			112deg,
			rgb(255 255 255 / 0.13) 0 16%,
			transparent 16.5% 21%,
			rgb(255 255 255 / 0.07) 21.5% 26%,
			transparent 26.5%
		);
		pointer-events: none;
	}
	svg {
		display: block;
		width: 100%;
		height: auto;
	}
	.rueda {
		--tono: var(--metal-sombra);
	}
	.gira {
		transform: rotate(var(--giro));
		/* La rueda que encaja: pieza pesada, arranca despacio y frena en seco (5.7.3). */
		transition: transform 240ms var(--curva-mecanica);
	}
	.disco {
		fill: var(--tono);
	}
	.canto {
		fill: color-mix(in oklab, var(--tono), black 52%);
	}
	.surco {
		fill: none;
		stroke: rgb(0 0 0 / 0.28);
		stroke-width: 1.2;
	}
	.taladros {
		stroke: var(--hueco);
		stroke-width: 4;
		stroke-linecap: round;
	}
	.EnJuego {
		--tono: var(--metal-medio);
	}
	.ahora {
		fill: none;
		stroke: var(--marfil-esfera);
		stroke-width: 2.2;
		stroke-dasharray: 6 3.97;
	}
	.flecha {
		fill: var(--marfil-esfera);
	}
	.Alineada {
		--tono: var(--metal);
	}
	.EnEspera,
	.Fallada {
		--tono: color-mix(in oklab, var(--hierro), black 30%);
	}
	.signo {
		fill: none;
		stroke: var(--tinta-esfera);
		stroke-width: 2.2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.reloj {
		fill: var(--marfil-esfera);
	}
	.bien {
		fill: var(--exito);
	}
	.si {
		stroke: var(--exito-fondo);
	}
	.mal {
		fill: var(--error);
	}
	.no {
		stroke: var(--error-fondo);
	}
	.cerca {
		/* Cae a plomo, los 4 px del plan: son 5 de los de este dibujo, que casi nunca sale a su tamaño. */
		transition: transform var(--dur-base) var(--curva-entrada);
	}
	.cae {
		transform: translateY(5px);
	}
	.filo {
		fill: none;
		stroke: rgb(0 0 0 / 0.35);
	}
	/* Con «Reducidas» no gira nada: cambia de estado y ya (5.7.5). */
	:global(:root[data-movimiento='reducido']) :is(.gira, .cerca) {
		transition: none;
	}
	:global(:root[data-contraste='alto']) .cristal {
		box-shadow: 0 0 0 2px var(--texto);
	}
	:global(:root[data-contraste='alto']) .cristal::after {
		display: none;
	}
</style>
