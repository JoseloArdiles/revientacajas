<script lang="ts">
	// Una hoja del Cuaderno: un apunte, un término, una lámina, un artículo del Escribano o una idea a revisar.
	import { onMount } from 'svelte';
	import SalidaTerminal from '#lib/cerradura/SalidaTerminal.svelte';
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { leido } from '#lib/estado/lecturas.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import * as llaves from '#lib/expediente/llaves.ts';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import LaminaDelJuego from '#lib/plan/LaminaDelJuego.svelte';
	import { paradaEnTexto } from '#lib/ronda/rondas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import type { Hoja } from './cuaderno.ts';
	import { leerEjemplos } from './ejemplos.ts';

	interface Props {
		hoja: Hoja;
		ideas: readonly string[];
		laminas: ReadonlySet<string>;
	}
	let { hoja, ideas, laminas }: Props = $props();

	const hoy = $derived(juego.vista?.hoy.dia ?? 0);
	/** La llave de una idea a revisar puede seguir en bruto: esa todavía no va a la mesa de trabajo. */
	const sePractica = $derived(
		hoja.seccion === 'ideas' &&
			juego.motor.llavero().some((ll) => ll.concepto === hoja.concepto && ll.se_practica)
	);

	// Abrirla es leerla. Se apunta una vez, al ponerla: apuntarlo cambia la partida, y esta hoja sale de ella.
	onMount(() => {
		if (hoja.seccion === 'apuntes') leido({ tipo: 'Cuaderno', concepto: hoja.id });
		if (hoja.seccion === 'glosario') leido({ tipo: 'Glosario', termino: hoja.id });
	});
</script>

{#snippet sinEjemplo(e: unknown)}
	<p class="tenue">No se ha podido traer el ejemplo. {e instanceof Error ? e.message : ''}</p>
{/snippet}

{#if hoja.seccion === 'apuntes'}
	<p class="tenue">
		{paradaEnTexto(hoja.llave.parada)}. {textos.frases(...llaves.talla(hoja.llave, hoy))}
	</p>
	{#if hoja.frases.length > 0}
		<ul class="frases">
			{#each hoja.frases as frase (frase)}
				<li class:resiste={ideas.includes(frase)}>
					<Texto texto={frase} />
					{#if ideas.includes(frase)}<strong class="marca">Se te está resistiendo.</strong>{/if}
				</li>
			{/each}
		</ul>
	{/if}
	{#if hoja.lamina && laminas.has(hoja.lamina)}
		<p><a class="boton boton--secundario" href="/cuaderno/laminas/{hoja.lamina}">Ver la lámina paso a paso</a></p>
	{/if}
	{#if hoja.ejemplo}
		<h3>Un ejemplo</h3>
		<CodigoLeible codigo={hoja.ejemplo.codigo} etiqueta="Ejemplo del apunte" />
		<p>Imprime:</p>
		<SalidaTerminal salida={{ texto: hoja.ejemplo.salida, panico: false }} />
		<details>
			<summary>Consejo si usas lector de pantalla</summary>
			<p>
				Para leer código, sube el nivel de puntuación de tu lector a «Todo»: así dice las llaves, los
				puntos y coma y las exclamaciones.
			</p>
		</details>
	{/if}
{:else if hoja.seccion === 'glosario'}
	{#if hoja.termino.original && ajustes.valores.terminosIngles}
		<p>En inglés: <i lang="en" translate="no">{hoja.termino.original}</i>.</p>
	{/if}
	<p><Texto texto={hoja.termino.definicion} /></p>
	{#if hoja.termino.metafora}<p>En el juego: <Texto texto={hoja.termino.metafora} />.</p>{/if}
	{#await leerEjemplos() then { terminos }}
		{@const suyo = terminos[hoja.id]}
		{#if suyo}
			{#if suyo.no_dice}
				<p class="no-dice"><strong>Lo que la metáfora no dice:</strong> <Texto texto={suyo.no_dice} /></p>
			{/if}
			<h3>Un ejemplo</h3>
			<CodigoLeible codigo={suyo.ejemplo} etiqueta="Ejemplo de {textos.sinMarcas(hoja.titulo)}" />
			{#if suyo.guion && laminas.has(suyo.guion)}
				<p><a class="boton boton--secundario" href="/cuaderno/laminas/{suyo.guion}">Ver su lámina</a></p>
			{/if}
		{/if}
	{:catch e}
		{@render sinEjemplo(e)}
	{/await}
{:else if hoja.seccion === 'laminas'}
	<LaminaDelJuego id={hoja.id} desdeCuaderno />
{:else if hoja.seccion === 'articulos'}
	<Bocadillo quien="Escribano" texto={hoja.ficha.articulo} pequeno />
	<p class="tenue">
		{hoja.veces > 0
			? `Te lo has encontrado ${textos.cuantos(hoja.veces, 'vez', 'veces')} en las cajas.`
			: 'Todavía no te lo has encontrado en ninguna caja.'}
	</p>
	{#await leerEjemplos() then { errores }}
		{@const ejemplo = errores[hoja.id]}
		{#if ejemplo}
			<h3>Un programa al que le pasa</h3>
			<CodigoLeible codigo={ejemplo} etiqueta="Ejemplo del artículo {hoja.id}" />
		{/if}
	{:catch e}
		{@render sinEjemplo(e)}
	{/await}
	{#if hoja.ficha.arreglos.length > 0}
		<h3>Cómo se arregla</h3>
		<ol>
			{#each hoja.ficha.arreglos as arreglo, i (i)}
				<li>
					<Texto texto={arreglo.texto} />
					<span class="tenue coste">Coste: <Texto texto={arreglo.coste} /></span>
				</li>
			{/each}
		</ol>
	{/if}
	{#if /^E\d{4}$/.test(hoja.id)}
		<p>
			<a
				href="https://doc.rust-lang.org/error_codes/{hoja.id}.html"
				target="_blank"
				rel="external noopener"
				hreflang="en"
			>
				La explicación larga, en inglés<span class="solo-lector"> (se abre en otra pestaña)</span>
			</a>
		</p>
	{/if}
{:else if hoja.seccion === 'ideas'}
	<p>
		{hoja.idea.veces > 1 ? `Ya van ${hoja.idea.veces} fallos que apuntan` : 'Un fallo tuyo apunta'} a que esto se te mezcla. Se borra sola de aquí cuando aciertas otra rueda en la que se
		ve la diferencia.
	</p>
	{#if hoja.concepto}
		{#if sePractica}
			<p>
				<a class="boton boton--secundario" href="/practica/{hoja.concepto}">
					{hoja.idea.contraste ? 'Ver el reto de contraste' : 'Practicar esta llave'}
				</a>
			</p>
		{/if}
		<p><a href="/cuaderno/apuntes/{hoja.concepto}">Ver el apunte</a></p>
	{/if}
{/if}

{#if hoja.libro}
	{@const seccion = hoja.libro}
	<p>
		<a href={seccion.es} target="_blank" rel="external noopener">
			Leer en el Libro: {seccion.id} {seccion.titulo}<span class="solo-lector">
				(se abre en otra pestaña)</span
			>
		</a>
	</p>
{/if}

<style>
	h3 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1.125rem;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	ul,
	ol {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding-left: 1.25em;
	}
	/* Papel aparte: es una advertencia, no otra definición. */
	.no-dice {
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-ficha);
		background: var(--esmalte);
	}
	.coste {
		display: block;
		font-size: 1rem;
	}
	.resiste {
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-ficha);
		background: var(--aviso-fondo);
	}
	.marca {
		display: block;
		font-size: 1rem;
	}
</style>
