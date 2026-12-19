// Zonas editables de CodeMirror (`@@id:texto@@`, plan 6.6.3 y CMP-16).
//
// Cómo funciona:
// 1. Un `StateField` guarda dónde está cada zona. Con cada cambio del documento, las posiciones se
//    trasladan (`mapPos`) para que la zona crezca o encoja con lo que se escribe dentro.
// 2. Un `changeFilter` mira cada transacción antes de aplicarla: si algún cambio cae fuera de
//    todas las zonas, la anula entera. Así, el código de alrededor no se puede tocar ni con el
//    teclado, ni pegando, ni con la barra de teclas, ni deshaciendo.
// 3. Unas decoraciones pintan el contorno discontinuo de cada zona (el estilo está en `tema.ts`).

import { EditorState, StateField, type Extension, type Range } from '@codemirror/state';
import { Decoration, EditorView, WidgetType, type DecorationSet } from '@codemirror/view';
import type { Zona } from './marcadores.ts';

/** Las zonas del documento actual. Se lee con `estado.field(campoZonas)`. */
export const campoZonas = StateField.define<readonly Zona[]>({
	create: () => [],
	update(zonas, tr) {
		if (!tr.docChanged) return zonas;
		return zonas.map((zona) => {
			// El segundo argumento dice hacia dónde se va la posición si se inserta justo en ella:
			// el principio se queda a la izquierda (-1) y el final se va a la derecha (1). Por eso lo
			// que se escribe en el borde de una zona queda dentro de ella, también en una zona vacía.
			const desde = tr.changes.mapPos(zona.desde, -1);
			const hasta = tr.changes.mapPos(zona.hasta, 1);
			return { id: zona.id, desde, hasta: Math.max(desde, hasta) };
		});
	},
	provide: (campo) => EditorView.decorations.from(campo, decorar)
});

/** Un recuadro vacío para que una zona sin texto se vea y se pueda encontrar. */
class ZonaVacia extends WidgetType {
	toDOM(): HTMLElement {
		const marca = document.createElement('span');
		marca.className = 'cm-zona-vacia';
		marca.setAttribute('aria-hidden', 'true');
		return marca;
	}
	override eq(): boolean {
		return true;
	}
	override ignoreEvent(): boolean {
		return false;
	}
}

const marcaZona = Decoration.mark({ class: 'cm-zona-editable' });
const zonaVacia = Decoration.widget({ widget: new ZonaVacia(), side: 1 });

function decorar(zonas: readonly Zona[]): DecorationSet {
	const rangos: Range<Decoration>[] = zonas.map((zona) =>
		zona.desde < zona.hasta ? marcaZona.range(zona.desde, zona.hasta) : zonaVacia.range(zona.desde)
	);
	// `true`: que CodeMirror las ordene; las zonas ya vienen en orden, pero no cuesta nada.
	return Decoration.set(rangos, true);
}

/**
 * Las zonas editables como extensión del editor.
 *
 * `alBloquear` se llama cuando el jugador intenta escribir o borrar fuera de las zonas, para que
 * la interfaz pueda decírselo («Aquí no se puede escribir...»). Los cambios hechos por programa
 * (sin `userEvent`) se anulan igual, pero sin aviso.
 */
export function zonasEditables(zonas: readonly Zona[], alBloquear?: () => void): Extension {
	const filtro = EditorState.changeFilter.of((tr) => {
		const actuales = tr.startState.field(campoZonas);
		let permitido = true;
		// `iterChangedRanges` da cada tramo cambiado en posiciones del documento de antes del cambio.
		tr.changes.iterChangedRanges((desde, hasta) => {
			if (!actuales.some((zona) => zona.desde <= desde && hasta <= zona.hasta)) permitido = false;
		});
		if (!permitido && alBloquear && (tr.isUserEvent('input') || tr.isUserEvent('delete'))) {
			// Un filtro no debería tener efectos: avisamos después de que termine la transacción.
			setTimeout(alBloquear, 0);
		}
		return permitido;
	});
	return [campoZonas.init(() => zonas), filtro];
}

/** El texto actual de cada zona, por su identificador. */
export function textoDeZonas(estado: EditorState): Record<string, string> {
	const resultado: Record<string, string> = {};
	for (const zona of estado.field(campoZonas, false) ?? []) {
		resultado[zona.id] = estado.doc.sliceString(zona.desde, zona.hasta);
	}
	return resultado;
}
