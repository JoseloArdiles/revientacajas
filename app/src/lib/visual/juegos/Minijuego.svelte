<script lang="ts">
	// Un minijuego (plan 4.6.9 y 6.9.10): el mismo motor que las láminas, con las piezas en las manos de quien juega.
	// Aquí no se decide nada: cada vez que se mueve una pieza, el motor en Rust dice cómo queda el programa, si compila
	// y qué falta. No da monedas ni enciende alarmas, así que se puede repetir todas las veces que se quiera.
	import CodigoLeible, { type Marca } from '#lib/codigo/CodigoLeible.svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import EnVozAlta from '#lib/interfaz/EnVozAlta.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { FichaMinijuego, Jugada, VistaMinijuego } from '#lib/nucleo/laminas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import Furgon from './Furgon.svelte';
	import Linea from './Linea.svelte';
	import { Mesa } from './mesa.svelte.ts';
	import Puertas from './Puertas.svelte';

	interface Props {
		/** No cambia: para otro minijuego se monta otro (`{#key}`). */
		ficha: FichaMinijuego;
		/** El motor: cómo queda todo con esa jugada. */
		jugar: (jugada: Jugada) => VistaMinijuego;
	}
	let { ficha, jugar }: Props = $props();

	const id = $props.id();
	// svelte-ignore state_referenced_locally
	const mesa = new Mesa(ficha, jugar);
	const vista = $derived(mesa.vista);
	const { tablero } = mesa.ficha;

	/** Lo que dice el Escribano, sin el número de artículo, que ya va encima. */
	function frase(mensaje: string) {
		const suya = mensaje.replace(/^Artículo \w+: /, '');
		return suya.charAt(0).toUpperCase() + suya.slice(1);
	}

	const marcas = $derived.by((): Marca[] => {
		if (!vista.error) return [];
		return [{ linea: vista.error.linea, clase: 'error', texto: 'aquí marca el error el Escribano' }];
	});
</script>

<section class="minijuego" aria-labelledby="{id}-titulo">
	<header>
		<h3 id="{id}-titulo">{ficha.titulo}</h3>
		<p><Texto texto={ficha.enunciado} /></p>
		<EnVozAlta texto={ficha.enunciado} que="lo que hay que hacer" />
	</header>

	<!-- Las teclas llegan desde las piezas, que son botones. -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div class="tablero" bind:this={mesa.raiz} onkeydown={(e) => mesa.tecla(e)}>
		{#if tablero.tipo === 'furgon'}
			<Furgon {mesa} />
		{:else if tablero.tipo === 'puertas'}
			<Puertas {mesa} {tablero} />
		{:else}
			<Linea {mesa} {tablero} />
		{/if}
	</div>

	<!-- Lo que cambia ya se dice en voz alta al mover cada pieza: esto es para leerlo con calma. -->
	<div class={['estado', { bien: vista.resuelto, mal: vista.error }]}>
		{#if vista.resuelto}
			<p class="titular"><Icono nombre="exito" tam={24} /><strong>Todo cuadra: el programa compila.</strong></p>
			{#if vista.explicacion}<p><Texto texto={vista.explicacion} /></p>{/if}
		{:else}
			{#if vista.error}
				<p class="titular">
					<Icono nombre="error" tam={24} /><strong
						>No compila: {ajustes.valores.codigoError ? `artículo ${vista.error.codigo}, ` : ''}línea {vista.error.linea}</strong
					>
				</p>
				<p><Texto texto={frase(vista.error.mensaje)} /></p>
			{/if}
			{#if vista.pega}<p><Texto texto={vista.pega} /></p>{/if}
		{/if}
	</div>

	<h4>El programa que sale</h4>
	<CodigoLeible
		codigo={vista.codigo}
		etiqueta="El programa que sale"
		{marcas}
		relacionadas={vista.error?.relacionadas ?? []}
	/>

	<footer>
		<p>
			Toca una pieza y después su sitio, o arrástrala. Con el teclado, <kbd>Espacio</kbd> la coge, las flechas la mueven,
			<kbd>Intro</kbd> la suelta y <kbd>Escape</kbd> la devuelve.
		</p>
		<button class="boton boton--secundario" onclick={() => mesa.reiniciar()}>Empezar otra vez</button>
	</footer>
</section>

<style>
	/* En columna y no en rejilla: así el aviso puede quedarse a la vista en todo el minijuego. */
	.minijuego {
		container-type: inline-size;
		display: flex;
		flex-direction: column;
		gap: var(--esp-4);
	}
	h3,
	h4,
	header p,
	footer p {
		margin: 0;
	}
	h3 {
		font-size: 1.35rem;
	}
	h4 {
		font-size: 1.0625rem;
	}
	.tablero {
		container-type: inline-size;
		min-width: 0;
	}
	/* Al enfocar una pieza, que no se quede debajo del aviso. */
	.tablero :global(button) {
		scroll-margin-block: 5rem 10rem;
	}
	/*
	 * Se queda a la vista aunque el tablero no quepa entero: en el móvil, si no, habría que bajar a ver qué ha pasado.
	 * Su alto mínimo evita que el programa baile al pasar de una frase a otra.
	 */
	.estado {
		position: sticky;
		bottom: max(var(--esp-2), var(--banda-sonido, 0px));
		z-index: 1;
		display: grid;
		gap: var(--esp-2);
		align-content: start;
		min-height: 5rem;
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-boton);
		background: var(--esmalte-alto);
		box-shadow:
			inset 4px 0 0 var(--color),
			var(--relieve-1);
		--color: var(--info);
	}
	.estado p {
		margin: 0;
	}
	.bien {
		--color: var(--exito);
	}
	.mal {
		--color: var(--error);
	}
	.titular {
		hyphens: manual;
		display: flex;
		gap: var(--esp-2);
		align-items: center;
	}
	.titular :global(svg) {
		flex: none;
		color: var(--color);
	}
	footer {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3) var(--esp-5);
		align-items: center;
		justify-content: space-between;
	}
	footer p {
		color: var(--texto-tenue);
	}
	kbd {
		padding: 0 6px;
		border-radius: 4px;
		background: var(--pizarra);
		color: var(--texto);
		font-family: var(--fuente-codigo);
	}
</style>
