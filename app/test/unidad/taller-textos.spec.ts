// Lo que dice el taller al acabar: una frase para cada final, y los errores de rustc en la forma que entienden el
// editor y la ficha del Escribano.
import { expect, test } from '@playwright/test';
import type { Diagnostico, InformeEjecucion, InformeReto, PruebaHecha } from '../../src/lib/taller.ts';
import { comoError, errores, notas, paraElEditor } from '../../src/lib/taller/diagnosticos.ts';
import {
	comoAcabo,
	enOrden,
	nombreDeRust,
	resumenDeEjecutar,
	resumenDelReto,
	resumenDePruebas,
	salidasDe,
	versionDeRust
} from '../../src/lib/taller/textos.ts';

const diagnostico = (cambios: Partial<Diagnostico> = {}): Diagnostico =>
	({
		nivel: 'error',
		codigo: 'E0308',
		mensaje: 'mismatched types',
		texto: 'error[E0308]: mismatched types',
		partes: [],
		archivo: 'src/main.rs',
		linea: 2,
		linea_final: 2,
		columna: 9,
		columna_final: 14,
		...cambios
	}) as Diagnostico;

const ejecutado = (cambios: Partial<InformeEjecucion> = {}): InformeEjecucion =>
	({
		parado: false,
		error: null,
		rechazo: null,
		compila: true,
		diagnosticos: [],
		ejecucion: { fin: { tipo: 'termina' } },
		...cambios
	}) as unknown as InformeEjecucion;

const prueba = (nombre: string, tipo = 'Pasa') => ({ nombre, resultado: { tipo } });

const reto = (cambios: object = {}): InformeReto =>
	({ ...ejecutado(), superado: false, pruebas: [], propias: [], chapuzas: [], ...cambios }) as unknown as InformeReto;

test('la versión de Rust, corta', () => {
	const rustc = { version: 'rustc 1.100.0 (4b1a6d5e2 2026-11-05)' } as Parameters<typeof nombreDeRust>[0];
	expect(nombreDeRust(rustc)).toBe('rustc 1.100.0');
	expect(versionDeRust(rustc)).toBe('1.100');
});

test('cada forma de acabar un programa tiene su frase', () => {
	expect(comoAcabo({ tipo: 'termina' })).toBe('El programa ha terminado sin errores.');
	expect(comoAcabo({ tipo: 'panico', linea: 3, mensaje: 'división por cero' })).toBe(
		'Pánico en la línea 3: división por cero'
	);
	expect(comoAcabo({ tipo: 'panico', linea: null, mensaje: 'vacío' })).toBe('Pánico: vacío');
	expect(comoAcabo({ tipo: 'codigo', codigo: 2 })).toContain('código de salida 2');
	expect(comoAcabo({ tipo: 'sin_tiempo' })).toContain('`break`');
});

test('al ejecutar: lo que ha impedido llegar al final, antes que nada', () => {
	expect(resumenDeEjecutar(ejecutado(), 'La etapa')).toBe('La etapa terminó sin errores.');
	expect(resumenDeEjecutar(ejecutado({ parado: true }), 'La etapa')).toBe('Parado.');
	const mal = ejecutado({ compila: false, diagnosticos: [diagnostico(), diagnostico({ linea: 5 })] });
	expect(resumenDeEjecutar(mal, 'Tu programa')).toBe('Tu programa no compila: 2 errores.');
});

test('las pruebas, contadas en singular y en plural', () => {
	const contar = (...tipos: string[]) =>
		resumenDePruebas(ejecutado(), tipos.map((t) => prueba('x', t)) as never, 'La etapa');
	expect(contar()).toContain('No hay ninguna prueba');
	expect(contar('Pasa')).toBe('La prueba pasa.');
	expect(contar('Pasa', 'Pasa', 'Pasa')).toBe('Las 3 pruebas pasan.');
	expect(contar('Pasa', 'Falla', 'Falla', 'Pasa')).toBe('2 de 4 pruebas pasan.');
});

test('un reto dice cuál es la primera que falla, y conforme si no falla ninguna', () => {
	expect(resumenDelReto(reto({ superado: true }))).toBe('Conforme. Doy fe.');
	const pruebas = [prueba('Con 900'), prueba('Con 0', 'Falla'), prueba('Con 1', 'Falla')];
	expect(resumenDelReto(reto({ pruebas }))).toBe('1 de 3 pruebas pasan. Falla «Con 0».');
	// El gran golpe no tiene pruebas: tiene un atraco.
	const alarma = { turno: 13, entrada: '482 4482', tuya: '##~', del_jefe: 'ERROR sobran cifras' };
	const atraco = { respuestas: [], alarma, fin: { tipo: 'termina' as const }, errores: '' };
	expect(resumenDelReto(reto({ atraco }))).toBe('Salta la alarma en el intento 13.');
});

