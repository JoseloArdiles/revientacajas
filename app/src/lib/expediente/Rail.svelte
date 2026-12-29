<script lang="ts">
	// Una barra del expediente: latón sobre un raíl grabado, como el del regulador. La cifra va siempre escrita al
	// lado, sin verde ni rojo: aquí nada está «bien» ni «mal».
	let { nombre, parte, texto }: { nombre: string; parte: number; texto: string } = $props();

	const tope = $derived(Math.max(0, Math.min(1, parte)));
</script>

<div
	class="rail"
	role="progressbar"
	aria-label={nombre}
	aria-valuemin={0}
	aria-valuemax={100}
	aria-valuenow={Math.round(tope * 100)}
	aria-valuetext={texto}
>
	<span style:width="{tope * 100}%"></span>
</div>

<style>
	.rail {
		height: 12px;
		min-width: 6rem;
		padding: 2px;
		border-radius: 6px;
		background: var(--pizarra);
		box-shadow:
			var(--grabado),
			inset 0 0 0 1px var(--borde);
	}
	span {
		display: block;
		height: 100%;
		border-radius: 4px;
		background: var(--laton);
		transition: width var(--dur-media) var(--curva-salida);
	}
	/* Con colores forzados no se pintan ni el fondo ni las sombras. */
	@media (forced-colors: active) {
		.rail {
			outline: 1px solid CanvasText;
		}
		span {
			background: Highlight;
		}
	}
</style>
