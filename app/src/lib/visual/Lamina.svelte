<script lang="ts">
	// La lámina completa (plan 6.9.9 y P-lámina del capítulo 4): título y sellos, el código con la
	// línea actual, el escenario, la narración, la manivela y, según el paso, la ficha del Escribano,
	// la hipótesis o la terminal.
	//
	// No decide nada sobre la memoria: todo llega calculado de Rust en `guion` (el guion resuelto
	// por el motor de memoria). Aquí solo se elige qué paso se ve.
	//
	// Accesibilidad:
	// - La narración de cada paso está en una región `aria-live="polite"`: al girar la manivela, el
	//   lector de pantalla dice «Paso 3 de 5, línea 3: ...» y la frase del autor.
	// - El dibujo es `role="img"` con título y descripción: la descripción es el texto equivalente,
	//   completo y exacto, que genera el motor.
	// - La línea actual del código lleva `aria-current="step"`.
	// - Teclado: `←` y `→` cambian de paso; `Inicio` y `Fin` van al primero y al último; `T` cambia entre el
	//   dibujo y la tabla, y Espacio la hace andar sola, salvo sobre un botón, que se pulsa.
	import { onMount, untrack } from 'svelte';
	import { queAtajoEs } from '#lib/cerradura/teclas.ts';
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { consejo } from '#lib/ferro/consejos.svelte.ts';
	import ConsejoLector from '#lib/interfaz/ConsejoLector.svelte';
	import EnVozAlta from '#lib/interfaz/EnVozAlta.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { GuionResuelto, PasoGuion } from '#lib/nucleo/laminas.ts';
	import { sinMarcas } from '#lib/textos.ts';
	import Escenario from './Escenario.svelte';
	import Formas, { formasDe } from './Formas.svelte';
	import { cintasAbiertas, cintasDe, duracionDelPaso } from './lamina.ts';
	import Manivela from './Manivela.svelte';
	import Tabla from './Tabla.svelte';
	import Traza from './Traza.svelte';

	interface Propiedades {
		guion: GuionResuelto;
		/**
		 * Mientras se piensa la respuesta, el último paso que se enseña. No se dice nada de lo que viene después, ni
		 * siquiera si el programa compila.
		 */
		hasta?: number;
		/** El paso por el que se abre. */
		empezar?: number;
		/**
		 * Tiene toda la pantalla: el dibujo se lleva más sitio y, si es estrecha, va delante del código, con la manivela
		 * siempre a mano abajo.
		 */
		amplia?: boolean;
		/** Se ha cambiado de paso. */
		alIr?: (paso: number, haciaAtras: boolean) => void;
	}

	let { guion: entero, hasta, empezar = 1, amplia = false, alIr }: Propiedades = $props();

	const id = $props.id();
	let seccion: HTMLElement;
	let indice = $state(untrack(() => empezar) - 1);
	let aviso = $state('');
	let comoTabla = $state(ajustes.valores.laminasTabla);
	/** La manivela gira sola. */
	let reproduciendo = $state(false);
	let ancho = $state(0);
	/** El dibujo primero y el código plegado: a lo ancho no caben los dos. */
	const apilada = $derived(amplia && ancho > 0 && ancho <= 800);
	/** Lo que mide la línea más larga del código, para darle ese sitio. */
	const columnas = $derived(Math.max(...entero.codigo.split('\n').map((l) => l.length)));
	const pensando = $derived(hasta !== undefined);
	const guion = $derived(pensando ? { ...entero, pasos: entero.pasos.slice(0, hasta) } : entero);
	const total = $derived(guion.pasos.length);
	const paso: PasoGuion = $derived.by(() => {
		const p = guion.pasos[Math.min(indice, total - 1)];
		if (!p) throw new Error(`La lámina ${guion.id} no tiene pasos`);
		return p;
	});
	const revision = $derived(guion.modo === 'revision' && !pensando);
	/** Se mira la lámina entera, y no el paso: así el aviso no aparece y desaparece. */
	const conTaquillas = $derived(
		guion.pasos.some((p) => p.disposicion.nodos.some((n) => n.pieza.clase === 'taquilla'))
	);
	/** Las líneas que señala el Escribano, además de la del paso: la firma que no se cumple, por ejemplo. */
	const relacionadas = $derived.by(() => {
		if (!paso.error) return [];
		const { linea, relacionadas } = paso.error;
		return linea === paso.linea ? relacionadas : [linea, ...relacionadas];
	});

	const formas = $derived(formasDe(guion.pasos));
	const cintas = $derived(pensando ? cintasAbiertas(cintasDe(guion), paso.linea) : cintasDe(guion));
	/** El casillero que se señala con el puntero, desde el código o desde el dibujo. */
	let senalados = $state.raw<string[]>([]);
	const alSenalar = (cuales: string[]) => (senalados = cuales);

	/** Ir a un paso a mano: si la manivela giraba sola, se para. */
	function ir(n: number) {
		reproduciendo = false;
		mover(n);
	}

	function mover(n: number) {
		const antes = indice;
		indice = Math.max(0, Math.min(total - 1, n - 1));
		aviso = '';
		if (indice !== antes) alIr?.(indice + 1, indice < antes);
	}

	function alternar() {
		if (!reproduciendo && paso.numero === total) mover(1);
		reproduciendo = !reproduciendo;
	}

	// Cada paso dura lo que se tarda en leerlo. Se para donde para el Escribano, para leer su ficha, y al final.
	$effect(() => {
		if (!reproduciendo) return;
		const espera = setTimeout(
			() => {
				mover(paso.numero + 1);
				if (paso.error || paso.numero === total) reproduciendo = false;
			},
			duracionDelPaso(paso, ajustes.valores.velocidadLaminas)
		);
		return () => clearTimeout(espera);
	});

	// «Avanzan solas»: empieza cuando se ve, no cuando se carga, que puede estar más abajo.
	onMount(() => {
		if (!ajustes.valores.laminasSolas || total < 2) return;
		const vigia = new IntersectionObserver(
			([vista]) => {
				if (!vista?.isIntersecting) return;
				vigia.disconnect();
				if (indice === 0) reproduciendo = true;
			},
			{ threshold: 0.4 }
		);
		vigia.observe(seccion);
		return () => vigia.disconnect();
	});

	function avisar(texto: string) {
		// Vaciar y volver a poner el texto: así se anuncia aunque sea el mismo de antes.
		aviso = '';
		requestAnimationFrame(() => (aviso = texto));
	}

	function teclado(e: KeyboardEvent) {
		const destino = e.target as HTMLElement;
		if (destino.closest('input, textarea, select, [contenteditable]')) return;
		if (queAtajoEs(e) === 'tabla') {
			e.preventDefault();
			comoTabla = !comoTabla;
			return;
		}
		if (e.ctrlKey || e.altKey || e.metaKey) return;
		const acciones: Record<string, (() => void) | false> = {
			ArrowRight: () => (paso.numero < total ? ir(paso.numero + 1) : avisar('Ya estás en el último paso.')),
			ArrowLeft: () => (paso.numero > 1 ? ir(paso.numero - 1) : avisar('Ya estás en el primer paso.')),
			Home: () => ir(1),
			End: () => ir(total),
			// En un botón o en un «Ver más», Espacio lo pulsa, como siempre.
			' ': !destino.closest('button, a, summary') && alternar
		};
		const accion = acciones[e.key];
		if (accion) {
			e.preventDefault();
			accion();
		}
	}

	/** Trozos de la narración: el texto entre comillas invertidas se pinta como código. */
	function trozos(texto: string): { codigo: boolean; texto: string }[] {
		return texto.split('`').map((t, i) => ({ codigo: i % 2 === 1, texto: t }));
	}
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section
	bind:this={seccion}
	class={['lamina', { amplia, apilada }]}
	bind:clientWidth={ancho}
	aria-labelledby="{id}-nombre"
	tabindex="-1"
	onkeydown={teclado}
