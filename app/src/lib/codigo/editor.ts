// El editor de Rust con CodeMirror 6 (CMP-16 del plan, spike S4).
//
// Este módulo es **el único** que importa CodeMirror, y `EditorRust.svelte` lo carga con
// `import()` cuando aparece en pantalla. Así Vite lo separa en un trozo (*chunk*) aparte y la
// portada no lo paga: unos 80 KB con brotli, más 39 KB de la gramática de Lezer si la página no la
// tenía ya, que solo se descargan en el primer reto con edición (plan 6.12.1; lo mide
// `cargo xtask presupuesto`).
//
// No usamos el paquete `codemirror` (su `basicSetup`) porque arrastra la búsqueda y el plegado, que aquí
// no hacen falta. Elegimos las piezas una a una.

import {
	autocompletion,
	closeBrackets,
	closeBracketsKeymap,
	type CompletionContext,
	type CompletionResult
} from '@codemirror/autocomplete';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { rust } from '@codemirror/lang-rust';
import {
	bracketMatching,
	indentOnInput,
	indentUnit,
	syntaxHighlighting,
	syntaxTree
} from '@codemirror/language';
import { lintGutter, setDiagnostics, type Diagnostic } from '@codemirror/lint';
import { EditorState, type Extension } from '@codemirror/state';
import {
	EditorView,
	highlightActiveLine,
	highlightActiveLineGutter,
	keymap,
	lineNumbers,
	type KeyBinding
} from '@codemirror/view';
import { utf16AColumna } from './columnas.ts';
import { subrayadosDeRustc, type DiagnosticoRustc } from './diagnosticos.ts';
import { textoYZonas } from './marcadores.ts';
import { nombresDe, PALABRAS_CLAVE } from './palabras.ts';
import { resaltador } from './resaltado.ts';
import { tema } from './tema.ts';
import { salidaConEscape, sinChoquesConAltGr } from './teclado.ts';
import { textoDeZonas, zonasEditables } from './zonas.ts';

export interface OpcionesEditor {
	/** Dónde se monta el editor. */
	padre: HTMLElement;
	/** El código, con marcadores `@@id:texto@@` si solo se pueden editar unas zonas. */
	codigo: string;
	/** Nombre accesible del editor («Editor: guardar_botin»). */
	etiqueta: string;
	/** `id` del texto de ayuda que el lector de pantalla lee al entrar («Escape y después Tab...»). */
	idAyuda?: string;
	/**
	 * Solo para el banco de pruebas: usar el `defaultKeymap` de CodeMirror tal cual, sin quitar
	 * los atajos que chocan con AltGr, para poder ver el fallo.
	 */
	atajosOriginales?: boolean;
	/** Sugiere palabras clave y nombres del propio archivo. Apagado de serie: escribirlas ayuda a recordarlas. */
	autocompletado?: boolean;
	alCambiar?: (texto: string, zonas: Record<string, string>) => void;
	/** Línea y columna (las dos desde 1, la columna en caracteres, como `rustc`). */
	alMoverCursor?: (linea: number, columna: number) => void;
	/** Se intentó escribir fuera de las zonas editables. */
	alBloquear?: () => void;
	/** `Ctrl` + `Intro` (`Cmd` + `Intro` en Mac). */
	alCompilar?: () => void;
}

/** Lo que `EditorRust.svelte` puede hacer con el editor ya creado. */
export interface ControlEditor {
	vista: EditorView;
	texto(): string;
	zonas(): Record<string, string>;
	/** Sustituye los subrayados por los de estos diagnósticos de `rustc`. */
	ponerDiagnosticos(diagnosticos: readonly DiagnosticoRustc[]): void;
	/** Escribe en el cursor, como si se tecleara (pasa por el filtro de zonas). */
	insertar(texto: string): void;
	enfocar(): void;
	destruir(): void;
}

