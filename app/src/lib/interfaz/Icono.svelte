<script lang="ts">
	// Un icono. Es decorativo: el lector de pantalla no lo ve, porque lo que dice está escrito al lado.
	import { ICONOS, type NombreIcono } from './iconos.ts';

	let { nombre, tam = 24 }: { nombre: NombreIcono; tam?: number } = $props();
</script>

<!-- En `rem`, para que crezca con el tamaño del texto. El dibujo sale de una lista fija nuestra. -->
<svg
	viewBox="0 0 24 24"
	style:width={`${tam / 16}rem`}
	style:height={`${tam / 16}rem`}
	aria-hidden="true"
	focusable="false"
>
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	{@html ICONOS[nombre]}
</svg>

<style>
	svg {
		flex: none;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.75;
		stroke-linejoin: round;
	}
</style>
