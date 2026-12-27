<script lang="ts">
	// Un trozo de una página del plan del Jefe: una frase, un programa, una lámina, una pregunta...
	import { porArticulo } from '#lib/cerradura/articulos.ts';
	import FichaEscribano from '#lib/cerradura/FichaEscribano.svelte';
	import Pregunta from '#lib/cerradura/Pregunta.svelte';
	import SalidaTerminal from '#lib/cerradura/SalidaTerminal.svelte';
	import CodigoLeible, { type Marca } from '#lib/codigo/CodigoLeible.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import EnVozAlta from '#lib/interfaz/EnVozAlta.svelte';
	import type { BloquePlan } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import LaminaDelJuego from './LaminaDelJuego.svelte';
	import MinijuegoDelJuego from './MinijuegoDelJuego.svelte';

	let { bloque, alContestar }: { bloque: BloquePlan; alContestar?: (reto: string, bien: boolean) => void } = $props();

	const seccion = $derived(
		bloque.tipo === 'Libro' ? juego.indice?.libro.find((s) => s.id === bloque.seccion) : undefined
	);
	const errores = $derived(bloque.tipo === 'Codigo' ? (bloque.errores ?? []) : []);
	const marcas = $derived(
		errores.map(
			({ linea }): Marca => ({ linea, clase: 'error', texto: 'aquí marca el error el Escribano' })
		)
	);

	/** Los minijuegos se piden como una lámina, y se distinguen por su nombre: `M1-carga-del-furgon`. */
	const esMinijuego = (id: string) => /^M\d/.test(id);

	let mirado = false;
	/** Es una de las pistas del giro. No se avisa de que lo sea: solo se apunta que se ha mirado. */
	function mirar(e: Event & { currentTarget: HTMLDetailsElement }, numero: number) {
		if (mirado || !e.currentTarget.open) return;
		mirado = true;
		void juego
			.jugar({ tipo: 'RegistrarExploracion', exploracion: { tipo: 'PistaDelGiro', numero } })
			.catch(console.error);
	}
</script>

{#if bloque.tipo === 'Texto' || bloque.tipo === 'Facil'}
	<div class="prosa"><Texto texto={bloque.texto} largo glosario /></div>
	<EnVozAlta texto={bloque.texto} que={bloque.texto.slice(0, 40)} />
{:else if bloque.tipo === 'Dialogo'}
	<Bocadillo quien={bloque.quien} texto={bloque.texto} />
{:else if bloque.tipo === 'Codigo'}
	<div class="codigo">
		<CodigoLeible codigo={bloque.codigo} etiqueta="Ejemplo" marcas={marcas.length > 0 ? marcas : undefined} />
		{#if bloque.salida !== undefined}
			<p>Esto es lo que {#if bloque.ensayo}dice <code translate="no">cargo test</code>{:else}imprime{/if}:</p>
			<SalidaTerminal salida={{ texto: bloque.salida, panico: bloque.panico }} />
		{/if}
		{#each porArticulo(errores) as suyos, i (i)}
			<FichaEscribano
				errores={suyos}
				ficha={juego.motor.ficha_de_error(suyos[0]?.codigo ?? '')}
				acertado={false}
				desplegado
			/>
		{/each}
	</div>
{:else if bloque.tipo === 'Lamina' && esMinijuego(bloque.guion)}
	<MinijuegoDelJuego id={bloque.guion} />
{:else if bloque.tipo === 'Lamina'}
	<LaminaDelJuego id={bloque.guion} />
{:else if bloque.tipo === 'Pregunta'}
	{@const { reto } = bloque}
	<Pregunta id={reto} alContestar={(bien) => alContestar?.(reto, bien)} />
{:else if bloque.tipo === 'Regla'}
	<section class="regla" aria-label="La regla">
		<h3>La regla</h3>
		<Texto texto={bloque.texto} largo glosario />
	</section>
{:else if bloque.tipo === 'Escribano'}
	<section aria-label="Lo que vigilará el Escribano">
		<h3>Lo que vigilará el Escribano</h3>
		<Bocadillo quien="Escribano" texto={bloque.texto} pequeno />
	</section>
{:else if bloque.tipo === 'Cuaderno'}
	<section class="nota" aria-label="Para tu cuaderno">
		<h3>Para tu cuaderno</h3>
		<Texto texto={bloque.texto} largo glosario />
	</section>
{:else if bloque.tipo === 'Simplificado'}
	<p class="simplificado"><strong>Simplificado.</strong> <Texto texto={bloque.texto} /></p>
{:else if bloque.tipo === 'Detalle'}
	{@const { pista } = bloque}
	<details ontoggle={(e) => mirar(e, pista)}>
		<summary>Mirar de cerca</summary>
		<p><em><Texto texto={bloque.texto} /></em></p>
	</details>
{:else if bloque.tipo === 'Libro' && seccion}
	<p>
		<a href={seccion.es} target="_blank" rel="external noopener">
			Leer más en el Libro: {seccion.id} {seccion.titulo}<span class="solo-lector">
				(se abre en otra pestaña)</span
			>
		</a>
	</p>
{/if}

<style>
	h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.125rem;
	}
	p {
		margin: 0;
	}
	.codigo {
		display: grid;
		gap: var(--esp-3);
		max-width: 46rem;
	}
	.regla,
	.nota {
		padding: var(--esp-4) var(--esp-5);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.regla {
		box-shadow:
			inset 4px 0 0 var(--laton),
			var(--relieve-1);
	}
	/* Un papel como el de los bocadillos, para lo que no dice nadie. */
	details {
		padding: 0 var(--esp-4);
		border-left: 3px solid var(--laton);
		border-radius: 0 var(--radio-ficha) var(--radio-ficha) 0;
		background: var(--hoja);
		box-shadow: var(--ficha);
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		font-weight: 600;
		cursor: pointer;
	}
	details p {
		max-width: var(--medida);
		padding-bottom: var(--esp-3);
	}
	.simplificado {
		color: var(--texto-tenue);
	}
</style>
