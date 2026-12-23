<script lang="ts" module>
	/** Una marca en el margen de una línea, con lo que quiere decir. */
	export interface Marca {
		linea: number;
		clase: 'error' | 'panico' | 'mala' | 'buena' | 'pista';
		texto: string;
	}

	/** Cómo se rellenan los huecos. Sin esto, son campos en los que se escribe sin más. */
	export interface ComoSonLosHuecos {
		/** Cuántas letras caben en cada uno, para que no crezcan nada más empezar. */
		anchos?: Record<string, number>;
		/** Se rellenan con fichas: no se escribe en ellos, y Supr quita la que haya. */
		conFichas?: boolean;
		/** Ya se ha probado: cuáles estaban bien. No se puede cambiar nada. */
		resueltos?: Record<string, boolean>;
		alEntrar?: (id: string) => void;
		/** Cómo se llaman, para el lector de pantalla: «Zona 1 de 2, línea 4». */
		nombre?: string;
	}
</script>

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
	// - Con `seleccion`, cada línea es un botón de opción (o una casilla): se responde tocando el código.
	//   `marcas` pone un icono en el margen: dónde está el error, cuál era la línea buena...
	import './codigo.css';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { NombreIcono } from '#lib/interfaz/iconos.ts';
	import { prepararCodigo } from './leible.ts';

	interface Props {
		/** El programa, con `@@id@@` para cada hueco. */
		codigo: string;
		/** Nombre de la región: «Código del reto». Se le añade el número de líneas. */
		etiqueta?: string;
		/** Lo escrito en cada hueco, por su identificador. */
		valores?: Record<string, string>;
		huecos?: ComoSonLosHuecos;
		/** La línea del paso actual de una lámina (desde 1). */
		lineaActual?: number;
		/** Líneas relacionadas con el error del paso actual. */
		relacionadas?: number[];
		/** Aunque no haya ninguna, deja su sitio en el margen: así el código no se mueve al ponerlas. */
		marcas?: Marca[];
		/** Las líneas se pueden tocar. */
		seleccion?: { varias: boolean; elegidas: number[]; alElegir: (lineas: number[]) => void };
	}

	const ICONOS: Record<Marca['clase'], NombreIcono> = {
		error: 'error',
		panico: 'linterna',
		mala: 'error',
		buena: 'exito',
		pista: 'ojo'
	};

	let {
		codigo,
		etiqueta = 'Código del reto',
		valores = $bindable({}),
		huecos = {},
		lineaActual,
		relacionadas = [],
		marcas,
		seleccion
	}: Props = $props();

	const grupo = $props.id();
	let region = $state<HTMLElement>();
	let lista = $state<HTMLElement>();
	/** Hay líneas que no caben: se desplaza de lado, y con el teclado eso pide poder recibir el foco. */
	let desborda = $state(false);

	$effect(() => {
		if (!region || !lista) return;
		const caja = region;
		const medir = () => (desborda = caja.scrollWidth > caja.clientWidth);
		// Cambia con el ancho de la ventana y también al llegar la fuente del código.
		const vigia = new ResizeObserver(medir);
		vigia.observe(caja);
		vigia.observe(lista);
		return () => vigia.disconnect();
	});

	const preparado = $derived(prepararCodigo(codigo));
	const totalLineas = $derived(preparado.lineas.length);
	const totalHuecos = $derived(preparado.huecos.length);

	function escribir(id: string, valor: string) {
		// Reasignar el objeto entero (y no solo una clave) avisa al componente padre por `bind:`.
		valores = { ...valores, [id]: valor };
	}

	function tocar(linea: number) {
		if (!seleccion) return;
		const { varias, elegidas, alElegir } = seleccion;
		if (!varias) alElegir([linea]);
		else if (elegidas.includes(linea)) alElegir(elegidas.filter((l) => l !== linea));
		else alElegir([...elegidas, linea].sort((a, b) => a - b));
	}

	/** Ancho del hueco en caracteres: crece con lo escrito, con un mínimo de 4. */
	function ancho(id: string): string {
		return `${Math.max(4, huecos.anchos?.[id] ?? 0, (valores[id] ?? '').length + 1)}ch`;
	}

	function teclaEnHueco(e: KeyboardEvent & { currentTarget: HTMLInputElement }, id: string) {
		if (huecos.conFichas && !huecos.resueltos && ['Delete', 'Backspace'].includes(e.key)) {
			e.preventDefault();
			escribir(id, '');
		} else if (e.key === 'Enter' && !e.ctrlKey && !e.metaKey) {
			// Intro pasa al hueco siguiente, como en un formulario de papel.
			const todos = [...(region?.querySelectorAll<HTMLInputElement>('.hueco') ?? [])];
			todos[todos.indexOf(e.currentTarget) + 1]?.focus();
		}
	}
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div
	bind:this={region}
	class={['codigo-leible', (marcas || seleccion) && 'con-margen']}
	role="region"
	aria-label={`${etiqueta}, ${totalLineas} ${totalLineas === 1 ? 'línea' : 'líneas'}`}
	tabindex={desborda ? 0 : undefined}
	translate="no"
	spellcheck="false"
