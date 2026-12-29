<script lang="ts">
	// Banco de pruebas del editor (spike S4). Solo existe en desarrollo (ver `+page.ts`).
	//
	// Sirve para dos cosas:
	// - la prueba manual con un teclado español o latinoamericano (docs/plan/spikes/s4-prueba-manual.md):
	//   el registro de teclas enseña qué eventos llegan al pulsar AltGr y las teclas muertas;
	// - las pruebas automáticas de Playwright (app/test/e2e/editor.spec.ts), que leen el mismo
	//   registro y el texto de los editores.
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import EditorRust from '#lib/codigo/EditorRust.svelte';
	import type { DiagnosticoRustc } from '#lib/codigo/diagnosticos.ts';
	import { rellenar } from '#lib/codigo/marcadores.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import muestra from './rustc-e0425.json';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import type { ModoColor } from '#lib/estado/catalogo.ts';

	// 1. Zona editable y diagnóstico. El programa sin marcadores es exactamente el que se pasó por
	// rustc 1.100.0 para obtener `rustc-e0425.json`: la línea 4 tiene «¿», «á» y «ñ» antes del error.
	const codigoZona = [
		'// Arregla la línea marcada: solo se escribe dentro del recuadro.',
		'fn main() {',
		'    let monedas = 250;',
		'    println!("¿Cuántas monedas quedan en el año? {}", @@arreglo:monedass@@);',
		'}',
		''
	].join('\n');
	const diagnosticos: DiagnosticoRustc[] = [muestra.diagnostico];
	let zonas = $state<Record<string, string>>({ arreglo: 'monedass' });

	// 2. Editor libre: sin marcadores, se puede escribir en todo el documento.
	let textoLibre = $state('');
	// `?atajos=originales` usa los atajos de CodeMirror sin quitar los que chocan con AltGr.
	const atajosOriginales = $derived(page.url.searchParams.get('atajos') === 'originales');

	// 3. Código leíble con huecos.
	const codigoHuecos = [
		'fn sellar(sobre: @@tipo@@) {',
		'    // El sobre se mueve aquí: ¿quién es su dueño ahora?',
		'    println!("Sellado: {sobre}");',
		'}',
		'',
		'fn main() {',
		'    let carta = String::from("Para el Jefe");',
		'    sellar(@@argumento@@);',
		'}',
		''
	].join('\n');
	let valoresHuecos = $state<Record<string, string>>({});
	const programaRelleno = $derived(rellenar(codigoHuecos, valoresHuecos));

	// 4. Registro de teclas.
	interface Entrada {
		n: number;
		evento: string;
		key: string;
		code: string;
		modificadores: string;
		componiendo: boolean;
		inputType: string;
		data: string;
		detenido: boolean;
		dondeEditor: string;
	}
	let registro = $state<Entrada[]>([]);
	let contador = 0;

	function modificadores(e: KeyboardEvent): string {
		const lista: string[] = [];
		if (e.ctrlKey) lista.push('Ctrl');
		if (e.altKey) lista.push('Alt');
		if (e.getModifierState?.('AltGraph')) lista.push('AltGraph');
		if (e.shiftKey) lista.push('Mayús');
		if (e.metaKey) lista.push('Meta');
		return lista.join('+');
	}

	function anotar(e: Event) {
		const destino = e.target instanceof Element ? e.target.closest('[data-editor]') : null;
		const entrada: Entrada = {
			n: ++contador,
			evento: e.type,
			key: e instanceof KeyboardEvent ? e.key : '',
			code: e instanceof KeyboardEvent ? e.code : '',
			modificadores: e instanceof KeyboardEvent ? modificadores(e) : '',
			componiendo:
				e instanceof KeyboardEvent || e instanceof InputEvent ? e.isComposing : e.type.startsWith('composition'),
			inputType: e instanceof InputEvent ? e.inputType : '',
			data: e instanceof InputEvent || e instanceof CompositionEvent ? (e.data ?? '') : '',
			detenido: false,
			dondeEditor: destino?.getAttribute('data-editor') ?? ''
		};
		// Escuchamos en fase de captura, antes que CodeMirror. Para saber si CodeMirror detuvo el
		// evento (`preventDefault`, por ejemplo porque un atajo se comió la tecla) hay que mirarlo
		// cuando ya ha pasado por todos: en la siguiente vuelta del bucle de eventos.
		setTimeout(() => {
			entrada.detenido = e.defaultPrevented;
			registro = [entrada, ...registro].slice(0, 300);
		}, 0);
	}

	const EVENTOS = [
		'keydown',
		'beforeinput',
		'compositionstart',
		'compositionupdate',
		'compositionend'
	] as const;

	onMount(() => {
		for (const tipo of EVENTOS) document.addEventListener(tipo, anotar, { capture: true });
		return () => {
			for (const tipo of EVENTOS) document.removeEventListener(tipo, anotar, { capture: true });
		};
	});

	// Para Playwright: el registro y los textos, sin tener que leer la tabla.
	$effect(() => {
		(window as unknown as { bancoS4: unknown }).bancoS4 = {
			registro: $state.snapshot(registro),
			textoLibre,
			zonas: $state.snapshot(zonas)
		};
	});

	function registroComoTexto(): string {
		const cabecera = [
			`Navegador: ${navigator.userAgent}`,
			`Idioma: ${navigator.language}`,
			`App de escritorio: ${esEscritorio() ? 'sí' : 'no'}`,
			`Texto del editor libre: ${JSON.stringify(textoLibre)}`,
			''
		];
		const filas = [...registro]
			.reverse()
			.map(
				(r) =>
					`${r.n}\t${r.evento}\tkey=${JSON.stringify(r.key)}\tcode=${r.code}\t${r.modificadores}` +
					`\tcomponiendo=${r.componiendo}\t${r.inputType}\tdata=${JSON.stringify(r.data)}` +
					`\t${r.detenido ? 'DETENIDO' : ''}`
			);
		return [...cabecera, ...filas].join('\n');
	}

	let copiado = $state('');
	async function copiar() {
		try {
			await navigator.clipboard.writeText(registroComoTexto());
			copiado = 'Registro copiado.';
		} catch {
			copiado = 'No se ha podido copiar: abre «El registro como texto» y cópialo a mano.';
		}
	}

	/** Cada carácter del texto con su código Unicode: así se distingue «´» (U+00B4) de «'» (U+0027). */
	const caracteres = $derived(
		[...textoLibre.slice(-60)].map((c) => ({
			c: c === '\n' ? '⏎' : c === ' ' ? '␠' : c,
			u: `U+${c.codePointAt(0)!.toString(16).toUpperCase().padStart(4, '0')}`
		}))
	);

	// Los tokens y el modo de color son ya los del juego (spike S8): se cambia el ajuste de verdad.
	function tema(valor: ModoColor) {
		ajustes.cambiar({ modoColor: valor });
	}
