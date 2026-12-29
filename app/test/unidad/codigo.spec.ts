// Pruebas de las funciones puras del editor y del código leíble (spike S4).
// No abren navegador: Playwright las ejecuta en Node, en el proyecto `unidad`.

import { defaultKeymap } from '@codemirror/commands';
import { expect, test } from '@playwright/test';
import {
	columnaAUtf16,
	documentoDeTexto,
	tramoAPosiciones,
	utf16AColumna
} from '../../src/lib/codigo/columnas.ts';
import { subrayadosDeRustc } from '../../src/lib/codigo/diagnosticos.ts';
import { ponerNombres, prepararCodigo } from '../../src/lib/codigo/leible.ts';
import {
	ErrorMarcador,
	leerMarcadores,
	rellenar,
	textoYZonas
} from '../../src/lib/codigo/marcadores.ts';
import { sinChoquesConAltGr } from '../../src/lib/codigo/teclado.ts';
import muestra from '../../src/routes/dev/editor/rustc-e0425.json' with { type: 'json' };

// El programa que se pasó por rustc 1.100.0 para obtener `rustc-e0425.json`.
const PROGRAMA = [
	'// Arregla la línea marcada: solo se escribe dentro del recuadro.',
	'fn main() {',
	'    let monedas = 250;',
	'    println!("¿Cuántas monedas quedan en el año? {}", monedass);',
	'}',
	''
].join('\n');

test.describe('columnas de rustc a CodeMirror', () => {
	test('sin tildes, la columna 1 es el desplazamiento 0', () => {
		expect(columnaAUtf16('let x = 5;', 1)).toBe(0);
		expect(columnaAUtf16('let x = 5;', 5)).toBe(4);
	});

	test('las tildes y la eñe cuentan como un carácter y una unidad UTF-16', () => {
		const linea = '    let año = "pequeño"; let x: u32 = "ñ";';
		// rustc 1.100.0 dice que `u32` empieza en la columna 33 (comprobado a mano).
		expect(linea.slice(columnaAUtf16(linea, 33), columnaAUtf16(linea, 36))).toBe('u32');
	});

	test('un emoji es un carácter para rustc pero dos unidades UTF-16', () => {
		const linea = '    println!("¿Qué? 😀 {}", zz);';
		// rustc 1.100.0: `zz` va de la columna 28 a la 30.
		const desde = columnaAUtf16(linea, 28);
		expect(desde).toBe(28); // 27 caracteres antes, uno de ellos de dos unidades
		expect(linea.slice(desde, columnaAUtf16(linea, 30))).toBe('zz');
		expect(utf16AColumna(linea, desde)).toBe(28);
	});

	test('una columna más allá del final se queda al final de la línea', () => {
		expect(columnaAUtf16('fn', 10)).toBe(2);
	});

	test('el diagnóstico real de rustc cae sobre `monedass`, y por bytes no', () => {
		const doc = documentoDeTexto(PROGRAMA);
		const tramo = muestra.diagnostico.spans[0]!;
		const { desde, hasta } = tramoAPosiciones(doc, tramo);
		expect(PROGRAMA.slice(desde, hasta)).toBe('monedass');
		// Lo que pasaría usando `byte_start`: «¿», «á» y «ñ» ocupan 2 bytes, así que se corre 3.
		expect(PROGRAMA.slice(tramo.byte_start, tramo.byte_end)).not.toBe('monedass');
		expect(new TextEncoder().encode(PROGRAMA).slice(tramo.byte_start, tramo.byte_end)).toEqual(
			new TextEncoder().encode('monedass')
		);
	});

	test('subrayadosDeRustc da un error con el código y la ayuda', () => {
		const [s] = subrayadosDeRustc(documentoDeTexto(PROGRAMA), muestra.diagnostico);
		expect(s?.gravedad).toBe('error');
		expect(s?.mensaje).toContain('[E0425]');
		expect(s?.mensaje).toContain('help: a local variable with a similar name exists');
	});
});

