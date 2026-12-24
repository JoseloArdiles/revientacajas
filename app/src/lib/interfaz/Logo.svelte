<script lang="ts">
	// El logo (ART-A01, plan 5.6.2): «Revientacajas» en letra de letrero antiguo, de pan de oro con su sombra de
	// rotulista, y debajo una filigrana. Las letras son las de Besley en trazos (`arte/svg/logo/generar.py`).
	//
	// - `entero`: el de la portada.
	// - `reducido`: solo la palabra, de una tinta y sin adornos. Toma el color del texto y se lee en pequeño.
	//
	// El dibujo no se lee: al lado va la palabra de verdad, para el lector de pantalla y para quien copie el título.
	import { ALTO, ANCHO, HOJAS, LETRAS, ROMBO, TALLO } from './logo.ts';

	let { version = 'entero' }: { version?: 'entero' | 'reducido' } = $props();

	const id = $props.id();
	/** La palabra acaba en el rabo de la «j». */
	const PALABRA = 172;
</script>

<span class="solo-lector">Revientacajas</span><svg
	class={version}
	viewBox="0 0 {ANCHO} {version === 'entero' ? ALTO : PALABRA}"
	aria-hidden="true"
	focusable="false"
>
	{#if version === 'reducido'}
		<path class="tinta" d={LETRAS} />
	{:else}
		<defs>
			<!-- El oro de los letreros: media letra coge la luz del cielo y la otra media, la de la calle. -->
			<linearGradient id="{id}-oro" gradientUnits="userSpaceOnUse" x2="0" y1="8" y2="150">
				<stop offset="0" stop-color="var(--placa-luz)" /><stop offset=".5" stop-color="var(--placa)" />
				<stop offset=".5" stop-color="var(--placa-sombra)" /><stop offset="1" stop-color="var(--placa)" />
			</linearGradient>
			<path id="{id}-letras" d={LETRAS} />
			<g id="{id}-filigrana"><path class="tallo" d={TALLO} /><path class="hojas" d={HOJAS} /></g>
		</defs>
		<g class="adorno">
			<use href="#{id}-filigrana" />
			<use href="#{id}-filigrana" transform="matrix(-1 0 0 1 {ANCHO} 0)" />
			<path class="hojas" d={ROMBO} />
		</g>
		<g class="sombra">
			{#each [7, 4, 0] as d (d)}<use href="#{id}-letras" x={d} y={d} />{/each}
		</g>
		<use class="filete" href="#{id}-letras" />
		<use class="ranura" href="#{id}-letras" />
		<use class="oro" href="#{id}-letras" fill="url(#{id}-oro)" />
	{/if}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
	}
	.tinta {
		fill: currentColor;
	}
	.sombra,
	.filete,
	.ranura {
		stroke-linejoin: round;
	}
	/* El canto y la sombra, oscuros también de día: son los que separan el oro de una pared clara. */
	.sombra {
		fill: var(--sombra-del-logo);
		stroke: var(--sombra-del-logo);
		stroke-width: 11;
		--sombra-del-logo: color-mix(in oklab, var(--tinta-esfera), black 46%);
	}
	.filete {
		fill: none;
		stroke: var(--pan-de-oro);
		stroke-width: 6.5;
	}
	.ranura {
		fill: none;
		stroke: color-mix(in oklab, var(--tinta-esfera), black 46%);
		stroke-width: 3;
	}
	.tallo {
		fill: none;
		stroke: var(--laton);
		stroke-width: 2.8;
		stroke-linecap: round;
	}
	.hojas {
		fill: var(--laton);
	}
	/* Con contraste alto, la palabra y nada más. */
	:global(:root[data-contraste='alto']) .entero :is(.sombra, .filete, .ranura, .adorno) {
		display: none;
	}
	:global(:root[data-contraste='alto']) .oro {
		fill: var(--laton);
	}
</style>
