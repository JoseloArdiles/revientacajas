<script lang="ts">
	// El fileteado del estuche de las insignias (ART-U18, plan 5.6.2): las cuatro volutas de pan de oro en las esquinas de su
	// forro. Va dentro de `.estuche`, el primero, sin más: ocupa su borde y se queda por detrás de las insignias.
	import Fileteado from '#lib/interfaz/Fileteado.svelte';
</script>

<div class="volutas-del-estuche"><div><Fileteado /></div></div>

<style>
	.volutas-del-estuche {
		/* El sitio de las volutas de arriba: el primer título va debajo. Todo en píxeles, como los huecos del estuche. */
		height: 32px;
		pointer-events: none;
		--lado-del-filete: 42px;
	}
	/* A este tamaño, los trazos de las esquinas se quedarían más finos que los de los lados. */
	.volutas-del-estuche :global(.grueso) {
		stroke-width: 4;
	}
	.volutas-del-estuche :global(.fino) {
		stroke-width: 2;
	}
	/* El estuche se vuelve su marco, y el filete de dentro sobra: ya lo es este. */
	:global(.estuche.estuche:has(> .volutas-del-estuche)) {
		position: relative;
		isolation: isolate;
		box-shadow: inset 0 10px 30px rgb(0 0 0 / 0.45);
	}
	div > div {
		position: absolute;
		inset: 6px;
		z-index: -1;
	}
	/* En un móvil las insignias llegan hasta el borde, y con contraste alto no hay volutas: basta con el de la caja. */
	@media (max-width: 599px) {
		.volutas-del-estuche {
			display: none;
		}
	}
	/* Las de abajo tocarían los rótulos de la última fila. */
	@media (min-width: 600px) {
		:global(.estuche.estuche:has(> .volutas-del-estuche)) {
			padding-bottom: 40px;
		}
	}
	:global(:root[data-contraste='alto']) .volutas-del-estuche {
		display: none;
	}
</style>
