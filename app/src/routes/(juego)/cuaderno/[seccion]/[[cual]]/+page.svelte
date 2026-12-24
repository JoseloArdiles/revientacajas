<script lang="ts">
	// El Cuaderno (P20): lo aprendido, para consultarlo. Cada hoja tiene su dirección: `/cuaderno/glosario/mover`.
	import { goto } from '$app/navigation';
	import Cuaderno from '#lib/cuaderno/Cuaderno.svelte';
	import { SECCIONES, type Seccion } from '#lib/cuaderno/cuaderno.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { minuscula } from '#lib/textos.ts';

	let { data }: { data: { seccion: Seccion; cual?: string } } = $props();
</script>

<svelte:head>
	<title>Cuaderno: {minuscula(SECCIONES[data.seccion])}. Revientacajas</title>
</svelte:head>

<Barra titulo="Cuaderno">
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</Barra>
<main id="contenido">
	<Cuaderno
		seccion={data.seccion}
		cual={data.cual}
		alCerrar={() => goto(`/cuaderno/${data.seccion}`, { reset: false })}
	/>
</main>