>
	<!-- `role="list"`: con `list-style: none`, Safari y VoiceOver dejan de tratarla como lista. -->
	<ol role="list" bind:this={lista}>
		{#each preparado.lineas as linea (linea.numero)}
			{@const actual = linea.numero === lineaActual}
			{@const relacionada = relacionadas.includes(linea.numero)}
			{@const marca = marcas?.find((m) => m.linea === linea.numero)}
			{@const elegida = seleccion?.elegidas.includes(linea.numero)}
			<li
				class={[
					actual && 'actual',
					relacionada && 'relacionada',
					elegida && 'elegida',
					marca && `marcada ${marca.clase}`
				]}
				aria-current={actual ? 'step' : undefined}
				data-linea={linea.numero}
			>
				{#if marca}<span class="marca"><Icono nombre={ICONOS[marca.clase]} tam={20} /></span>{/if}
				{#if seleccion && linea.trozos.length > 0}
					<input
						class="tocar"
						type={seleccion.varias ? 'checkbox' : 'radio'}
						name={grupo}
						checked={elegida}
						onchange={() => tocar(linea.numero)}
						aria-label="Línea {linea.numero}"
					/>
				{/if}
				{#each linea.trozos as trozo, i (i)}
					{#if trozo.tipo === 'hueco'}
						{@const bien = huecos.resueltos?.[trozo.id]}
						<input
							class={['hueco', bien === true && 'bien', bien === false && 'mal']}
							type="text"
							value={valores[trozo.id] ?? ''}
							oninput={(e) => escribir(trozo.id, e.currentTarget.value)}
							onfocus={() => huecos.alEntrar?.(trozo.id)}
							onkeydown={(e) => teclaEnHueco(e, trozo.id)}
							readonly={huecos.conFichas || !!huecos.resueltos}
							style:width={ancho(trozo.id)}
							aria-label={`${huecos.nombre ?? 'Hueco'} ${trozo.numero} de ${totalHuecos}, línea ${linea.numero}`}
							autocomplete="off"
							autocapitalize="off"
							{...{ autocorrect: 'off' }}
							spellcheck="false"
						/>{#if bien !== undefined}<span class={['veredicto', bien ? 'bien' : 'mal']}
								><Icono nombre={bien ? 'exito' : 'error'} tam={18} /><span class="solo-lector"
									>{bien ? ' (bien)' : ' (no es eso)'}</span
								></span
							>{/if}
					{:else}
						<span class={[trozo.clase, trozo.zona && 'zona']}>{trozo.texto}</span>
					{/if}
				{/each}
				{#if relacionada}<span class="solo-lector"> (línea relacionada con el error)</span>{/if}
				{#if marca}<span class="solo-lector"> ({marca.texto})</span>{/if}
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
		/* Tan ancha como su línea más larga: el fondo de la línea actual llega hasta el final. */
		min-width: max-content;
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
	.hueco.bien {
		outline: 2px solid var(--exito);
	}
	.hueco.mal {
		outline: 2px solid var(--error);
	}
	.veredicto {
		display: inline-block;
		margin-left: 0.5ch;
		vertical-align: -3px;
	}
	.veredicto.bien {
		color: var(--exito);
	}
	.veredicto.mal {
		color: var(--error);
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
	/* Las líneas que se tocan y las que llevan marca: el icono va delante del número. */
	.con-margen li {
		padding-left: 1.75rem;
	}
	.marca {
		position: absolute;
		left: 0.35rem;
		top: 0.2rem;
	}
	.error,
	.mala {
		background: color-mix(in srgb, var(--error-fondo) 70%, transparent);
	}
	:is(.error, .mala, .panico) .marca {
		color: var(--error);
	}
	.buena {
		background: color-mix(in srgb, var(--exito-fondo) 70%, transparent);
	}
	.buena .marca {
		color: var(--exito);
	}
	.pista {
		box-shadow: inset 3px 0 0 var(--laton);
	}
	.pista .marca {
		color: var(--laton);
	}
	/* El cono quieto de la linterna de la inspectora. */
	.panico {
		background: linear-gradient(90deg, var(--aviso-fondo), transparent);
	}
	/* El botón de opción de verdad cubre la línea entera: se pulsa en cualquier sitio. */
	.tocar {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: pointer;
	}
	li:has(.tocar) {
		min-height: 2.75rem;
		padding-block: 0.4rem;
	}
	li:has(.tocar:hover) {
		background: var(--linea-actual);
	}
	li.elegida {
		background: var(--linea-actual);
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	li:has(.tocar:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: -3px;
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
	/* Una zona son varios trozos seguidos, uno por color: el contorno los rodea a todos. */
	.zona {
		padding-block: 1px;
		border-block: 1px dashed var(--laton);
	}
	.zona:first-child,
	:not(.zona) + .zona {
		margin-left: -1px;
		border-left: 1px dashed var(--laton);
	}
	.zona:not(:has(+ .zona)) {
		margin-right: -1px;
		border-right: 1px dashed var(--laton);
	}
</style>
