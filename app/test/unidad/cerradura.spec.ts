// Las cuentas de la cerradura, las escenas y las rutas, sin navegador. Jugarlas de verdad está en
// `e2e/prologo.spec.ts`.
import { expect, test } from '@playwright/test';
import { esTexto, lineasDe, vanPlegados } from '../../src/lib/cerradura/archivos.ts';
import { dondeSale, porArticulo } from '../../src/lib/cerradura/articulos.ts';
import {
	anguloDe,
	angulos,
	caminoCorto,
	DE_CIFRAS,
	dientes,
	luzDeLaAguja,
	masCercana,
	polar
} from '../../src/lib/cerradura/dial.ts';
import {
	alEmpezar,
	arreglosEnPalabras,
	comoSeVe,
	conHuecos,
	conZonas,
	enOrden,
	lineaDeFicha,
	loProbado
} from '../../src/lib/cerradura/huecos.ts';
import { montar, mover, plegables, siguiente, textoDe } from '../../src/lib/cerradura/orden.ts';
import { otrasOpciones } from '../../src/lib/cerradura/otras.ts';
import { enPalabras, pasesDe } from '../../src/lib/cerradura/pases.ts';
import { programaDe } from '../../src/lib/cerradura/playground.ts';
import { relato, type LoQueHaPasado } from '../../src/lib/cerradura/relato.ts';
import { pasosDe } from '../../src/lib/escena/escena.ts';
import { conElCambio, loQuePasa } from '../../src/lib/cerradura/tipos.ts';
import type {
	Dictamen,
	Escena,
	Evento,
	Explicacion,
	Ficha,
	Respuesta,
	Veredicto,
	VistaCaja,
	VistaCuerpo,
	VistaPartida,
	VistaReto
} from '../../src/lib/nucleo/generado/nucleo.js';
import { cajaDeLaRuta, dondeSeguir, rutaDeRueda, rutaDelResumen } from '../../src/lib/rutas.ts';
import { bloques, enLinea } from '../../src/lib/texto/marcas.ts';

