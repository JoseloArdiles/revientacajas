<script lang="ts" module>
	/** Una marca en el margen de una línea, con lo que quiere decir. */
	export interface Marca {
		linea: number;
		clase: 'error' | 'panico' | 'mala' | 'buena' | 'pista';
		texto: string;
	}

	/** Una cinta de tiempo en el margen: de la línea en que algo empieza a la última en que cuenta. */
	export interface CintaDeTiempo {
		id: string;
		clase: 'dueno' | 'visita' | 'obra';
		desde: number;
		hasta: number;
		/** Desde esta línea va rayada: ha entregado su llave. */
		movido?: number;
		/** Desde esta línea va en rojo: lo que mira ya no existe. */
		sobresale?: number;
		/** Sigue más abajo, y todavía no se dice hasta dónde. */
		abierta?: boolean;
		/** Las cintas a las que la ata una firma: en su primera línea, un hilo de latón va de una a otra. */
		atadas?: readonly string[];
		/** La última línea a la que puede llegar, si está atada. */
		tope?: number;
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
	// - Quien la enseña puede ponerle un tope de alto (`--tope-codigo`): si no cabe entera, se desplaza por
	//   dentro y, debajo, dice cuántas líneas quedan más abajo.
	import './codigo.css';
	import { untrack } from 'svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { NombreIcono } from '#lib/interfaz/iconos.ts';
	import { ponerNombres, prepararCodigo, type LineaLeible, type Nombre, type TrozoConNombre } from './leible.ts';
	import { seParten } from './partir.ts';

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
		seleccion?: {
			varias: boolean;
			elegidas: number[];
			/** Se ve lo elegido, pero ya no se cambia. */
			quieta?: boolean;
			alElegir: (lineas: number[]) => void;
		};
		cintas?: readonly CintaDeTiempo[];
		/** La línea de la que habla lo que se está leyendo al lado: una nota del mensaje de `rustc`. */
		senalada?: number;
		/** Lo que se lleva el botón «Copiar código». Sin ello, no hay botón. */
		copia?: () => string;
		/** Las variables del código que están en el dibujo de al lado, y los casilleros que se señalan ahora. */
		enlace?: { nombres: readonly Nombre[]; senalados: readonly string[]; alSenalar: (cuales: string[]) => void };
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
		seleccion,
		cintas = [],
		senalada,
		copia,
		enlace
	}: Props = $props();

	const grupo = $props.id();
	let region = $state<HTMLElement>();
	let lista = $state<HTMLElement>();
	/** Hay algo que no cabe: se desplaza, y con el teclado eso pide poder recibir el foco. */
	let desborda = $state(false);
	/** Tiene un tope de alto y no cabe entera, y las líneas que quedan por debajo de lo que se ve. */
	let masAlta = $state(false);
	let porDebajo = $state(0);
	let dicho = $state('');

	$effect(() => {
		if (!region || !lista) return;
		const caja = region;
		const medir = () => {
			ajustarHuecos(caja);
			masAlta = caja.scrollHeight > caja.clientHeight + 1;
			desborda = masAlta || caja.scrollWidth > caja.clientWidth;
			contarLasDeAbajo();
		};
		// Cambia con el ancho de la ventana y también al llegar la fuente del código.
		const vigia = new ResizeObserver(medir);
		vigia.observe(caja);
		vigia.observe(lista);
		return () => vigia.disconnect();
	});

	$effect(() => {
		// Al poner otra ficha o al escribir, el hueco cambia de ancho.
		void [valores, huecos.resueltos];
		if (region) ajustarHuecos(region);
	});

	/** Una línea cuenta como vista si se ve más de la mitad. */
	function contarLasDeAbajo() {
		if (!region || !lista) return;
		const fondo = region.getBoundingClientRect().top + region.clientTop + region.clientHeight;
		porDebajo = [...lista.children].filter((li) => {
			const { top, height } = li.getBoundingClientRect();
			return top + height / 2 > fondo;
		}).length;
	}

	const lineaDe = (cual: number) => lista?.children[cual - 1] as HTMLElement | undefined;

	/** Si está fuera de lo que se ve, la ventanilla se desplaza por dentro hasta dejarla en medio. */
	function asomar(cual: number) {
		const linea = lineaDe(cual);
		if (!region || !linea) return;
		const { top, bottom } = region.getBoundingClientRect();
		const suya = linea.getBoundingClientRect();
		if (suya.top >= top && suya.bottom <= bottom) return;
		region.scrollTop += (suya.top + suya.bottom - top - bottom) / 2;
	}

	// Lo que hay que mirar está a la vista: la línea que marca el resultado o una pista y, al empezar, el primer hueco.
	const primeraMarca = $derived(marcas?.length ? Math.min(...marcas.map((m) => m.linea)) : undefined);
	$effect(() => {
		if (!masAlta) return;
		const hueco = untrack(() => preparado.lineas.find((l) => l.trozos.some((t) => t.tipo === 'hueco')));
		const cual = primeraMarca ?? hueco?.numero;
		if (cual) asomar(cual);
	});

	/** Lleva el foco a la ventanilla: «Saltar al código». */
	export function enfocar() {
		if (!region) return;
		if (!desborda) region.tabIndex = -1;
		region.focus();
	}

	/** Lleva la ventanilla y el foco a esa línea. */
	export function irA(cual: number) {
		const linea = lineaDe(cual);
		if (!linea) return;
		asomar(cual);
		linea.tabIndex = -1;
		linea.focus({ preventScroll: true });
		linea.scrollIntoView({ block: 'nearest' });
	}

	async function copiar() {
		try {
			await navigator.clipboard.writeText(copia?.() ?? '');
			dicho = 'Copiado.';
		} catch {
			dicho = 'No se ha podido copiar. Puedes seleccionarlo y copiarlo a mano.';
		}
	}

	/**
	 * En una pantalla estrecha, una ficha larga no cabe ni en un renglón para ella sola: empieza donde empieza el código, sin
	 * sangría, y su letra encoge lo justo para que se lea entera. Donde se escribe, nunca por debajo de 16 px: un iPhone
	 * ampliaría la página al tocarlo.
	 */
	function ajustarHuecos(caja: HTMLElement) {
		const minimo = huecos.conFichas || huecos.resueltos ? 0.5 : 0.89;
		for (const hueco of caja.querySelectorAll<HTMLInputElement>('.hueco')) {
			const { style } = hueco;
			style.fontSize = style.marginLeft = style.maxWidth = '';
			const linea = hueco.closest('li');
			if (!seParten() || !linea?.firstElementChild) continue;
			const borde = linea.getBoundingClientRect().right - parseFloat(getComputedStyle(linea).paddingRight) - 2;
			const { left, top, width, height } = hueco.getBoundingClientRect();
			const entera = esLaLineaEntera(hueco, linea);
			// Ya probado, detrás lleva si estaba bien: va en su renglón, si no hay que encoger demasiado para eso.
			const veredicto = entera && hueco.nextElementSibling;
			const detras =
				veredicto && veredicto.matches('.veredicto')
					? veredicto.getBoundingClientRect().width + parseFloat(getComputedStyle(veredicto).marginLeft)
					: 0;
			if (left + width + detras <= borde) continue;
			// Lo que ocupa lo que lleva puesto: el hueco suele ser más ancho, para que no cambie con cada ficha.
			const lleno = (width * (hueco.value.length + 1)) / parseFloat(style.width);
			const encoger = (desde: number) => {
				const conVeredicto = borde - detras - desde;
				const sitio = conVeredicto < minimo * lleno ? borde - desde : conVeredicto;
				const escala = Math.max(minimo, sitio / lleno);
				if (escala < 1) style.fontSize = `${escala * 100}%`;
				if (sitio >= escala * lleno) style.maxWidth = `${sitio}px`;
			};
			if (entera) {
				// Solo lleva delante la sangría: va en su mismo renglón, y la conserva si casi cabe.
				style.maxWidth = '0';
				const suyo = hueco.getBoundingClientRect().left;
				style.maxWidth = '';
				const casi = (borde - suyo) / width >= Math.max(minimo, 0.8);
				const desde = casi ? suyo : (linea.querySelector('.sangria')?.getBoundingClientRect().left ?? suyo);
				style.marginLeft = `${desde - suyo}px`;
				encoger(desde);
				continue;
			}
			const inicio = linea.firstElementChild.getBoundingClientRect().left;
			style.marginLeft = `${Math.min(0, inicio - left)}px`;
			encoger(Math.min(inicio, left));
			// Con dos letras delante, ahora cabría en el renglón de arriba, encima de ellas.
			if (hueco.getBoundingClientRect().top > top - height / 2) continue;
			style.marginLeft = '';
			encoger(left);
		}
	}

	/** En esa línea no hay nada antes que el hueco, salvo espacios. */
	function esLaLineaEntera(hueco: HTMLInputElement, linea: HTMLElement): boolean {
		if (linea.querySelector('.hueco') !== hueco) return false;
		const delante = document.createRange();
		delante.setStart(linea, 0);
		delante.setEndBefore(hueco);
		return !delante.toString().trim();
	}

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

	const trozosDe = (linea: LineaLeible): TrozoConNombre[] =>
		enlace ? ponerNombres(linea, enlace.nombres) : linea.trozos;

	/** Con cuántos espacios empieza: si la línea se parte, lo de abajo se mete dos más. */
	function sangria({ trozos: [primero] }: LineaLeible): number {
		return primero?.tipo === 'texto' ? primero.texto.length - primero.texto.trimStart().length : 0;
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
	class={['codigo-leible', { 'con-margen': marcas || seleccion, 'con-cintas': cintas.length > 0, 'con-flecha': lineaActual, partida: seParten() }]}
	style:--cintas={cintas.length || undefined}
	onscroll={masAlta ? contarLasDeAbajo : undefined}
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
					senalada === linea.numero && 'senalada',
					marca && `marcada ${marca.clase}`
				]}
				aria-current={actual ? 'step' : undefined}
				data-linea={linea.numero}
				style:--sangria={sangria(linea) || undefined}
			>
				<!-- Sin espacios entre un bloque y el siguiente: aquí cuentan, y moverían el código (y saldrían al copiarlo). -->
				{#each cintas as { id, clase, desde, hasta, movido = Infinity, sobresale = Infinity, abierta, atadas, tope }, i (id)}
					{@const n = linea.numero}
					{#if n >= desde && n <= hasta}
						<span
							class={['cinta', clase, { empieza: n === desde, acaba: n === hasta && !abierta, abierta: n === hasta && abierta, movida: n >= movido, roja: n >= sobresale }]}
							style:--i={i}
						></span>
					{/if}{#if atadas && n === desde}
						{@const nudos = [...atadas.map((a) => cintas.findIndex((c) => c.id === a)), i].sort((a, b) => a - b)}
						<span class="hilo" style:--i={nudos[0]} style:--n={i - (nudos[0] ?? i)}></span
						>{#each nudos as nudo (nudo)}<span class="hilo nudo" style:--i={nudo}></span>{/each}
					{/if}{#if n === tope}<span class="hilo tope" style:--i={i}></span>{/if}
				{/each}{#if marca}<span class="marca"><Icono nombre={ICONOS[marca.clase]} tam={20} /></span
					>{/if}{#if seleccion && linea.trozos.length > 0}
					<input
						class="tocar"
						type={seleccion.varias ? 'checkbox' : 'radio'}
						name={grupo}
						checked={elegida}
						disabled={seleccion.quieta}
						onchange={() => tocar(linea.numero)}
						aria-label="Línea {linea.numero}"
					/>
				{/if}{#each trozosDe(linea) as trozo, i (i)}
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
					{:else if trozo.casilleros && enlace}
						{@const suyos = trozo.casilleros}
						<!-- Pasar por encima lo señala en el dibujo. Quien no usa el ratón lo tiene en la descripción y en la tabla. -->
						<!-- svelte-ignore a11y_no_static_element_interactions -->
						<span
							class={[trozo.clase, 'nombre', { senalado: suyos.some((c) => enlace.senalados.includes(c)) }]}
							onpointerenter={() => enlace.alSenalar(suyos)}
							onpointerleave={() => enlace.alSenalar([])}>{trozo.texto}</span
						>
					{:else}
						{@const espacios = i === 0 ? sangria(linea) : 0}
						{#if espacios > 0}<span class="sangria">{trozo.texto.slice(0, espacios)}</span
							>{/if}{#if trozo.texto.length > espacios}<span class={[trozo.clase, trozo.zona && 'zona']}
								>{#each trozo.texto.slice(espacios).split(/(->)/) as parte, n (n)}{#if n % 2}<span class="flecha">{parte}</span
										>{:else}{parte}{/if}{/each}</span
							>{/if}
					{/if}
				{/each}{#if relacionada}<span class="solo-lector"> (línea relacionada con el error)</span
					>{/if}{#if marca}<span class="solo-lector"> ({marca.texto})</span>{/if}
			</li>
		{/each}
	</ol>
</div>
{#if masAlta || copia}
	<div class="pie">
		<!-- El lector de pantalla ya dice cuántas líneas hay y las lee todas. -->
		{#if porDebajo > 0}
			<span class="mas" aria-hidden="true">
				Hay {porDebajo} {porDebajo === 1 ? 'línea' : 'líneas'} más abajo ▾
			</span>
		{/if}
		{#if copia}
			<span role="status">{dicho}</span>
			<button type="button" class="boton boton--texto" onclick={() => void copiar()}>
				<Icono nombre="copiar" tam={18} />Copiar código
			</button>
		{/if}
	</div>
{/if}

<style>
	.codigo-leible {
		/* Lo que ocupan el número, el aire que lleva detrás y cada espacio de la sangría. */
		--numero: 3ch;
		--aire: 1.5ch;
		--paso: 1ch;
		color: var(--texto);
		background: var(--pizarra);
		border: 1px solid var(--borde);
		border-radius: 8px;
		padding: 0.5rem 0;
		overflow: auto;
		max-height: var(--tope-codigo, none);
		font-family: var(--fuente-codigo);
		font-size: calc(1.125rem * var(--escala-codigo, 1)); /* el rem ya crece con el tamaño del texto (S8) */
		line-height: 1.56;
		hyphens: none;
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
		width: var(--numero);
		margin-right: var(--aire);
		text-align: right;
		color: var(--texto-tenue);
		font-variant-numeric: tabular-nums;
		user-select: none;
	}
	.sangria {
		letter-spacing: calc(var(--paso) - 1ch);
	}
	/* En un móvil, con cuatro niveles no quedaría sitio para el código: cada uno entra la mitad. */
	@media (max-width: 640px) {
		.codigo-leible {
			--numero: 2ch;
			--aire: 1ch;
			--paso: 0.5ch;
		}
		/* La flecha de la línea del paso taparía el número: se corre un poco, sin quitarle sitio al código. */
		.con-flecha {
			--numero: 2.5ch;
			--aire: 0.5ch;
		}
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
	@media (max-width: 640px) {
		li.actual::after {
			left: 0;
			font-size: 0.55em;
			line-height: 2.8;
		}
	}
	/* La línea de la que habla una nota del mensaje: un cerco, para que no se confunda con la del paso ni con las marcas. */
	/* La que lleva el foco es a la que se ha ido desde el mensaje de `rustc`: con el ratón, el navegador no pone cerco. */
	li:is(.senalada, :focus) {
		/* Aquí, contorno: va y viene con el ratón, y un borde movería el código. */
		outline: var(--borde-elegido, none);
		outline-offset: -3px;
		background: var(--linea-actual);
		box-shadow:
			inset 4px 0 0 var(--laton),
			inset 0 0 0 1px var(--laton);
	}
	li:focus-visible {
		outline: var(--foco-anillo);
		outline-offset: -3px;
	}
	.pie {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 0 var(--esp-3);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.pie button {
		gap: var(--esp-1);
		font-size: 1rem;
	}
	.mas {
		margin-right: auto;
		color: var(--laton);
		font-weight: 600;
	}
	li.relacionada {
		box-shadow: inset 3px 0 0 var(--laton);
		text-decoration: underline dashed var(--laton);
		text-underline-offset: 4px;
	}
	/* Las líneas que se tocan y las que llevan marca: el icono va delante del número. */
	.con-margen li {
		--margen: 1.75rem;
		padding-left: var(--margen);
	}
	/* Las cintas de tiempo, en su propio margen: gruesa la del dueño, a trazos la visita y doble la obra. */
	.con-cintas li {
		--margen: calc(var(--cintas) * 0.75rem + 0.5rem);
		padding-left: var(--margen);
	}
	.con-cintas li.actual::after {
		left: calc(var(--margen) - 0.1rem);
	}
	.cinta {
		--color: var(--mem-dueno);
		position: absolute;
		left: calc(0.4rem + var(--i) * 0.75rem);
		top: 0;
		bottom: 0;
		width: 6px;
		background: var(--color);
	}
	.cinta.empieza {
		top: 0.35rem;
		border-radius: 3px 3px 0 0;
	}
	.cinta.acaba {
		bottom: 0.35rem;
		border-radius: 0 0 3px 3px;
	}
	.cinta.empieza.acaba {
		border-radius: 3px;
	}
	.cinta.abierta {
		mask-image: linear-gradient(#000 40%, transparent);
	}
	.cinta.visita {
		--color: var(--mem-compartido);
		background: repeating-linear-gradient(var(--color) 0 6px, transparent 6px 9px);
	}
	.cinta.obra {
		--color: var(--mem-mutable);
		background: linear-gradient(90deg, var(--color) 0 2px, transparent 2px 4px, var(--color) 4px);
	}
	.cinta.movida {
		--color: var(--mem-movido);
		background: repeating-linear-gradient(-45deg, var(--color) 0 2px, transparent 2px 4px);
	}
	.cinta.roja {
		--color: var(--error);
		background: repeating-linear-gradient(45deg, var(--color) 0 3px, transparent 3px 5px);
	}
	/* El hilo de latón de una firma: ata la cinta de lo que sale a las de lo que entró. El tope es el final de la más corta. */
	.hilo {
		position: absolute;
		left: calc(0.4rem + var(--i) * 0.75rem + 3px);
		top: calc(0.9rem - 1px);
		width: calc(var(--n) * 0.75rem);
		height: 3px;
		background: var(--laton);
	}
	.hilo.nudo {
		left: calc(0.4rem + var(--i) * 0.75rem - 2px);
		top: calc(0.9rem - 4.5px);
		box-sizing: border-box;
		width: 10px;
		height: 10px;
		border: 2.5px solid var(--laton);
		border-radius: 50%;
		background: var(--pizarra);
	}
	.hilo.tope {
		left: calc(0.4rem + var(--i) * 0.75rem - 3px);
		top: auto;
		bottom: 0.2rem;
		width: 12px;
	}
	.nombre {
		border-radius: 3px;
	}
	.senalado {
		background: color-mix(in srgb, var(--laton) 35%, transparent);
		box-shadow: 0 0 0 2px var(--laton);
	}
	/*
	 * Una línea que no cabe y se parte: lo que baja se mete dos espacios más, para que no parezca otra línea. La
	 * primera sale hacia la izquierda lo mismo que entran las demás.
	 */
	.partida ol {
		min-width: 0;
	}
	.partida li {
		--entra: calc(var(--numero) + var(--aire) + var(--sangria, 0) * var(--paso) + 2ch);
		padding-left: calc(var(--margen, 0px) + var(--entra));
		text-indent: calc(-1 * var(--entra));
		white-space: pre-wrap;
		overflow-wrap: anywhere;
	}
	.partida li::before,
	.partida li.actual::after,
	.partida li > * {
		text-indent: 0;
	}
	/* Sin esto, el navegador ve un guion y puede partir `->` por la mitad. */
	.flecha {
		white-space: nowrap;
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
	.tocar:disabled {
		cursor: default;
	}
	li:has(.tocar:enabled:hover) {
		background: var(--linea-actual);
	}
	li.elegida {
		border: var(--borde-elegido, 0);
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
