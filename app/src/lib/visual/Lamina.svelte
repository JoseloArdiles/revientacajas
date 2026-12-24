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
	// - Teclado: `←` y `→` cambian de paso; `Inicio` y `Fin` van al primero y al último.
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import type { GuionResuelto, PasoGuion } from '#lib/nucleo/laminas.ts';
	import Escenario from './Escenario.svelte';
	import Manivela from './Manivela.svelte';

	interface Propiedades {
		guion: GuionResuelto;
		/** Se ha cambiado de paso. */
		alIr?: (paso: number, haciaAtras: boolean) => void;
	}

	let { guion, alIr }: Propiedades = $props();

	let indice = $state(0);
	let aviso = $state('');
	const total = $derived(guion.pasos.length);
	const paso: PasoGuion = $derived.by(() => {
		const p = guion.pasos[Math.min(indice, total - 1)];
		if (!p) throw new Error(`La lámina ${guion.id} no tiene pasos`);
		return p;
	});
	const revision = $derived(guion.modo === 'revision');
	/** Se mira la lámina entera, y no el paso: así el aviso no aparece y desaparece. */
	const conTaquillas = $derived(guion.pasos.some((p) => p.escena.taquillas.length > 0));

	function ir(n: number) {
		const antes = indice;
		indice = Math.max(0, Math.min(total - 1, n - 1));
		aviso = '';
		if (indice !== antes) alIr?.(indice + 1, indice < antes);
	}

	function avisar(texto: string) {
		// Vaciar y volver a poner el texto: así se anuncia aunque sea el mismo de antes.
		aviso = '';
		requestAnimationFrame(() => (aviso = texto));
	}

	function teclado(e: KeyboardEvent) {
		const destino = e.target as HTMLElement;
		if (destino.closest('input, textarea, select, [contenteditable]')) return;
		const acciones: Record<string, () => void> = {
			ArrowRight: () => (paso.numero < total ? ir(paso.numero + 1) : avisar('Ya estás en el último paso.')),
			ArrowLeft: () => (paso.numero > 1 ? ir(paso.numero - 1) : avisar('Ya estás en el primer paso.')),
			Home: () => ir(1),
			End: () => ir(total)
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
<section class="lamina" aria-labelledby="lamina-nombre" onkeydown={teclado}>
	<header class="cabecera">
		<h2 id="lamina-nombre">Lámina: {guion.titulo}</h2>
		<div class="sellos">
			{#if revision}
				<span class="sello">Así lo lee el Escribano</span>
			{/if}
			{#if guion.optimizado}
				<span class="sello">Modo optimizado: <code>cargo run --release</code></span>
			{/if}
			{#if guion.simplificado}
				<span class="sello">Simplificado: {guion.simplificado}</span>
			{/if}
		</div>
	</header>

	<div class="cuerpo">
		<div class="col-codigo">
			<CodigoLeible
				codigo={guion.codigo}
				etiqueta="Código de la lámina"
				lineaActual={paso.linea}
				relacionadas={paso.error?.relacionadas ?? []}
			/>
			{#if !revision}
				<div class="terminal" aria-label="Salida del programa" role="region">
					{#if paso.escena.terminal.length === 0}
						<span class="vacia">Todavía no se ha impreso nada.</span>
					{:else}
						<pre>{paso.escena.terminal.join('\n')}</pre>
					{/if}
				</div>
			{/if}
		</div>

		<div class="col-escenario">
			<p class="rotulo">
				{#if paso.despues_del_error}
					<strong>Lo que vendría después</strong> (el programa no llega a existir)
				{:else}
					Estado después de la línea {paso.linea}
				{/if}
			</p>
			<div class="lienzo">
				<Escenario {paso} titulo="Lámina: {guion.titulo}" />
			</div>
			{#if conTaquillas}
				<p class="nota">Los números de taquilla son de ejemplo.</p>
			{/if}
			{#if paso.hipotesis}
				<aside class="hipotesis">
					<strong>Hipótesis, no pasa:</strong>
					{#each trozos(paso.hipotesis) as t, i (i)}{#if t.codigo}<code>{t.texto}</code
							>{:else}{t.texto}{/if}{/each}
				</aside>
			{/if}
			{#if paso.error}
				<div class="ficha" role="note" aria-label="Ficha del Escribano">
					<!-- Las normas sin artículo (los *lints*) se llaman por su nombre. -->
					{#if /^E\d+$/.test(paso.error.codigo)}
						<strong>Artículo {paso.error.codigo}</strong>, línea {paso.error.linea}.
					{:else}
						<strong>Norma <code>{paso.error.codigo}</code></strong>, línea {paso.error.linea}.
					{/if}
					{#each trozos(paso.error.mensaje.replace(/^(Artículo|Norma) \w+: /, '')) as t, i (i)}{#if t.codigo}<code
								>{t.texto}</code
							>{:else}{t.texto}{/if}{/each}
				</div>
			{/if}
		</div>
	</div>

	<div class="banda">
		<p class="narracion" aria-live="polite" aria-atomic="true" data-narracion>
			<span class="solo-lector"
				>Paso {paso.numero} de {total}{paso.despues_del_error
					? ', lo que vendría después'
					: ''}.
			</span>
			<span class="linea">Línea {paso.linea}:</span>
			{#each trozos(paso.narracion) as t, i (i)}{#if t.codigo}<code>{t.texto}</code
					>{:else}{t.texto}{/if}{/each}
		</p>
		<p class="solo-lector" role="status">{aviso}</p>
		<Manivela paso={paso.numero} {total} {ir} {avisar} />
		<p class="ayuda">
			Teclado: <kbd>←</kbd> paso atrás, <kbd>→</kbd> paso adelante, <kbd>Inicio</kbd> al principio
			y <kbd>Fin</kbd> hasta el final.
		</p>
		<details class="descripcion">
			<summary>Descripción exacta del paso</summary>
			<p>
				{#each trozos(paso.texto_equivalente) as t, i (i)}{#if t.codigo}<code>{t.texto}</code
					>{:else}{t.texto}{/if}{/each}
			</p>
		</details>
	</div>
</section>

<style>
	.lamina {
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
	.cuerpo {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
		gap: 24px;
		align-items: start;
	}
	@media (max-width: 900px) {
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
	.terminal pre {
		margin: 0;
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
	.descripcion summary {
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