>
	<header class="cabecera">
		<h2 id="{id}-nombre">
			Lámina: {#each trozos(guion.titulo) as t, i (i)}{#if t.codigo}<code>{t.texto}</code>{:else}{t.texto}{/if}{/each}
		</h2>
		<div class="sellos">
			{#if revision}
				<span class="sello">Así lo lee el Escribano</span>
			{/if}
			{#if guion.optimizado}
				<span class="sello">Modo optimizado: <code>cargo run --release</code></span>
			{/if}
			{#if guion.simplificado}
				<span class="sello"
					>Simplificado:
					{#each trozos(guion.simplificado) as t, i (i)}{#if t.codigo}<code>{t.texto}</code>{:else}{t.texto}{/if}{/each}</span
				>
			{/if}
		</div>
	</header>

	{#snippet codigo()}
		<CodigoLeible
			codigo={guion.codigo}
			etiqueta="Código de la lámina"
			lineaActual={paso.linea}
			{relacionadas}
			{cintas}
			enlace={{ nombres: guion.enlaces, senalados, alSenalar }}
		/>
		{#if cintas.length > 0}
			<div class="nota">
				<p>Las cintas del margen dicen cuánto dura cada uno, de izquierda a derecha:</p>
				<ul>
					{#each cintas as { id, variable, texto } (id)}
						<li><code translate="no">{variable}</code>: {texto}.</li>
					{/each}
				</ul>
			</div>
		{/if}
	{/snippet}
	{#snippet salida()}
		{#if guion.traza && !comoTabla}
			<!-- Lo que se imprime va en su última columna: no hace falta la terminal. -->
			<Traza {guion} paso={paso.numero} />
		{:else if !revision && !pensando}
			<div class="terminal" aria-label="Salida del programa" role="region">
				{#if paso.terminal.length === 0}
					<span class="vacia">Todavía no se ha impreso nada.</span>
				{:else}
					<pre>{paso.terminal.join('\n')}</pre>
				{/if}
			</div>
		{/if}
	{/snippet}
	{#snippet escenario()}
		{#if comoTabla}
			<Tabla {guion} paso={paso.numero} {ir} />
		{:else}
			<p class="rotulo">
				{#if paso.despues_del_error}
					<strong>Lo que vendría después</strong> (el programa no llega a existir)
				{:else}
					Estado después de la línea {paso.linea}
				{/if}
			</p>
			<div class="lienzo">
				<Escenario {paso} titulo="Lámina: {sinMarcas(guion.titulo)}" prefijo={id} {senalados} {alSenalar} />
			</div>
		{/if}
		{#if conTaquillas}
			<p class="nota">Los números de taquilla son de ejemplo.</p>
		{/if}
		{#if paso.hipotesis}
			<aside class="hipotesis">
				<strong>{paso.otra_vez ? 'En otra ejecución:' : 'Hipótesis, no pasa:'}</strong>
				{#each trozos(paso.hipotesis) as t, i (i)}{#if t.codigo}<code>{t.texto}</code
						>{:else}{t.texto}{/if}{/each}
			</aside>
		{/if}
		{#if paso.error}
			<div class="ficha" role="note" aria-label="Ficha del Escribano">
				<!-- Las normas sin artículo (los *lints*) se llaman por su nombre. -->
				{#if /^E\d+$/.test(paso.error.codigo)}
					<strong>{ajustes.valores.codigoError ? `Artículo ${paso.error.codigo}` : 'No compila'}</strong>, línea {paso.error.linea}:
				{:else if paso.error.codigo === 'sintaxis'}
					<strong>Un error sin artículo</strong>, línea {paso.error.linea}:
				{:else}
					<strong>Norma <code>{paso.error.codigo}</code></strong>, línea {paso.error.linea}:
				{/if}
				{#each trozos(paso.error.mensaje.replace(/^(Artículo \w+|Norma \w+|Sin artículo): /, '')) as t, i (i)}{#if t.codigo}<code
							>{t.texto}</code
						>{:else}{t.texto}{/if}{/each}
			</div>
		{/if}
	{/snippet}
	{#snippet narracion()}
		<p class="narracion" aria-live={ajustes.valores.narrarLaminas ? 'polite' : 'off'} aria-atomic="true" data-narracion>
			<span class="solo-lector"
				>Paso {paso.numero} de {total}{paso.despues_del_error
					? ', lo que vendría después'
					: ''}.
			</span>
			<span class="linea">Línea {paso.linea}:</span>
			{#each trozos(paso.narracion) as t, i (i)}{#if t.codigo}<code>{t.texto}</code
					>{:else}{t.texto}{/if}{/each}
		</p>
		<EnVozAlta texto={paso.narracion} que="la explicación de este paso" />
	{/snippet}
	{#snippet mandos()}
		<Manivela paso={paso.numero} {total} {reproduciendo} compacta={apilada} {ir} {alternar} {avisar} />
	{/snippet}

	{#if apilada}
		<!-- La línea actual, siempre a la vista: el código entero está plegado. -->
		<p class="linea-actual" aria-hidden="true">
			▶ <code>{guion.codigo.split('\n')[paso.linea - 1]?.trim()}</code>
		</p>
		<!-- Lo que pasa se lee junto al dibujo: debajo de él no se vería sin bajar. -->
		<div>{@render narracion()}</div>
		<div class="col-escenario">{@render escenario()}</div>
	{:else}
		<div class={['cuerpo', { 'con-tabla': comoTabla }]} style:--columnas={columnas} style:--cintas={cintas.length}>
			<div class="col-codigo">
				{@render codigo()}
				{@render salida()}
			</div>
			<div class="col-escenario">{@render escenario()}</div>
		</div>
	{/if}

	<div class="banda">
		{#if !apilada}{@render narracion()}{/if}
		{#if pensando}
			<p class="nota">La lámina se queda aquí, justo antes de lo que decide. El resto se ve al probar la combinación.</p>
		{/if}
		<p class="solo-lector" role="status">{aviso}</p>
		{#if apilada}
			{@render salida()}
			<details>
				<summary>Ver el código completo</summary>
				<div class="col-codigo">{@render codigo()}</div>
			</details>
		{:else}
			<!-- Ampliada va en un diálogo, y Ferro se quedaría detrás. -->
			<div {@attach !amplia && consejo('lamina')}>{@render mandos()}</div>
			<p class="ayuda">
				Teclado: <kbd>←</kbd> paso atrás, <kbd>→</kbd> paso adelante, <kbd>Inicio</kbd> al principio
				y <kbd>Fin</kbd> hasta el final.
			</p>
		{/if}
		<div>
			<button type="button" class="ver" onclick={() => (comoTabla = !comoTabla)}>
				<Icono nombre={comoTabla ? 'ojo' : 'tabla'} tam={20} />{comoTabla ? 'Ver el dibujo' : 'Ver como tabla'}
			</button>
		</div>
		{#if formas.length > 0}
			<details>
				<summary>Qué significa cada forma</summary>
				<Formas {formas} />
			</details>
		{/if}
		<details>
			<summary>Descripción exacta del paso</summary>
			<p>
				{#each trozos(paso.texto_equivalente) as t, i (i)}{#if t.codigo}<code>{t.texto}</code
					>{:else}{t.texto}{/if}{/each}
			</p>
		</details>
		<ConsejoLector sobre="lamina" />
	</div>
	{#if apilada}<div class="fija">{@render mandos()}</div>{/if}
</section>

<style>
	/* Las dos columnas dependen de su ancho, no del de la ventana: en el Cuaderno tiene menos sitio. */
	.lamina {
		container-type: inline-size;
		display: grid;
		gap: 16px;
		color: var(--texto);
		font-family: var(--fuente-texto);
	}
	.cabecera {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 8px 16px;
	}
	h2 {
		margin: 0;
		font-size: 1.35rem;
	}
	.sellos {
		display: flex;
		gap: 8px;
		flex-wrap: wrap;
	}
	.sello {
		border: 2px solid var(--granate-texto);
		color: var(--granate-texto);
		border-radius: 4px;
		padding: 2px 10px;
		font-weight: 700;
		transform: rotate(-2deg);
	}
	/* La orden se lee entera: partida en dos líneas parecen dos órdenes. */
	.sello code {
		white-space: nowrap;
	}
	/*
	 * Mitad y mitad, salvo que alguna línea del código no quepa en la suya: entonces crece, sin dejar el dibujo en menos de
	 * 440 px. El ancho del código: 0,6 em por letra, los números, las cintas y el relleno.
	 */
	.cuerpo {
		--codigo: calc((var(--columnas) + 4.5) * 0.675rem * var(--escala-codigo, 1) + var(--cintas) * 0.75rem + 1.5rem);
		display: grid;
		grid-template-columns: max(50% - 12px, min(var(--codigo), 58%, 100% - 464px)) minmax(0, 1fr);
		gap: 24px;
		align-items: start;
	}
	@container (max-width: 800px) {
		.cuerpo {
			grid-template-columns: minmax(0, 1fr);
		}
	}
	.col-codigo,
	.col-escenario {
		display: grid;
		gap: 12px;
		min-width: 0;
	}
	.rotulo,
	.nota {
		margin: 0;
		font-size: 0.875rem;
		color: var(--texto-tenue);
	}
	.nota :is(p, ul) {
		margin: 0;
		padding-left: 0;
	}
	.nota ul {
		padding-left: 1.25rem;
	}
	.lienzo {
		background: var(--pizarra);
		border-radius: 12px;
		padding: 12px;
		border: 1px solid color-mix(in srgb, var(--borde) 40%, transparent);
	}
	.hipotesis {
		border: 2px dashed var(--borde);
		border-radius: 8px;
		padding: 8px 12px;
	}
	.ficha {
		border: 2px solid var(--error);
		border-radius: 8px;
		padding: 8px 12px;
		background: var(--esmalte-alto);
	}
	.terminal {
		background: var(--pizarra);
		border-radius: 6px;
		padding: 8px 12px;
		min-height: 2.5em;
		font-family: var(--fuente-codigo);
	}
	/* Una línea larga baja a la siguiente: con barra de desplazamiento, en el móvil empujaría la página entera. */
	.terminal pre {
		margin: 0;
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.terminal .vacia {
		color: var(--texto-tenue);
		font-family: var(--fuente-texto);
	}
	.banda {
		display: grid;
		gap: 12px;
		padding: 16px 20px;
		border-radius: 20px;
		background: var(--esmalte-alto);
	}
	.narracion {
		margin: 0;
		font-size: 1.125rem;
		line-height: 1.55;
		max-width: 70ch;
		min-height: 3.2em;
	}
	.narracion .linea {
		font-weight: 700;
	}
	code {
		font-family: var(--fuente-codigo);
		font-size: 0.95em;
	}
	.ayuda {
		margin: 0;
		font-size: 0.875rem;
		color: var(--texto-tenue);
	}
	kbd {
		font-family: var(--fuente-codigo);
		padding: 0 6px;
		border-radius: 4px;
		background: var(--pizarra);
		color: var(--texto);
	}
	section:focus {
		outline: none;
	}
	.con-tabla {
		grid-template-columns: minmax(0, 1fr);
	}
	/* A pantalla completa, el código no necesita más que sus líneas: lo que sobra es para el dibujo. */
	.amplia .cuerpo:not(.con-tabla) {
		grid-template-columns: minmax(min(55cqi, var(--codigo)), 2fr) minmax(0, 3fr);
	}
	.linea-actual {
		margin: 0;
		padding: var(--esp-2) var(--esp-3);
		border-radius: 8px;
		overflow-wrap: anywhere;
		background: var(--linea-actual);
	}
	/* En una rejilla, lo que se pega abajo no sale de su fila. */
	.apilada {
		display: flex;
		flex-direction: column;
	}
	.fija {
		position: sticky;
		z-index: 1;
		bottom: 0;
		margin-inline: calc(-1 * var(--esp-3));
		padding: var(--esp-3) var(--esp-3) max(var(--esp-3), var(--banda-sonido, 0px));
		border-top: 2px solid var(--laton);
		background: var(--esmalte-alto);
	}
	.ver {
		padding: 0;
		border: 0;
		background: none;
		gap: 8px;
		text-decoration: underline;
		text-underline-offset: 5px;
	}
	/* La flecha de «se puede abrir», que el navegador quita al alinear el texto con el icono. */
	summary::before {
		content: '▸' / '';
		width: 1.25rem;
	}
	[open] > summary::before {
		content: '▾' / '';
	}
	:is(summary, .ver) {
		cursor: pointer;
		color: var(--laton);
		font-weight: 600;
		min-height: 44px;
		display: inline-flex;
		align-items: center;
	}
	.solo-lector {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}
</style>
