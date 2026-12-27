<script lang="ts">
	// El editor de código Rust (CMP-16, spike S4).
	//
	// CodeMirror no se importa aquí: solo sus tipos (`import type` desaparece al compilar). El
	// editor de verdad llega con `import('./editor.ts')` al montar el componente. Mientras tanto se
	// ve el mismo código como texto, para que la página no salte cuando el editor aparece.
	//
	// El código se fija al crear el editor. Para cambiar de programa, crea otro editor (por
	// ejemplo, envolviéndolo en `{#key reto.id}`): así no se mezcla el historial de deshacer.
	import { onMount } from 'svelte';
	import './codigo.css';
	import BarraTeclasRust from './BarraTeclasRust.svelte';
	import type { DiagnosticoRustc } from './diagnosticos.ts';
	import type { ControlEditor } from './editor.ts';
	import { textoYZonas } from './marcadores.ts';
	import { seParten } from './partir.ts';
	import { esTactil } from './tactil.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';

	interface Props {
		/** El programa, con marcadores `@@id:texto@@` para las zonas editables (o sin ninguno). */
		codigo: string;
		/** Nombre accesible del editor: «Editor: guardar_botin». */
		etiqueta: string;
		/** Diagnósticos de `rustc --error-format=json` que se subrayan. */
		diagnosticos?: readonly DiagnosticoRustc[];
		/** Muestra la barra de teclas de Rust debajo. Si no se dice, según Ajustes: en las pantallas táctiles. */
		barra?: boolean;
		/** Solo para el banco de pruebas: los atajos de CodeMirror sin quitar los que chocan con AltGr. */
		atajosOriginales?: boolean;
		oncambio?: (texto: string, zonas: Record<string, string>) => void;
		oncompilar?: () => void;
		/** Qué hace Ctrl + Intro, para decirlo. */
		alCompilar?: string;
	}

	let {
		codigo,
		etiqueta,
		diagnosticos = [],
		barra,
		atajosOriginales = false,
		oncambio,
		oncompilar,
		alCompilar = 'compila'
	}: Props = $props();

	const conBarra = $derived.by(() => {
		if (barra !== undefined) return barra;
		const cuando = ajustes.valores.teclasRust;
		return cuando === 'siempre' || (cuando === 'automatica' && esTactil());
	});

	// Identificador único por editor, para enlazar la ayuda con `aria-describedby`.
	const id = $props.id();
	const idAyuda = `${id}-ayuda`;

	let padre: HTMLDivElement;
	let control = $state<ControlEditor | undefined>();
	let error = $state('');
	let linea = $state(1);
	let columna = $state(1);
	let aviso = $state('');

	// Lo que se ve mientras carga: el código sin los marcadores.
	const textoProvisional = $derived.by(() => {
		try {
			return textoYZonas(codigo).texto;
		} catch {
			return codigo;
		}
	});

	onMount(() => {
		let desmontado = false;
		let creado: ControlEditor | undefined;
		import('./editor.ts')
			.then(({ crearEditor }) => {
				if (desmontado) return;
				creado = crearEditor({
					padre,
					codigo,
					etiqueta,
					idAyuda,
					atajosOriginales,
					autocompletado: ajustes.valores.autocompletado,
					alCambiar(texto, zonas) {
						aviso = '';
						oncambio?.(texto, zonas);
					},
					alMoverCursor(l, c) {
						linea = l;
						columna = c;
					},
					alBloquear() {
						aviso =
							'Aquí no se puede escribir: solo dentro de los recuadros de línea discontinua.';
					},
					alCompilar: oncompilar
				});
				control = creado;
			})
			.catch((e: unknown) => {
				error = `No se ha podido cargar el editor: ${String(e)}`;
			});
		return () => {
			desmontado = true;
			creado?.destruir();
		};
	});

	// Cada vez que cambian los diagnósticos (o cuando el editor termina de cargar), se repintan.
	$effect(() => {
		control?.ponerDiagnosticos(diagnosticos);
	});

	function insertar(texto: string) {
		if (!control) return;
		control.insertar(texto);
		// El foco vuelve al editor para seguir escribiendo.
		control.enfocar();
	}
</script>

<div class="editor-rust">
	{#if error}
		<p class="error" role="alert">{error}</p>
	{/if}
	{#if !control}
		<!-- Mientras llega CodeMirror: el mismo código, como texto, con el mismo marco. -->
		<pre class="provisional" aria-busy="true" aria-label={`${etiqueta} (cargando)`}>{textoProvisional}</pre>
	{/if}
	<div class={{ partida: seParten() }} bind:this={padre}></div>

	<p class="estado">
		<span>Línea {linea}, columna {columna}.</span>
		<!-- Esta frase es la descripción accesible del editor: se lee al entrar en él. -->
		<span id={idAyuda}
			>Escape y después Tab salen del editor.{oncompilar ? ` Ctrl + Intro ${alCompilar}.` : ''}</span
		>
	</p>
	<p class="aviso" role="status">{aviso}</p>

	{#if conBarra}
		<BarraTeclasRust oninsertar={insertar} editor={etiqueta} />
	{/if}
</div>

<style>
	.provisional {
		margin: 0;
		padding: 0.5rem 0.75rem 0.5rem 3.5rem;
		font-family: var(--fuente-codigo);
		font-size: calc(1.125rem * var(--escala-codigo, 1)); /* el rem ya crece con el tamaño del texto (S8) */
		line-height: 1.56;
		color: var(--texto);
		background: var(--pizarra);
		border: 1px solid var(--borde);
		border-radius: 8px;
		white-space: pre;
		overflow-x: auto;
	}
	/* Lo mismo que hace `EditorView.lineWrapping`: CodeMirror mira el estilo y se adapta. */
	.partida :global(.cm-content) {
		flex-shrink: 1;
		white-space: break-spaces;
		word-break: break-word;
		hyphens: none;
		overflow-wrap: anywhere;
	}
	.estado {
		display: flex;
		flex-wrap: wrap;
		gap: 0 1rem;
		margin: 0.25rem 0 0;
		font-size: 0.875rem;
		color: var(--texto-tenue);
	}
	.aviso {
		min-height: 1.5em;
		margin: 0;
		font-size: 0.875rem;
	}
	.error {
		color: var(--error);
	}
</style>