test('si se cuela alguna chapuza, el resumen lo dice', () => {
	const chapuza = (nombre: string, descubierta: boolean) => ({ nombre, descubierta, por: null });
	const bien = { propias: [{ prueba: { nombre: 'a' }, resultado: { tipo: 'Pasa' } }] };
	const tres = (a: boolean, b: boolean) =>
		reto({ ...bien, chapuzas: [chapuza('una', a), chapuza('dos', b), chapuza('tres', true)] });
	expect(resumenDelReto(tres(true, true))).toBe('La prueba pasa.');
	expect(resumenDelReto(tres(false, true))).toBe('La prueba pasa, pero se cuela 1 de las 3 chapuzas.');
	expect(resumenDelReto(tres(false, false))).toBe('La prueba pasa, pero se cuelan 2 de las 3 chapuzas.');
});

test('las que fallan van primero, y las que fallan por lo mismo, seguidas', () => {
	const hecha = (nombre: string, tipo: string, explicacion: string, resto: object = {}) =>
		({ nombre, explicacion, distinto: null, ...resto, resultado: { tipo } }) as unknown as PruebaHecha;
	const salida = (nombre: string, obtenido: string) =>
		({
			nombre,
			explicacion: 'No escribe lo que tenía que escribir.',
			distinto: 'Salida',
			resultado: { tipo: 'Falla', obtenido, esperado: 'hola' }
		}) as PruebaHecha;
	const orden = enOrden([
		hecha('a', 'Panico', 'todavía hay un `todo!()`'),
		hecha('b', 'Pasa', ''),
		salida('c', ''),
		hecha('d', 'Falla', 'da 3'),
		salida('e', 'adiós'),
		hecha('f', 'Panico', 'todavía hay un `todo!()`'),
		salida('g', ''),
		hecha('h', 'Falla', 'da 3')
	]);
	expect(orden.map(({ prueba, repetida }) => prueba.nombre + (repetida ? ' (por lo mismo)' : ''))).toEqual([
		'a',
		'f (por lo mismo)',
		'c',
		'g (por lo mismo)',
		'd',
		'e',
		'h',
		'b'
	]);
});

test('el «aborting due to…» del final solo cuenta si no hay otro error', () => {
	const cierre = diagnostico({ codigo: null, linea: null, columna: null, mensaje: 'aborting' });
	const aviso = diagnostico({ nivel: 'warning', codigo: null });
	expect(errores([diagnostico(), aviso, cierre])).toHaveLength(1);
	expect(errores([cierre])).toEqual([cierre]);
	expect(notas([diagnostico(), aviso, cierre])).toEqual([aviso]);
});

test('para el editor, solo lo de su archivo y lo que tiene sitio', () => {
	const de = [
		diagnostico(),
		diagnostico({ archivo: 'src/otro.rs' }),
		diagnostico({ linea: null, columna: null }),
		diagnostico({ archivo: null, columna_final: null })
	];
	const [primero, segundo, ...resto] = paraElEditor(de, 'src/main.rs');
	expect(resto).toEqual([]);
	expect(primero).toMatchObject({ level: 'error', code: { code: 'E0308' } });
	expect(primero!.spans[0]).toMatchObject({ line_start: 2, column_start: 9, column_end: 14 });
	// Sin final, un carácter: algo hay que subrayar.
	expect(segundo!.spans[0]).toMatchObject({ column_start: 9, column_end: 10 });
	expect(comoError(diagnostico({ codigo: null, linea: null }))).toMatchObject({ codigo: '', linea: 1 });
});

test('de un programa que falla se ve lo que ha escrito, y de una función basta la explicación', () => {
	const prueba = (distinto: PruebaHecha['distinto'], bien = false): PruebaHecha => ({
		nombre: 'Una palabra en la radio',
		visible: true,
		resultado: bien ? { tipo: 'Pasa', ms: 1 } : { tipo: 'Falla', obtenido: '', esperado: 'Torre: falsa alarma\n' },
		explicacion: 'Tu programa no escribe lo que se esperaba.',
		distinto
	});
	expect(salidasDe(prueba('Salida'))).toEqual([
		{ titulo: 'Ha escrito:', texto: '' },
		{ titulo: 'Tenía que escribir:', texto: 'Torre: falsa alarma\n' }
	]);
	expect(salidasDe(prueba('Errores'))).toEqual([{ titulo: 'Por la salida de error ha escrito:', texto: '' }]);
	for (const sin of [prueba('Codigo'), prueba(null), prueba('Salida', true)]) expect(salidasDe(sin)).toEqual([]);
});