/** Un trozo de código partido en fichas, lo justo para estas pruebas. */
const fichas = (texto: string): Ficha[] =>
	texto
		.split(/("[^"]*"|\s+|\w+!?)/)
		.filter(Boolean)
		.flatMap((t) => (/^["\s\w]/.test(t) ? t : [...t]))
		.map((t) => ({
			texto: t,
			clase: /^\s/.test(t) ? 'Espacio' : t.startsWith('"') ? 'Texto' : /^\w/.test(t) ? 'Nombre' : 'Simbolo'
		})) as Ficha[];

test.describe('el dial', () => {
	test('las opciones se reparten en un arco, sin juntarse ni pasarse', () => {
		expect(angulos(4)).toEqual([-67.5, -22.5, 22.5, 67.5]);
		expect(angulos(2)).toEqual([-22.5, 22.5]);
		for (const n of [2, 3, 4, 5, 6]) expect(Math.max(...angulos(n))).toBeLessThan(90);
	});

	test('en «¿Compila?», cada lado se queda en su mitad', () => {
		const [a, b, ...no] = angulos(5, 2);
		expect(Math.max(a!, b!)).toBeLessThan(0);
		expect(Math.min(...no)).toBeGreaterThan(0);
		expect(no).toHaveLength(3);
	});

	test('gira siempre por el camino corto', () => {
		expect(caminoCorto(0, 90)).toBe(90);
		expect(caminoCorto(350, 10)).toBe(370);
		expect(caminoCorto(10, 350)).toBe(-10);
		// Después de muchas vueltas también.
		expect(caminoCorto(730, 0)).toBe(720);
		expect(dientes(36)).toBe(10);
		expect(dientes(0)).toBe(1);
	});

	test('las cifras de la taquilla van en su número de la esfera', () => {
		expect(DE_CIFRAS).toHaveLength(10);
		expect(DE_CIFRAS[5]).toBe(180);
		expect(polar(10, 0)).toEqual([0, -10]);
		expect(polar(10, 90)).toEqual([10, 0]);
	});

	test('al arrastrar el mando, encaja en la posición más cercana', () => {
		expect(anguloDe(0, -10)).toBeCloseTo(0);
		expect(anguloDe(10, 0)).toBeCloseTo(90);
		expect(anguloDe(-10, 0)).toBeCloseTo(-90);
		expect(masCercana(angulos(4), 30)).toBe(2);
		// Por debajo, cuenta el lado por el que se llega antes.
		expect(masCercana(angulos(4), 200)).toBe(0);
		expect(masCercana(DE_CIFRAS, -10)).toBe(0);
		expect(masCercana(DE_CIFRAS, -30)).toBe(9);
	});

	test('la aguja gira y la lámpara no: siempre brilla la cara que mira arriba a la izquierda', () => {
		const arriba = luzDeLaAguja(0);
		expect(arriba.izquierda).toBeGreaterThan(0);
		expect(arriba.derecha).toBeLessThan(0);
		const abajo = luzDeLaAguja(180);
		expect(abajo.izquierda).toBeLessThan(0);
		expect(abajo.derecha).toBeGreaterThan(0);
	});
});

test.describe('ordenar líneas', () => {
	const lineas = ['println!("}");', 'fn main() {', '}'].map(fichas);

	test('la sangría sale de las llaves abiertas, no de las que van entre comillas', () => {
		const programa = montar([], lineas, [1, 0, 2]);
		expect(programa.map((r) => [r.sangria, textoDe(r.fichas)])).toEqual([
			[0, 'fn main() {'],
			[1, 'println!("}");'],
			[0, '}']
		]);
	});

	test('las líneas fijas esperan en su sitio', () => {
		const fijas = [{ van_antes: 1, fichas: fichas('// nota') }];
		const nota = (puestas: number[]) =>
			montar(fijas, lineas, puestas).findIndex((r) => r.puesto === undefined);
		expect(nota([])).toBe(0);
		expect(nota([1])).toBe(1);
		expect(nota([1, 0, 2])).toBe(1);
	});

	test('también sangran los paréntesis abiertos y las llamadas que siguen debajo', () => {
		const programa = [
			'fn buscar(',
			'que: &str,',
			') -> Vec<String> {',
			'radio',
			'.lines()',
			'.map(|l| {',
			'limpiar(l)',
			'})',
			'.collect()',
			'}',
			'probar(&[1, 2], Caja { cifras: 0..3 });'
		].map(fichas);
		const orden = programa.map((_, i) => i);
		expect(montar([], programa, orden).map((r) => r.sangria)).toEqual([0, 1, 0, 1, 2, 2, 3, 2, 2, 0, 0]);
		// Con llaves de más no se sale por la izquierda.
		expect(montar([], programa, [9, 9, 0, 1]).map((r) => r.sangria)).toEqual([0, 0, 0, 1]);
	});

	test.describe('un programa largo', () => {
		const funcion = (nombre: string) => [`fn ${nombre}() {`, 'let a = [1,', '2];', '}'];
		const fijas = [
			...['use std::fs;', ...funcion('uno'), ...funcion('dos'), '#[derive(Debug)]', 'struct Tres {'].map(
				(linea) => ({ van_antes: 0, fichas: fichas(linea) })
			),
			{ van_antes: 2, fichas: fichas('}') },
			...[...funcion('cuatro'), ...funcion('cinco')].map((linea) => ({ van_antes: 2, fichas: fichas(linea) }))
		];

		test('se pliegan las funciones en las que no hay nada que colocar', () => {
			expect(plegables(fijas)).toEqual({ delante: 9, detras: 8 });
			// Si son pocas líneas, no merece la pena.
			expect(plegables(fijas.slice(5))).toEqual({ delante: 0, detras: 8 });
			expect(plegables([])).toEqual({ delante: 0, detras: 0 });
			// Todo delante y nada que colocar en medio: una sola función a medias no se pliega.
			expect(plegables([{ van_antes: 0, fichas: fichas('fn main() {') }])).toEqual({ delante: 0, detras: 0 });
		});

		test('se dice dónde cae la siguiente, hasta que no quedan huecos', () => {
			expect(siguiente(fijas, 0)).toBe(11);
			expect(siguiente(fijas, 1)).toBe(12);
			expect(siguiente(fijas, 2)).toBeUndefined();
			expect(siguiente([], 0)).toBeUndefined();
			const puestas = ['a: u32,', 'b: u32,'].map(fichas);
			expect(montar(fijas, puestas, [0])[11]?.cual).toBe(0);
			expect(montar(fijas, puestas, [0, 1])[12]?.cual).toBe(1);
		});
	});

	test('mover una línea no pierde ninguna', () => {
		expect(mover([4, 5, 6], 0, 2)).toEqual([5, 6, 4]);
		expect(mover([4, 5, 6], 2, 0)).toEqual([6, 4, 5]);
		expect(mover([4, 5, 6], 9, 0)).toEqual([4, 5, 6]);
	});

	test('las cintas de los pases llegan a su último uso, y cambian al mover una línea', () => {
		const programa = [
			'fn main() {',
			'let mut plano = String::from("sótano");',
			'let vistazo = &plano;',
			'println!("Miro: {vistazo}");',
			'let lapiz = &mut plano;',
			'lapiz.push_str("!");',
			'println!("{plano}");',
			'}'
		].map(fichas);
		const de = (orden: number[]) => pasesDe(montar([], programa, orden)).map(enPalabras);
		expect(de([0, 1, 2, 3, 4, 5, 6, 7])).toEqual([
			'`vistazo`, pase de visita para `plano`: líneas 3 a 4',
			'`lapiz`, pase de obra para `plano`: líneas 5 a 6'
		]);
		// R06.4: la misma línea, más abajo. No se dice que chocan: solo hasta dónde llega cada uno.
		expect(de([0, 1, 2, 4, 5, 3, 6, 7])).toEqual([
			'`vistazo`, pase de visita para `plano`: líneas 3 a 6',
			'`lapiz`, pase de obra para `plano`: líneas 4 a 5'
		]);
		expect(de([0, 1, 2])).toEqual(['`vistazo`, pase de visita para `plano`: línea 3']);
		expect(de([0, 1, 6, 7])).toEqual([]);
	});

	test('un pase no pasa de su bloque ni se confunde con otra variable del mismo nombre', () => {
		const programa = ['{', 'let v = &a;', '}', 'let v = &b;', 'let v = 3;', 'println!("{v}");'].map(fichas);
		expect(pasesDe(montar([], programa, [0, 1, 2, 3, 4, 5]))).toMatchObject([
			{ de: 'a', desde: 2, hasta: 2 },
			{ de: 'b', desde: 4, hasta: 4 }
		]);
	});
});

test('los huecos van delante de su ficha, también al final', () => {
	const codigo = fichas('let x;');
	const huecos = [0, codigo.length].map((antes_de) => ({ antes_de, ancho: 4 }));
	expect(conHuecos(codigo, huecos)).toBe('@@h0@@let x;@@h1@@');
	expect(enOrden(huecos, { h1: 'dos' })).toEqual(['', 'dos']);
});

test('ya corregido, en cada hueco va lo que se probó', () => {
	expect(loProbado({ tipo: 'Huecos', valores: ['mut', '3'] })).toEqual({ h0: 'mut', h1: '3' });
	expect(loProbado({ tipo: 'Zonas', valores: ['let y'] })).toEqual({ h0: 'let y' });
	expect(loProbado({ tipo: 'Brazos', patrones: ['_'] })).toEqual({ h0: '_' });
	// Lo que no se contesta en el código, y «No lo sé todavía», no cambian lo que hay puesto.
	expect(loProbado({ tipo: 'Opcion', indice: 1 })).toBeUndefined();
	expect(loProbado(null)).toBeUndefined();
});

test('una línea mide lo que ocupan sus huecos, y no sus marcas', () => {
	expect(comoSeVe('fn abre<@@h0@@>(@@h1@@) {', { h0: 12, h1: 2 })).toBe('fn abre<____________>(____) {');
	expect(comoSeVe('a\n@@h0:let x@@;', {})).toBe('a\nlet x;');
});

test('las zonas que se cambian traen ya lo que hay escrito', () => {
	const codigo = fichas('fn main() {\n    let x;\n}');
	const desde = codigo.findIndex((f) => f.texto === 'let');
	const zonas = [{ desde, hasta: desde + 3, texto: 'let x' }];
	expect(conZonas(codigo, zonas, true)).toBe('fn main() {\n    @@h0@@;\n}');
	// Con el reto resuelto solo se marca por dónde iba.
	expect(conZonas(codigo, zonas, false)).toBe('fn main() {\n    @@h0:let x@@;\n}');
	expect(lineaDeFicha(codigo, desde)).toBe(2);
	expect(lineaDeFicha(codigo, 0)).toBe(1);
	const cuerpo = { tipo: 'Arreglar', zonas, arreglos: [], errores: [] } as unknown as VistaCuerpo;
	expect(alEmpezar(cuerpo)).toEqual({ h0: 'let x' });
	expect(alEmpezar({ tipo: 'Hueco' } as VistaCuerpo)).toEqual({});
});

test('de un cambio se cuenta lo que hace el programa con él, y no lo que hacía antes', () => {
	const compila = (salida: string): Dictamen => ({ tipo: 'Compila', salida });
	const noCompila: Dictamen = { tipo: 'NoCompila', errores: [] };
	const explicacion = (e: object) => ({ veredicto: 'Alarma', partes: [], conjunto: null, ...e }) as unknown as Explicacion;
	const arreglar = { tipo: 'Arreglar' } as VistaCuerpo;

	// Al elegir, el dictamen llega con la propuesta; al escribir, con el conjunto.
	const elegida = explicacion({ dictamen: noCompila, partes: [{ dictamen: compila('elegida') }] });
	expect(loQuePasa(arreglar, elegida)).toEqual(compila('elegida'));
	const escrita = explicacion({ dictamen: noCompila, partes: [{}], conjunto: { dictamen: compila('escrita') } });
	expect(loQuePasa(arreglar, escrita)).toEqual(compila('escrita'));

	// De un cambio que nadie había previsto no se sabe nada: se recuerda el error, y no la salida de antes.
	const desconocida = { veredicto: 'Desconocida', partes: [{}], conjunto: { dictamen: null } };
	expect(conElCambio(explicacion({ ...desconocida, dictamen: noCompila }))).toBeNull();
	expect(loQuePasa(arreglar, explicacion({ ...desconocida, dictamen: noCompila }))).toEqual(noCompila);
	expect(loQuePasa(arreglar, explicacion({ ...desconocida, dictamen: compila('de antes') }))).toBeNull();

	const completar = { tipo: 'CompletarMatch' } as VistaCuerpo;
	expect(loQuePasa(completar, explicacion({ dictamen: compila('la buena') }))).toBeNull();
	expect(loQuePasa(arreglar, explicacion({ ...elegida, veredicto: 'Abierta' }))).toBeNull();
});

test.describe('por qué no eran las demás opciones', () => {
	type Dicho = Record<string, { estado: string; comentario: string | null }>;
	const reto = (cuerpo: object) => ({ id: 'R1', cuerpo, fichas: [], archivos: [] }) as unknown as VistaReto;
	/** Un motor que ofrece `cuerpo` y de cada opción dice lo suyo. En «¿Compila?», delante va el lado. */
	const motor = (cuerpo: object, dice: Dicho): Parameters<typeof otrasOpciones>[0] => ({
		pregunta: () => reto(cuerpo),
		corregir_pregunta: (_id, _semilla, r) => {
			const { opciones, salidas, motivos } = cuerpo as Record<string, string[]>;
			if (r.tipo === 'Opcion') return { partes: [dice[opciones![r.indice]!]] } as never;
			if (r.tipo === 'Opciones') return { partes: r.indices.map((i) => dice[opciones![i]!]) } as never;
			const cual = r.tipo === 'Compila' ? salidas![r.salida] : r.tipo === 'NoCompila' && motivos![r.motivo];
			return { partes: [{ estado: 'Bien', comentario: 'el lado' }, dice[String(cual)]] } as never;
		}
	});
	const mal = (comentario: string | null) => ({ estado: 'Mal', comentario });
	const bien = { estado: 'Bien', comentario: 'Es la buena.' };

	test('ni la elegida ni la buena, aunque el motor las dé en otro orden', () => {
		const dice = { a: bien, b: mal('Por b.'), c: mal('Por c.'), d: mal(null) };
		const visto = reto({ tipo: 'OpcionMultiple', opciones: ['c', 'a', 'b', 'd'] });
		const suyo = motor({ tipo: 'OpcionMultiple', opciones: ['a', 'b', 'c', 'd'] }, dice);
		const textos = (respuesta: Parameters<typeof otrasOpciones>[2]) =>
			otrasOpciones(suyo, visto, respuesta).map((o) => ['texto' in o.opcion && o.opcion.texto, o.porque]);
		expect(textos({ tipo: 'Opcion', indice: 0 })).toEqual([['b', 'Por b.']]);
		expect(textos({ tipo: 'Opcion', indice: 1 })).toHaveLength(2);
		// «No lo sé todavía»: ninguna es la elegida.
		expect(textos(null)).toHaveLength(2);
	});

	test('con varias que marcar, cada una se explica sola', () => {
		const cuerpo = { tipo: 'OpcionMultiple', varias: true, opciones: ['a', 'b', 'c'] };
		const suyo = motor(cuerpo, { a: bien, b: mal('Por b.'), c: mal('Por c.') });
		const otras = otrasOpciones(suyo, reto(cuerpo), { tipo: 'Opciones', indices: [0, 1] });
		expect(otras).toEqual([{ opcion: { texto: 'c' }, porque: 'Por c.' }]);
	});

	test('en «¿Compila?», también las del otro lado', () => {
		const cuerpo = { tipo: 'Compila', pide_linea: true, salidas: ['1'], motivos: ['x', 'y'] };
		const suyo = motor(cuerpo, { '1': mal('No llega a imprimir.'), x: bien, y: mal('Por y.') });
		const respuesta = { tipo: 'NoCompila', motivo: 1, linea: 2 } as const;
		expect(otrasOpciones(suyo, reto(cuerpo), respuesta)).toEqual([
			{ opcion: { salida: '1' }, porque: 'No llega a imprimir.' }
		]);
	});

	test('si no se elegía entre varias, no hay nada que contar', () => {
		const cuerpo = { tipo: 'PredecirSalida', modo: 'Escribir', salidas: [] };
		expect(otrasOpciones(motor(cuerpo, {}), reto(cuerpo), null)).toEqual([]);
	});
});

test('cada arreglo se dice con su línea, y lo que se quita, con «nada»', () => {
	const codigo = fichas('let x;\nlet y;');
	const zonas = [0, codigo.length - 1].map((desde) => ({ desde }));
	const cuerpo = { tipo: 'Arreglar', zonas, arreglos: [['let mut', ' ']] };
	expect(arreglosEnPalabras(cuerpo as never, codigo)[0]).toBe('Línea 1: `let mut`\nLínea 2: nada');
	expect(arreglosEnPalabras({ ...cuerpo, arreglos: [['let mut']] } as never, codigo)).toEqual(['`let mut`']);
});

test.describe('las marcas de los textos', () => {
	test('dentro del código no hay marcas: un asterisco es de Rust', () => {
		expect(enLinea('usa `*p * 2` y **ya**')).toEqual([
			{ tipo: 'texto', texto: 'usa ' },
			{ tipo: 'codigo', texto: '*p * 2' },
			{ tipo: 'texto', texto: ' y ' },
			{ tipo: 'fuerte', dentro: [{ tipo: 'texto', texto: 'ya' }] }
		]);
	});

	test('los términos del glosario, con su forma en la frase', () => {
		expect(enLinea('[[mover|se movió]]')).toEqual([
			{ tipo: 'termino', id: 'mover', dentro: [{ tipo: 'texto', texto: 'se movió' }] }
		]);
		expect(enLinea('[[pase-de-obra]]')).toMatchObject([
			{ id: 'pase-de-obra', dentro: [{ texto: 'pase de obra' }] }
		]);
		// Un corchete de Rust no cierra el término.
		expect(enLinea('Con [[cfg-test|`#[cfg(test)]` y ya]].')).toEqual([
			{ tipo: 'texto', texto: 'Con ' },
			{ tipo: 'termino', id: 'cfg-test', dentro: [{ tipo: 'codigo', texto: '#[cfg(test)]' }, { tipo: 'texto', texto: ' y ya' }] },
			{ tipo: 'texto', texto: '.' }
		]);
	});

	test('lo que se queda abierto se ve tal cual', () => {
		expect(enLinea('2 * 3 y **nada')).toEqual([{ tipo: 'texto', texto: '2 * 3 y **nada' }]);
	});

	test('párrafos, listas y código en bloque', () => {
		const texto = 'Primero:\n1. uno\n   sigue\n2. dos\n\n```rust\nlet a = 1;\n```\n\nFin.';
		expect(bloques(texto)).toEqual([
			{ tipo: 'parrafo', dentro: [{ tipo: 'texto', texto: 'Primero:' }] },
			{
				tipo: 'lista',
				ordenada: true,
				elementos: [[{ tipo: 'texto', texto: 'uno sigue' }], [{ tipo: 'texto', texto: 'dos' }]]
			},
			{ tipo: 'codigo', codigo: 'let a = 1;' },
			{ tipo: 'parrafo', dentro: [{ tipo: 'texto', texto: 'Fin.' }] }
		]);
	});
});

test.describe('las escenas', () => {
	const dice = (texto: string, si?: string) => ({ tipo: 'Dialogo', quien: 'jefe', texto, si });
	const escena = {
		id: 'prueba',
		titulo: 'Prueba',
		bloques: [
			{ tipo: 'Acotacion', texto: 'Llueve.' },
			{ tipo: 'Detalle', id: 'reloj', texto: 'Un reloj parado.' },
			{
				tipo: 'Eleccion',
				respuestas: [
					{ tono: 'amable', texto: 'Hola.' },
					{ tono: 'seco', texto: 'Ya.' }
				]
			},
			dice('Qué educación.', 'amable'),
			dice('Menudo humor.', 'seco'),
			dice('Vamos.')
		]
	} as unknown as Escena;
	const frases = (tono?: string) =>
		pasosDe(escena, tono as Parameters<typeof pasosDe>[1]).map(({ bloque }) =>
			'texto' in bloque ? bloque.texto : '¿?'
		);

	test('cada tono tiene su respuesta, y el total de pasos no cambia', () => {
		expect(frases('seco')).toEqual(['Llueve.', '¿?', 'Menudo humor.', 'Vamos.']);
		expect(frases('amable')).toEqual(['Llueve.', '¿?', 'Qué educación.', 'Vamos.']);
		expect(frases()).toHaveLength(4);
	});

	test('un detalle acompaña al paso de antes: no gasta uno', () => {
		expect(pasosDe(escena, undefined)[0]?.detalle).toMatchObject({ id: 'reloj' });
	});
});

test.describe('las rutas', () => {
	const caja = (id: string, acceso: VistaCaja['acceso'], parada = 0) =>
		({
			id: `00-estacion-del-norte/${id}`,
			parada,
			acceso,
			nombre: id,
			clase: 'Hucha',
			contador: { cual: 2, de: 4 }
		}) as unknown as VistaCaja;
	const vista = (...cajas: VistaCaja[]) =>
		({ cajas, paradas: [{ parada: 0, nombre: 'Estación del Norte' }] }) as unknown as VistaPartida;

	test('la dirección de una caja no repite su distrito', () => {
		const cantina = caja('cantina', 'Disponible');
		expect(rutaDeRueda(cantina, 3)).toBe('/distrito/0/caja/cantina/rueda/3');
		expect(rutaDelResumen(cantina)).toBe('/distrito/0/caja/cantina/resumen');
		expect(cajaDeLaRuta(vista(cantina), 0, 'cantina')).toBe(cantina);
		expect(cajaDeLaRuta(vista(cantina), 5, 'cantina')).toBeUndefined();
	});

	test('se sigue por lo que está a medias; una parada nueva empieza por su ficha', () => {
		const [taquilla, cantina, bloqueada] = [
			caja('taquilla', 'Abierta'),
			caja('cantina', 'Disponible'),
			caja('revisor', 'Bloqueada')
		];
		expect(dondeSeguir(vista(taquilla, cantina, bloqueada))?.ruta).toBe(rutaDeRueda(cantina));
		expect(dondeSeguir(vista(cantina, bloqueada))?.ruta).toBe('/distrito/0');
		const aMedias = caja('revisor', 'AMedias');
		expect(dondeSeguir(vista(cantina, aMedias))?.ruta).toBe(rutaDeRueda(aMedias));
		expect(dondeSeguir(vista(taquilla))?.ruta).toBe('/plano');
		// La blindada es opcional: va detrás de las demás, aunque esté antes en la lista.
		const blindada = { ...caja('camara', 'Disponible'), clase: 'CajaBlindada' } as VistaCaja;
		expect(dondeSeguir(vista(taquilla, blindada, cantina))?.ruta).toBe(rutaDeRueda(cantina));
		expect(dondeSeguir(vista(taquilla, blindada))?.ruta).toBe(rutaDeRueda(blindada));
	});
});

test.describe('lo que se cuenta al probar', () => {
	const vista = (rueda: number | null, bolsa = 0, dificultad = 'oficial') =>
		({
			ajustes: { dificultad },
			en_juego: { cerradura: { tipo: 'Ruedas', bolsa, rueda } }
		}) as unknown as VistaPartida;
	const cuenta = (
		veredicto: Veredicto,
		eventos: unknown[] = [],
		cambios: Partial<LoQueHaPasado> & { porque?: { bien: boolean; razon_buena: string } } = {}
	) => {
		const { porque, ...resto } = cambios;
		return relato({
			explicacion: { veredicto, porque } as unknown as LoQueHaPasado['explicacion'],
			respuesta: null,
			eventos: eventos as Evento[],
			antes: vista(1),
			despues: vista(2),
			quienVende: 'El Tuerto',
			...resto
		});
	};

	test('acertar: el botín y, si se pagó una pista, lo que costó', () => {
		const eventos = [{ tipo: 'BotinALaBolsa', monedas: 10 }];
		expect(cuenta('Abierta', eventos, { valia: 15 })).toMatchObject({
			titulo: 'La rueda encaja',
			tono: 'bien',
			frases: ['+10 monedas a la bolsa.', 'El Tuerto se quedó 5 de las 15.']
		});
	});

	test('acertar sin saber por qué da la mitad y dice la razón', () => {
		const { titulo, frases } = cuenta('Abierta', [{ tipo: 'BotinALaBolsa', monedas: 5 }], {
			porque: { bien: false, razon_buena: 'es un comentario' },
			valia: 10
		});
		expect(titulo).toBe('La rueda encaja con dudas');
		expect(frases).toEqual(['La razón era otra: es un comentario.', '+5 monedas a la bolsa (la mitad).']);
	});

	test('fallar dice qué alarma va y cuándo vuelve la rueda', () => {
		const eventos = [
			{ tipo: 'PilotoEncendido', pilotos: 1 },
			{ tipo: 'RuedaEnEspera', vuelve_tras: 3 }
		];
		const { titulo, tono, frases, vuelve } = cuenta('Alarma', eventos);
		expect([titulo, tono]).toEqual(['Esta vez no', 'mal']);
		expect(frases).toEqual(['Ha saltado la alarma.', 'Alarmas: 1 de 3.']);
		expect(vuelve).toBe('Esta rueda volverá después de la rueda 3, con otro código.');
	});

	test('la alarma general dice cuánto queda en la bolsa y que no baja más', () => {
		const eventos = [{ tipo: 'AlarmaGeneral', bolsa_perdida: 20 }];
		const cambios = { antes: vista(1, 40), despues: vista(1, 20) };
		expect(cuenta('Alarma', eventos, cambios)).toMatchObject({
			frases: [
				'Alarma general.',
				'La bolsa se queda en 20 monedas (tenía 40). No volverá a bajar en esta caja.'
			],
			// No quedaba otra rueda.
			vuelve: 'Esta rueda vuelve ahora, con otro código.'
		});
		const aprendiz = { antes: vista(1, 40), despues: vista(1, 40, 'aprendiz') };
		expect(cuenta('Alarma', eventos, aprendiz).frases).toContain(
			'En Aprendiz no cuesta nada: es solo un aviso.'
		);
	});

	test('casi: si el motivo es el bueno, lo que falla es la línea', () => {
		const respuesta = { tipo: 'NoCompila', motivo: 0, linea: 3 } as unknown as Respuesta;
		const partes = (...bien: boolean[]) =>
			({ veredicto: 'Casi', partes: bien.map((b) => ({ estado: b ? 'Bien' : 'Mal' })) }) as unknown as Explicacion;
		const dice = (...bien: boolean[]) =>
			cuenta('Casi', [], { respuesta, explicacion: partes(...bien) }).frases[0];
		expect(dice(true, false)).toBe('Has visto que no compila, pero el motivo es otro.');
		expect(dice(true, false, true)).toBe('Has visto que no compila, pero el motivo es otro.');
		expect(dice(true, true, false)).toBe('Has visto que no compila y por qué, pero la línea es otra.');
	});

	test('«No lo sé todavía» y una respuesta sin prever no riñen', () => {
		expect(cuenta('NoLoSe').tono).toBe('neutro');
		expect(cuenta('Desconocida').frases).toContain('Esto no cuenta como un fallo.');
	});
});

test('al Playground se lleva el programa con sus huecos o su arreglo puestos, y nunca un trozo', () => {
	const fichas = (...trozos: string[]) => trozos.map((texto) => ({ texto }));
	const reto = (cuerpo: object, ...trozos: string[]) =>
		({ cuerpo, fichas: fichas(...trozos), archivos: [] }) as unknown as VistaReto;
	const principio = 'fn main() { let ';

	const hueco = reto({ tipo: 'Hueco', huecos: [{ antes_de: 1 }] }, principio, 'x = 1; }');
	expect(programaDe(hueco, null, { tipo: 'Huecos', valores: ['mut '] })).toBe('fn main() { let mut x = 1; }');

	const zonas = [{ desde: 1, hasta: 2, texto: 'x' }];
	const arreglar = reto({ tipo: 'Arreglar', zonas, arreglos: [['y'], ['mut x']] }, principio, 'x', ' = 1; }');
	expect(programaDe(arreglar, null, { tipo: 'Opcion', indice: 1 })).toBe('fn main() { let mut x = 1; }');
	expect(programaDe(arreglar, null, { tipo: 'Zonas', valores: ['$&'] })).toBe('fn main() { let $& = 1; }');

	const escribir = reto({ tipo: 'Escribir' });
	expect(programaDe(escribir, { tipo: 'Programa', texto: 'fn main() {}' }, undefined)).toBe('fn main() {}');
	expect(programaDe(reto({ tipo: 'OpcionMultiple' }, 'let x = 1;'), null, undefined)).toBeUndefined();

	// Allí solo cabe un archivo, y con otros *crates*: lo que aquí no compila allí podría compilar.
	const con = (ruta: string) => ({
		...reto({ tipo: 'Compila' }, 'fn main() {}'),
		archivos: [{ ruta, codigo: '' }] as VistaReto['archivos']
	});
	expect(programaDe(con('src/tienda.rs'), null, undefined)).toBeUndefined();
	expect(programaDe(con('Cargo.toml'), null, undefined)).toBeUndefined();
});

test('los errores del mismo artículo van en una sola ficha, por orden de llegada', () => {
	const e = (codigo: string, linea: number) => ({ codigo, linea });
	const grupos = porArticulo([e('E0594', 20), e('E0382', 41), e('E0594', 22), e('E0382', 42)]);
	expect(grupos.map((g) => g.map((x) => x.linea))).toEqual([
		[20, 22],
		[41, 42]
	]);
	expect(grupos.map(dondeSale)).toEqual([
		'Son 2 errores, en las líneas 20 y 22.',
		'Son 2 errores, en las líneas 41 y 42.'
	]);
	expect(dondeSale([e('E0609', 9), e('E0609', 9)])).toBe('Son 2 errores, en la línea 9.');
	expect(dondeSale([e('E0382', 4)])).toBeUndefined();
	expect(porArticulo([])).toEqual([]);
});

test('los archivos que acompañan al código se pliegan solo si son varios y largos', () => {
	const de = (ruta: string, lineas: number) => ({ ruta, codigo: 'let a = 1;\n'.repeat(lineas) });
	expect(vanPlegados([])).toBe(false);
	// Uno solo se ve entero, aunque sea largo.
	expect(vanPlegados([de('src/pista.rs', 23)])).toBe(false);
	expect(vanPlegados([de('src/farolas.rs', 3), de('src/vados.rs', 5)])).toBe(false);
	expect(vanPlegados([de('src/pista.rs', 23), de('src/entrada.rs', 52)])).toBe(true);
	// Lo que lee el programa es un texto: ni se pliega ni cuenta.
	expect(vanPlegados([de('src/main.rs', 23), de('radio.txt', 40)])).toBe(false);
	expect(esTexto({ ruta: 'radio.txt' })).toBe(true);
	expect(esTexto({ ruta: 'Cargo.toml' })).toBe(false);
	expect(lineasDe('una\ndos\n')).toBe(2);
});
