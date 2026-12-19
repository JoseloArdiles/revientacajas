<script lang="ts">
	// El código estático de los retos, sin CodeMirror (modos «Lectura» y «Huecos cortos», plan 6.5.9).
	//
	// - El código es texto real: se puede seleccionar, copiar y leer con un lector de pantalla.
	// - Cada línea es un elemento de una lista ordenada, para que el lector anuncie «elemento 4 de
	//   5», que equivale al número de línea (propuesta de CMP-15; se comprueba con NVDA en S8). Los
	//   números visibles son un contador de CSS oculto para el lector.
	// - Cada `@@id@@` es un `<input>` de verdad dentro de la línea, con su etiqueta
	//   («Hueco 2 de 3, línea 4»). Lo escrito se devuelve en `valores`, por identificador.
	// - En una lámina (spike S3), `lineaActual` marca la línea del paso con la flecha de latón, el
	//   fondo `--linea-actual` y `aria-current="step"`; `relacionadas`, las líneas que el error del
	//   Escribano ilumina (las marcas `---` de rustc).
	import './codigo.css';
	import { prepararCodigo } from './leible.ts';

	interface Props {
		/** El programa, con `@@id@@` para cada hueco. */
		codigo: string;
		/** Nombre de la región: «Código del reto». Se le añade el número de líneas. */
		etiqueta?: string;
		/** Lo escrito en cada hueco, por su identificador. */
		valores?: Record<string, string>;
		/** La línea del paso actual de una lámina (desde 1). */
		lineaActual?: number;
		/** Líneas relacionadas con el error del paso actual. */
		relacionadas?: number[];
	}

	let {
		codigo,
		etiqueta = 'Código del reto',
		valores = $bindable({}),
		lineaActual,
		relacionadas = []
	}: Props = $props();

	const preparado = $derived(prepararCodigo(codigo));
	const totalLineas = $derived(preparado.lineas.length);
	const totalHuecos = $derived(preparado.huecos.length);

	function escribir(id: string, valor: string) {
		// Reasignar el objeto entero (y no solo una clave) avisa al componente padre por `bind:`.
		valores = { ...valores, [id]: valor };
	}

	/** Ancho del hueco en caracteres: crece con lo escrito, con un mínimo de 4. */
	function ancho(id: string): string {
		return `${Math.max(4, (valores[id] ?? '').length + 1)}ch`;
	}
</script>

<div
	class="codigo-leible"
	role="region"
	aria-label={`${etiqueta}, ${totalLineas} ${totalLineas === 1 ? 'línea' : 'líneas'}`}
	translate="no"
	spellcheck="false"
>
	<!-- `role="list"`: con `list-style: none`, Safari y VoiceOver dejan de tratarla como lista. -->
	<ol role="list">
		{#each preparado.lineas as linea (linea.numero)}
			{@const actual = linea.numero === lineaActual}
			{@const relacionada = relacionadas.includes(linea.numero)}
			<li
				class={[actual && 'actual', relacionada && 'relacionada']}
				aria-current={actual ? 'step' : undefined}
				data-linea={linea.numero}
			>
				{#each linea.trozos as trozo, i (i)}
					{#if trozo.tipo === 'hueco'}
						<input
							class="hueco"
							type="text"
							value={valores[trozo.id] ?? ''}
							oninput={(e) => escribir(trozo.id, e.currentTarget.value)}
							style:width={ancho(trozo.id)}
							aria-label={`Hueco ${trozo.numero} de ${totalHuecos}, línea ${linea.numero}`}
							autocomplete="off"
							autocapitalize="off"
							spellcheck="false"
						/>
					{:else}
						<span class={[trozo.clase, trozo.zona && 'zona']}>{trozo.texto}</span>
					{/if}
				{/each}
				{#if relacionada}<span class="solo-lector"> (línea relacionada con el error)</span>{/if}
			</li>
		{/each}
	</ol>
</div>

<style>
	.codigo-leible {
		color: var(--texto);
		background: var(--pizarra);
		border: 1px solid var(--borde);
		border-radius: 8px;
		padding: 0.5rem 0;
		overflow-x: auto;
		font-family: var(--fuente-codigo);
		font-size: 1.125rem; /* el rem ya crece con el tamaño del texto (S8) */
		line-height: 1.56;
		font-variant-ligatures: none;
		font-feature-settings:
			'liga' 0,
			'dlig' 0;
		tab-size: 4;
	}
	ol {
		margin: 0;
		padding: 0;
		list-style: none;
		counter-reset: linea;
	}
	li {
		counter-increment: linea;
		white-space: pre;
		/* Una línea vacía conserva su altura. */
		min-height: 1.56em;
		padding-right: 0.75rem;
	}
	li::before {
		/* El texto tras «/» es el que lee el lector de pantalla: ninguno. */
		content: counter(linea) / '';
		display: inline-block;
		width: 3ch;
		margin-right: 1.5ch;
		text-align: right;
		color: var(--texto-tenue);
		font-variant-numeric: tabular-nums;
		user-select: none;
	}
	.hueco {
		font: inherit;
		color: inherit;
		background: var(--esmalte-alto);
		border: none;
		outline: 1px dashed var(--laton);
		outline-offset: 1px;
		border-radius: 2px;
		padding: 0;
		margin: 0 0.1ch;
	}
	.hueco:focus-visible {
		outline: 3px solid var(--laton);
		outline-offset: 2px;
	}
	/* La línea del paso actual: fondo `--linea-actual` y la flecha de latón en el margen. El fondo
	   se desliza en 160 ms (plan 6.9.7); con movimiento reducido, cambia sin transición. */
	li {
		position: relative;
		transition: background-color 160ms linear;
	}
	li.actual {
		background: var(--linea-actual);
	}
	li.actual::after {
		content: '▶' / '';
		position: absolute;
		left: 0.15ch;
		color: var(--laton);
	}
	li.relacionada {
		box-shadow: inset 3px 0 0 var(--laton);
		text-decoration: underline dashed var(--laton);
		text-underline-offset: 4px;
	}
	@media (prefers-reduced-motion: reduce) {
		li {
			transition: none;
		}
	}
	:global([data-movimiento='reducido']) li,
	:global([data-movimiento='ninguno']) li {
		transition: none;
	}
	.solo-lector {
		position: absolute;
		width: 1px;
		height: 1px;
		overflow: hidden;
		clip-path: inset(50%);
		white-space: nowrap;
	}
	.zona {
		outline: 1px dashed var(--laton);
		outline-offset: 1px;
		border-radius: 2px;
	}
</style>
