<script lang="ts">
	// El silenciador: un manguito de latón forrado de fieltro que se pone en la cerradura para que la campanilla no
	// se oiga. Sin él (`hueco`), queda la marca de su sitio en el bolsillo.
	import '#lib/caja/materiales.css';

	let { hueco = false }: { hueco?: boolean } = $props();

	const id = $props.id();
	const CUERPO = 'M10 12H70A5 5 0 0 1 75 17V43A5 5 0 0 1 70 48H10A5 5 0 0 1 5 43V17A5 5 0 0 1 10 12Z';
	const BOCA = 'M75 21H97V39H75Z';
</script>

<svg viewBox="0 0 104 60" aria-hidden="true" focusable="false" class={{ hueco }}>
	{#if hueco}
		<path d={CUERPO} /><path d={BOCA} />
	{:else}
		<defs>
			<linearGradient id="{id}-laton" x2="0" y2="1">
				<stop offset="0" stop-color="var(--metal-medio)" /><stop offset=".22" stop-color="var(--metal-luz)" />
				<stop offset=".45" stop-color="var(--metal)" /><stop offset="1" stop-color="var(--metal-sombra)" />
			</linearGradient>
			<linearGradient id="{id}-fieltro" x2="0" y2="1">
				<stop offset="0" stop-color="#fff" stop-opacity=".05" /><stop offset=".25" stop-color="#fff" stop-opacity=".26" />
				<stop offset="1" stop-color="#000" stop-opacity=".45" />
			</linearGradient>
		</defs>
		<path class="sombra" d="M8 50H98L94 56H12Z" />
		<path d={BOCA} fill="url(#{id}-laton)" stroke="var(--metal-sombra)" />
		<path d="M82 21V39M89 21V39" stroke="var(--metal-sombra)" stroke-opacity=".6" stroke-width="1.4" />
		<path d={CUERPO} fill="url(#{id}-laton)" stroke="var(--metal-sombra)" />
		<!-- El fieltro, entre las dos bocas de latón, con sus costuras. -->
		<rect class="fieltro" x="16" y="11" width="48" height="38" rx="2" />
		<rect x="16" y="11" width="48" height="38" rx="2" fill="url(#{id}-fieltro)" />
		<path class="costura" d="M21 11.5V48.5M59 11.5V48.5" />
		<!-- La campanilla, tachada. -->
		<path class="campanilla" d="M33 36V29A7 7 0 0 1 47 29V36L49.5 39H30.5ZM38 42H42" />
		<path class="tachada" d="M29 43 51 20" />
	{/if}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
	}
	.sombra {
		fill: rgb(0 0 0 / 0.3);
	}
	.fieltro {
		fill: var(--granate);
	}
	.costura {
		fill: none;
		stroke: var(--marfil-esfera);
		stroke-opacity: 0.6;
		stroke-width: 1.2;
		stroke-dasharray: 2.6 2.2;
	}
	.campanilla,
	.tachada {
		fill: none;
		stroke: var(--marfil-esfera);
		stroke-width: 2.4;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.hueco path {
		fill: rgb(0 0 0 / 0.14);
		stroke: var(--borde);
		stroke-width: 1.4;
		stroke-dasharray: 5 4;
	}
</style>