test.describe('marcadores @@', () => {
	test('distingue huecos y zonas', () => {
		expect(leerMarcadores('fn f(x: @@tipo@@) { @@cuerpo:x + 1@@ }')).toEqual([
			{ tipo: 'texto', texto: 'fn f(x: ' },
			{ tipo: 'hueco', id: 'tipo' },
			{ tipo: 'texto', texto: ') { ' },
			{ tipo: 'zona', id: 'cuerpo', texto: 'x + 1' },
			{ tipo: 'texto', texto: ' }' }
		]);
	});

	test('las zonas quedan en el texto limpio, con tildes y saltos de línea', () => {
		const { texto, zonas } = textoYZonas('// ¿año?\nlet a = @@z:"ñu"\n + 1@@;@@h@@');
		expect(texto).toBe('// ¿año?\nlet a = "ñu"\n + 1;');
		expect(zonas).toEqual([
			{ id: 'z', desde: 17, hasta: 26 },
			{ id: 'h', desde: 27, hasta: 27 }
		]);
		expect(texto.slice(17, 26)).toBe('"ñu"\n + 1');
	});

	test('rellenar pone los valores y deja el texto inicial de las zonas sin tocar', () => {
		const codigo = 'sellar(@@a@@, @@b:botin@@, @@c@@);';
		expect(rellenar(codigo, { a: 'carta' })).toBe('sellar(carta, botin, );');
		expect(rellenar(codigo, { b: '&botin', c: '1' })).toBe('sellar(, &botin, 1);');
	});

	test('un identificador repetido o un @@ sin cerrar es un error claro', () => {
		expect(() => leerMarcadores('@@a@@ @@a@@')).toThrow(ErrorMarcador);
		expect(() => leerMarcadores('let x = @@a;')).toThrow('sin cerrar');
	});
});

test.describe('código leíble', () => {
	test('trocea por líneas, resalta y numera los huecos', () => {
		const { lineas, huecos } = prepararCodigo('fn f(x: @@tipo@@) {\n    @@cuerpo@@\n}\n');
		expect(lineas).toHaveLength(3);
		expect(huecos).toEqual([
			{ id: 'tipo', numero: 1, linea: 1 },
			{ id: 'cuerpo', numero: 2, linea: 2 }
		]);
		expect(lineas[0]?.trozos[0]).toEqual({ tipo: 'texto', texto: 'fn', clase: 'cr-clave', zona: false });
	});

	test('los comentarios llevan su clase y nada más tiene color propio', () => {
		const { lineas } = prepararCodigo('// ¿Quién?\nlet s: String = "oro"; // fin');
		const clases = lineas.flatMap((l) => l.trozos.map((t) => (t.tipo === 'texto' ? t.clase : '')));
		expect(clases).toContain('cr-comentario');
		expect(clases).toContain('cr-tipo');
		expect(clases).toContain('cr-cadena');
	});
});

test.describe('atajos y AltGr', () => {
	test('quita Mod-Alt-\\ (reindentar), que en Windows se come AltGr + º', () => {
		const antes = defaultKeymap.map((a) => a.key);
		const despues = sinChoquesConAltGr(defaultKeymap).map((a) => a.key);
		expect(antes).toContain('Mod-Alt-\\');
		expect(despues).not.toContain('Mod-Alt-\\');
		// Los atajos con teclas con nombre se quedan.
		expect(despues).toContain('Mod-Alt-ArrowUp');
	});
});

test('cada nombre queda en su trozo, y el resto de la línea sigue igual', () => {
	const codigo = 'let maleta = botin;\nprintln!("{maleta}");';
	const { lineas } = prepararCodigo(codigo);
	const nombres = [
		{ linea: 1, columna: 14, largo: 5, casilleros: ['c5'] },
		{ linea: 1, columna: 5, largo: 6, casilleros: ['c6'] },
		{ linea: 2, columna: 12, largo: 6, casilleros: ['c6'] }
	];
	const trozos = lineas.map((l) => ponerNombres(l, nombres));
	const texto = trozos.map((l) => l.map((t) => (t.tipo === 'texto' ? t.texto : '')).join(''));
	expect(texto.join('\n')).toBe(codigo);
	const conNombre = trozos.flat().filter((t) => t.casilleros);
	expect(conNombre.map((t) => t.tipo === 'texto' && t.texto)).toEqual(['maleta', 'botin', 'maleta']);
	expect(conNombre[1]!.casilleros).toEqual(['c5']);
});
