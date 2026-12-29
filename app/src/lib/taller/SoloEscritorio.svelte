<script lang="ts">
	// En el navegador no hay taller: no puede compilar. Se dice qué es y dónde está.
	import Icono from '#lib/interfaz/Icono.svelte';
</script>

<p>
	En el taller se escribe Rust y se compila de verdad, con el Rust de tu equipo. Solo está en la versión de
	escritorio: el navegador no puede compilar.
</p>
<div class="botones">
	<a class="boton boton--principal" href="/escritorio"><Icono nombre="descargar" />Versión de escritorio</a>
	<a class="boton boton--secundario" href="/">Volver a la portada</a>
</div>

<style>
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin-top: var(--esp-4);
	}
</style>