export function crearEditor(opciones: OpcionesEditor): ControlEditor {
	const { texto, zonas } = textoYZonas(opciones.codigo);
	const conZonas = zonas.length > 0;

	const atajos: KeyBinding[] = [
		...closeBracketsKeymap,
		...(opciones.atajosOriginales ? defaultKeymap : sinChoquesConAltGr(defaultKeymap)),
		...historyKeymap,
		// Tab indenta; Escape y después Tab sale (ver `salidaConEscape`).
		indentWithTab
	];
	if (opciones.alCompilar) {
		const alCompilar = opciones.alCompilar;
		atajos.unshift({
			key: 'Mod-Enter',
			run: () => {
				alCompilar();
				return true;
			}
		});
	}

	const extensiones: Extension[] = [
		lineNumbers(),
		highlightActiveLineGutter(),
		highlightActiveLine(),
		history(),
		indentOnInput(),
		bracketMatching(),
		// Cierre automático de paréntesis, corchetes, llaves y comillas (CMP-16).
		closeBrackets(),
		...(opciones.autocompletado
			? [
					autocompletion({ override: [sugerir], icons: false }),
					EditorState.phrases.of({ Completions: 'Sugerencias' })
				]
			: []),
		rust(),
		// Sangría de 4 espacios, la de `rustfmt` (CodeMirror pone 2 por defecto).
		indentUnit.of('    '),
		syntaxHighlighting(resaltador),
		lintGutter(),
		salidaConEscape(),
		keymap.of(atajos),
		tema,
		EditorView.contentAttributes.of({
			'aria-label': opciones.etiqueta,
			...(opciones.idAyuda ? { 'aria-describedby': opciones.idAyuda } : {}),
			// Ni corrector, ni autocorrección, ni mayúscula automática, ni traductor sobre el código.
			spellcheck: 'false',
			autocorrect: 'off',
			autocapitalize: 'off',
			translate: 'no'
		}),
		EditorView.updateListener.of((u) => {
			if (u.docChanged) opciones.alCambiar?.(u.state.doc.toString(), textoDeZonas(u.state));
			if (u.selectionSet || u.docChanged) {
				const cabeza = u.state.selection.main.head;
				const linea = u.state.doc.lineAt(cabeza);
				opciones.alMoverCursor?.(linea.number, utf16AColumna(linea.text, cabeza - linea.from));
			}
		})
	];
	if (conZonas) extensiones.push(zonasEditables(zonas, opciones.alBloquear));

	const vista = new EditorView({
		parent: opciones.padre,
		state: EditorState.create({
			doc: texto,
			extensions: extensiones,
			// Con zonas, el cursor empieza al final de la primera: listo para escribir.
			selection: conZonas && zonas[0] ? { anchor: zonas[0].hasta } : undefined
		})
	});

	return {
		vista,
		texto: () => vista.state.doc.toString(),
		zonas: () => textoDeZonas(vista.state),
		ponerDiagnosticos(diagnosticos) {
			const doc = vista.state.doc;
			const lista: Diagnostic[] = diagnosticos.flatMap((d) =>
				subrayadosDeRustc(doc, d).map((s) => ({
					from: s.desde,
					to: s.hasta,
					severity: s.gravedad,
					message: s.mensaje,
					source: 'rustc'
				}))
			);
			vista.dispatch(setDiagnostics(vista.state, lista));
		},
		insertar(nuevo) {
			vista.dispatch({
				...vista.state.replaceSelection(nuevo),
				scrollIntoView: true,
				userEvent: 'input.barra'
			});
		},
		enfocar: () => vista.focus(),
		destruir: () => vista.destroy()
	};
}

/** Las sugerencias para la palabra a medias. Dentro de un texto o de un comentario, ninguna. */
function sugerir(contexto: CompletionContext): CompletionResult | null {
	const palabra = contexto.matchBefore(/[\p{L}_][\p{L}\p{N}_]*/u);
	if (!palabra || (palabra.text.length < 2 && !contexto.explicit)) return null;
	if (/String|Char|Comment/.test(syntaxTree(contexto.state).resolveInner(contexto.pos, -1).name)) return null;
	return {
		from: palabra.from,
		options: [
			...PALABRAS_CLAVE.map((label) => ({ label, detail: 'palabra clave' })),
			...nombresDe(contexto.state.doc.toString(), contexto.pos).map((label) => ({ label, boost: 1 }))
		],
		validFor: /^[\p{L}\p{N}_]*$/u
	};
}
