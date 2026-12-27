<script lang="ts">
	// El estuche de insignias en pequeño, para ver un terciopelo: dos clavadas y el hueco de otra. Es un dibujo: su
	// nombre va siempre al lado.
	import '#lib/caja/materiales.css';
	import { forroDe } from './forro.svelte.ts';

	interface Props {
		id: string;
		/** De su color, aunque los ajustes de accesibilidad pidan otro: así se ve qué se compra. */
		talCual?: boolean;
	}

	let { id, talCual = false }: Props = $props();

	const uid = $props.id();
	const forro = $derived(forroDe(id, talCual));
</script>

<svg
	viewBox="0 0 120 88"
	style:--terciopelo={forro?.color}
	style:--terciopelo-hueco={forro?.hueco}
	aria-hidden="true"
	focusable="false"
>
	<defs>
		<!-- El pelo del terciopelo: por donde se pasa la mano, brilla. -->
		<radialGradient id="{uid}-pelo" cx=".3" cy=".18" r=".9">
			<stop offset="0" stop-color="#fff" stop-opacity=".26" /><stop offset=".45" stop-color="#fff" stop-opacity=".04" />
			<stop offset="1" stop-color="#000" stop-opacity=".38" />
		</radialGradient>
		<linearGradient id="{uid}-metal" x2="1" y2="1">
			<stop offset="0" stop-color="var(--metal-luz)" /><stop offset=".5" stop-color="var(--metal)" />
			<stop offset="1" stop-color="var(--metal-sombra)" />
		</linearGradient>
	</defs>
	<rect class="caja" x="1" y="1" width="118" height="86" rx="9" />
	<rect class="forro" x="5" y="5" width="110" height="78" rx="6" />
	<rect x="5" y="5" width="110" height="78" rx="6" fill="url(#{uid}-pelo)" />
	<rect class="filete" x="9" y="9" width="102" height="70" rx="4" />
	<path class="sombra" d="M22 27 39 22 56 27V42C56 54 48 61 39 65 30 61 22 54 22 42Z" transform="translate(1.5 3)" />
	<path fill="url(#{uid}-metal)" stroke="var(--metal-sombra)" d="M22 27 39 22 56 27V42C56 54 48 61 39 65 30 61 22 54 22 42Z" />
	<path fill="var(--cardenillo)" stroke="var(--metal-sombra)" stroke-width=".7" d="M26 30 39 26 52 30V42C52 51.5 46 57 39 60.5 32 57 26 51.5 26 42Z" />
	<circle class="llave" cx="39" cy="37" r="4.5" /><path class="llave" d="M39 41.5V54M39 48h4M39 53h4" />
	<circle class="hueco" cx="68" cy="43" r="7.5" /><path class="hueco" d="M68 39v8M64 43h8" />
	<circle class="sombra" cx="94.5" cy="46" r="13" /><circle cx="94" cy="43" r="13" fill="url(#{uid}-metal)" stroke="var(--metal-sombra)" />
	<circle cx="94" cy="43" r="9.5" fill="var(--granate)" stroke="var(--metal-sombra)" stroke-width=".7" />
	<path class="llave" d="M94 37.5v6l4 2.5" /><path class="brillo" d="M86.5 38A10 10 0 0 1 92 34M27 32 36 29" />
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
		filter: drop-shadow(0 3px 3px rgb(0 0 0 / 0.4));
	}
	.caja {
		fill: var(--baquelita);
		stroke: var(--pan-de-oro);
		stroke-width: 1.5;
	}
	.forro {
		fill: var(--terciopelo);
	}
	.filete {
		fill: none;
		stroke: var(--pan-de-oro);
		stroke-opacity: 0.7;
	}
	.sombra {
		fill: rgb(0 0 0 / 0.4);
	}
	.llave {
		fill: none;
		stroke: var(--marfil-esfera);
		stroke-width: 2;
		stroke-linecap: round;
	}
	.hueco {
		fill: none;
		stroke: var(--terciopelo-hueco);
		stroke-width: 1.4;
		stroke-dasharray: 3 2.4;
	}
	path.hueco {
		stroke-dasharray: none;
	}
	.brillo {
		fill: none;
		stroke: #fff;
		stroke-opacity: 0.6;
		stroke-width: 1.6;
		stroke-linecap: round;
	}
</style>
