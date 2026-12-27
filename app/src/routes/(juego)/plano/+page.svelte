<script lang="ts">
	// El plano de Herrumbre (P05, plan 4.5.1): la Línea 1, parada a parada. Es una secuencia de verdad, así que
	// es una lista ordenada con sus números. La dibuja `PlanoLinea1`.
	//
	// Faltan la vista Ciudad y la ficha al lado: llegan con su arte. Hoy cada parada lleva a su ficha.
	import { hayMercado } from '#lib/coleccion/genero.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { consejos } from '#lib/ferro/consejos.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pestillos from '#lib/interfaz/Pestillos.svelte';
	import PlanoLinea1 from '#lib/plano/PlanoLinea1.svelte';
	import { dondeSeguir, finalSuperado } from '#lib/rutas.ts';

	const vista = $derived(juego.vista);
	/** Solo se descarga si esta compilación trae los datos de uso (`PUBLIC_DATOS_USO`). */
	const cargarPregunta = import.meta.env.PUBLIC_DATOS_USO
		? () => import('#lib/datos-uso/EnElPlano.svelte')
		: undefined;
	/** Con el prólogo terminado: antes no se sabe qué es una rueda, y no se podría decidir con conocimiento. */
	const datosDeUso = $derived(
		vista?.paradas[0]?.estado === 'terminada' ? juego.abierta?.datosDeUso : undefined
	);
	const seguir = $derived(vista && dondeSeguir(vista));
	/** Donde se está: la caja a medias o la primera que se puede abrir. */
	const aqui = $derived(
		(
			vista?.cajas.find((c) => c.acceso === 'AMedias') ??
			vista?.cajas.find((c) => c.acceso === 'Disponible')
		)?.parada
	);
</script>

<svelte:head><title>Plano de Herrumbre. Revientacajas</title></svelte:head>

<Barra titulo="Plano de Herrumbre" monedas={vista?.monedas}>
	{#if vista && hayMercado(vista)}
		<a class="boton boton--secundario" href="/mercado"><Icono nombre="moneda" />El mercado del Tuerto</a>
	{/if}
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</Barra>

<main id="contenido">
	{#if vista}
		<div class="arriba">
			<Pestillos {vista} />
			{#if seguir && aqui !== undefined}
				<p class="seguir">
					<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>
					<span>{seguir.lugar}</span>
				</p>
			{:else if vista.cajas.some((c) => c.acceso === 'Abierta')}
				<p>
					{finalSuperado(vista)
						? 'Noches libres. El golpe del siglo está hecho: puedes repetir cualquier caja.'
						: 'Aquí termina la primera noche. Puedes repetir cualquier caja abierta mientras llega el tranvía.'}
				</p>
			{/if}
		</div>
		{#if cargarPregunta && datosDeUso && !consejos.actual}
			{#await cargarPregunta() then { default: EnElPlano }}
				<EnElPlano datos={datosDeUso} />
			{/await}
		{/if}
		<PlanoLinea1 {vista} {aqui} />
	{/if}
</main>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-5);
		max-width: 78rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	/* Con sitio, los pestillos a un lado y por dónde se sigue al otro: así el plano empieza más arriba. */
	.arriba {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4) var(--esp-6);
	}
	.arriba > :global(.pestillos) {
		flex: 1 1 40rem;
		max-width: 46rem;
		min-width: 0;
	}
	.arriba > p {
		flex: 1 1 18rem;
		margin: 0;
	}
	.seguir {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-4);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
