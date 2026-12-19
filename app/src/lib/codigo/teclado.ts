// Teclado del editor: AltGr, teclas muertas y la salida con Escape y Tab (spike S4).

import { Prec, type Extension } from '@codemirror/state';
import { EditorView, type KeyBinding } from '@codemirror/view';

/**
 * Quita los atajos que chocan con AltGr.
 *
 * En Windows, AltGr llega al navegador como Ctrl + Alt: al escribir `\` con un teclado español
 * (AltGr + º), el evento `keydown` trae `key: "\\"`, `ctrlKey: true` y `altKey: true`. CodeMirror
 * busca primero un atajo con ese nombre exacto («Ctrl-Alt-\\»), y su `defaultKeymap` trae
 * `Mod-Alt-\\` (reindentar la selección), que en Windows y Linux es justo Ctrl-Alt-\\. Resultado:
 * el atajo se come la tecla y la barra invertida nunca se escribe. CodeMirror solo protege a AltGr
 * en su segundo intento (cuando busca por la tecla sin modificadores), no en el primero.
 *
 * Por eso quitamos cualquier atajo que combine Ctrl (o Mod) con Alt y un solo carácter: con un
 * teclado español o latinoamericano, ese carácter puede ser uno que se escribe con AltGr. Los
 * atajos con teclas con nombre (`Mod-Alt-ArrowUp`) se quedan.
 */
export function sinChoquesConAltGr(atajos: readonly KeyBinding[]): KeyBinding[] {
	return atajos.filter(
		(atajo) => !chocaConAltGr(atajo.key) && !chocaConAltGr(atajo.win) && !chocaConAltGr(atajo.linux)
	);
}

function chocaConAltGr(nombre: string | undefined): boolean {
	if (!nombre) return false;
	// «Mod-Alt-\\» se parte en ["Mod", "Alt", "\\"]. El guion final de «Ctrl--» es la tecla «-».
	const partes = nombre.split(/-(?!$)/);
	const tecla = partes.pop() ?? '';
	const conCtrl = partes.some((p) => p === 'Mod' || p === 'Ctrl' || p === 'Control' || p === 'c');
	const conAlt = partes.some((p) => p === 'Alt' || p === 'a');
	// `[...tecla].length` cuenta caracteres, no unidades UTF-16.
	return conCtrl && conAlt && [...tecla].length === 1;
}

const MODIFICADORES = new Set(['Shift', 'Control', 'Alt', 'AltGraph', 'Meta', 'CapsLock']);

/**
 * `Escape` y después `Tab` sacan el foco del editor, sin límite de tiempo (CMP-16).
 *
 * CodeMirror ya lo hace de serie, pero solo durante 2 segundos después de `Escape`: quien navega
 * despacio con un lector de pantalla se queda atrapado. Aquí, `Escape` activa el «modo de salida»
 * (`setTabFocusMode(true)`) hasta que se pulsa cualquier otra tecla que no sea `Tab` o un
 * modificador, o hasta que el editor pierde el foco. Va con la máxima precedencia para que ningún
 * atajo de `Escape` (por ejemplo, cerrar un aviso) lo adelante.
 */
export function salidaConEscape(): Extension {
	let armada = false;
	const desarmar = (vista: EditorView) => {
		if (!armada) return;
		vista.setTabFocusMode(false);
		armada = false;
	};
	return Prec.highest(
		EditorView.domEventHandlers({
			keydown(evento, vista) {
				if (evento.key === 'Escape') {
					vista.setTabFocusMode(true);
					armada = true;
				} else if (evento.key !== 'Tab' && !MODIFICADORES.has(evento.key)) {
					desarmar(vista);
				}
				// `false`: no consumimos la tecla; el resto de CodeMirror la sigue viendo.
				return false;
			},
			blur(_evento, vista) {
				desarmar(vista);
				return false;
			}
		})
	);
}