</script>

<svelte:head>
	<title>Banco de pruebas del editor (S4)</title>
</svelte:head>

<main id="contenido">
	<p><a href="/">Volver a la portada</a></p>
	<h1>Banco de pruebas del editor</h1>
	<p class="nota">
		Spike S4 · {esEscritorio() ? 'app de escritorio' : 'navegador'} · idioma {navigator.language}
	</p>
	<div class="temas" role="group" aria-label="Modo de color">
		<button type="button" onclick={() => tema('noche')}>Noche</button>
		<button type="button" onclick={() => tema('dia')}>Día</button>
		<button type="button" onclick={() => tema('sistema')}>Como el sistema</button>
	</div>

	<section aria-labelledby="t-zona">
		<h2 id="t-zona">1. Zona editable y diagnóstico</h2>
		<p>
			El subrayado tiene que caer exactamente sobre <code>monedass</code>, aunque la línea tenga «¿»,
			«á» y «ñ» antes. Solo se puede escribir dentro del recuadro de línea discontinua.
		</p>
		<div data-editor="zona">
			<EditorRust
				barra
				codigo={codigoZona}
				etiqueta="Editor: arreglar la línea 4"
				{diagnosticos}
				oncambio={(_texto, z) => (zonas = z)}
			/>
		</div>
		<p>Texto de la zona: <code data-testid="zona-arreglo">{zonas.arreglo}</code></p>
	</section>

	<section aria-labelledby="t-libre">
		<h2 id="t-libre">2. Editor libre</h2>
		<p>
			Escribe aquí con tu teclado: <code>{'{ } [ ] | \\ # ~ @ ^'}</code>, las vocales con tilde, la
			diéresis, la eñe y el acento grave. Debajo se ve cada carácter con su código Unicode.
		</p>
		{#if atajosOriginales}
			<p class="alerta">
				Este editor usa los atajos originales de CodeMirror (<code>?atajos=originales</code>): AltGr
				+ º no escribirá <code>\</code> en Windows.
			</p>
		{/if}
		<div data-editor="libre">
			<EditorRust
				barra
				codigo=""
				etiqueta="Editor libre"
				{atajosOriginales}
				oncambio={(texto) => (textoLibre = texto)}
			/>
		</div>
		<p>Texto exacto: <code data-testid="texto-libre">{JSON.stringify(textoLibre)}</code></p>
		<ol class="caracteres" aria-label="Últimos caracteres escritos, con su código">
			{#each caracteres as car, i (i)}
				<li><span class="car">{car.c}</span><span class="u">{car.u}</span></li>
			{/each}
		</ol>
	</section>

	<section aria-labelledby="t-leible">
		<h2 id="t-leible">3. Código leíble con huecos</h2>
		<CodigoLeible codigo={codigoHuecos} etiqueta="Código del reto" bind:valores={valoresHuecos} />
		<p>Programa que se compilaría:</p>
		<pre data-testid="programa-relleno">{programaRelleno}</pre>
	</section>

	<section aria-labelledby="t-registro">
		<h2 id="t-registro">4. Registro de teclas</h2>
		<p>
			Los eventos <code>keydown</code>, <code>beforeinput</code> y los de composición de toda la
			página, del más reciente al más antiguo. «Detenido» quiere decir que alguien (casi siempre un
			atajo de CodeMirror) llamó a <code>preventDefault</code>: si pasa con una tecla que tenía que
			escribir un carácter, ese carácter no llega.
		</p>
		<div class="acciones">
			<button type="button" onclick={copiar}>Copiar el registro</button>
			<button type="button" onclick={() => (registro = [])}>Vaciar</button>
			<span role="status">{copiado}</span>
		</div>
		<details>
			<summary>El registro como texto</summary>
			<pre>{registroComoTexto()}</pre>
		</details>
		<div class="tabla">
			<table>
				<thead>
					<tr>
						<th scope="col">n</th>
						<th scope="col">Evento</th>
						<th scope="col">key</th>
						<th scope="col">code</th>
						<th scope="col">Modificadores</th>
						<th scope="col">Componiendo</th>
						<th scope="col">inputType</th>
						<th scope="col">data</th>
						<th scope="col">Editor</th>
						<th scope="col">Detenido</th>
					</tr>
				</thead>
				<tbody>
					{#each registro as r (r.n)}
						<tr class:detenido={r.detenido}>
							<td>{r.n}</td>
							<td>{r.evento}</td>
							<td><code>{JSON.stringify(r.key)}</code></td>
							<td>{r.code}</td>
							<td>{r.modificadores}</td>
							<td>{r.componiendo ? 'sí' : ''}</td>
							<td>{r.inputType}</td>
							<td><code>{r.data ? JSON.stringify(r.data) : ''}</code></td>
							<td>{r.dondeEditor}</td>
							<td>{r.detenido ? 'sí' : ''}</td>
						</tr>
					{/each}
				</tbody>
			</table>
		</div>
	</section>
</main>

<style>
	:global(body) {
		margin: 0;
		background: var(--esmalte);
		color: var(--texto);
		font-family: var(--fuente-texto);
		line-height: 1.5;
	}
	:global(:focus-visible) {
		outline: 3px solid var(--laton);
		outline-offset: 2px;
	}
	main {
		max-width: 60rem;
		margin: 0 auto;
		padding: 1.5rem 1.25rem 4rem;
	}
	a {
		color: var(--texto);
	}
	section {
		margin-top: 2rem;
	}
	.nota {
		color: var(--texto-tenue);
	}
	.alerta {
		border-left: 4px solid var(--aviso);
		padding-left: 0.75rem;
	}
	.temas,
	.acciones {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		align-items: center;
	}
	button {
		font: inherit;
		color: var(--texto);
		background: var(--esmalte-alto);
		border: 1px solid var(--borde);
		border-radius: 4px;
		padding: 0.35rem 0.75rem;
		cursor: pointer;
	}
	pre {
		background: var(--pizarra);
		padding: 0.5rem 0.75rem;
		border-radius: 8px;
		overflow-x: auto;
	}
	.caracteres {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem;
		list-style: none;
		padding: 0;
	}
	.caracteres li {
		display: flex;
		flex-direction: column;
		align-items: center;
		min-width: 3.5rem;
		padding: 0.15rem;
		border: 1px solid var(--borde);
		border-radius: 4px;
		background: var(--pizarra);
	}
	.car {
		font-family: var(--fuente-codigo);
		font-size: 1.25rem;
	}
	.u {
		font-size: 0.7rem;
		color: var(--texto-tenue);
	}
	.tabla {
		max-height: 28rem;
		overflow: auto;
		border: 1px solid var(--borde);
	}
	table {
		border-collapse: collapse;
		width: 100%;
		font-size: 0.85rem;
	}
	th,
	td {
		padding: 0.2rem 0.4rem;
		border-bottom: 1px solid var(--borde);
		text-align: left;
		white-space: nowrap;
	}
	th {
		position: sticky;
		top: 0;
		background: var(--esmalte-alto);
	}
	tr.detenido {
		font-weight: 700;
	}
</style>
