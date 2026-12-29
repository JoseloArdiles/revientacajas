// Los retos y las láminas que se prueban con `cargo test` (La Maqueta).
import { expect, test } from '@playwright/test';
import { compararEnsayo, trozosDeEnsayo } from '../../src/lib/cerradura/ensayo.ts';
import { renglonesDeEnsayo } from '../../src/lib/visual/piel/herrumbre/ensayo.ts';

/** Lo subrayado, entre corchetes. */
const marcado = (renglones: string[]) =>
	renglonesDeEnsayo(renglones).map((trozos) =>
		trozos.map(({ texto, distinto }) => (distinto ? `[${texto}]` : texto)).join('')
	);

test('entre left y right se subraya lo distinto, y un número entero', () => {
	expect(marcado(['left: "a las 02:15"', 'right: "a las 02:51"'])).toEqual([
		' left: "a las 02:[15]"',
		'right: "a las 02:[51]"'
	]);
	expect(marcado(['left: 0', 'right: 10'])).toEqual([' left: [0]', 'right: [10]']);
	expect(marcado(['assertion failed: vacia(&caja)'])).toEqual(['assertion failed: vacia(&caja)']);
});

test('de un pánico se subraya el trozo que se esperaba, también si el mensaje va en dos renglones', () => {
	expect(marcado(['panic message: "entre cero ladrones"', 'expected substring: "cero ladrones"'])).toEqual([
		'panic message: "entre [cero ladrones]"',
		'expected substring: "[cero ladrones]"'
	]);
	expect(marcado(['panic message: "entre cero', 'ladrones"', 'expected substring: "cero ladrones"'])).toEqual([
		'panic message: "entre [cero]',
		'[ladrones]"',
		'expected substring: "[cero ladrones]"'
	]);
	// Si no está en el mensaje, no hay qué subrayar en él.
	expect(marcado(['panic message: "cero ladrones"', 'expected substring: "cero ladrón"'])).toEqual([
		'panic message: "cero ladrones"',
		'expected substring: "[cero ladrón]"'
	]);
});

test('en la lista, solo cambia de color cómo acaba cada prueba', () => {
	const lista = 'test tests::ok ... ok\ntest tests::sin_red - should panic ... FAILED\n';
	expect(trozosDeEnsayo(lista).map((t) => t.texto).join('')).toBe(lista);
	expect(trozosDeEnsayo(lista).flatMap((t) => t.como ?? [])).toEqual(['ok', 'FAILED']);
});

test('al comparar línea a línea, cómo acaba cada prueba tiene su color, esté igual o no', () => {
	const linea = (...partes: [string, boolean][]) =>
		compararEnsayo(partes.map(([texto, distinto]) => ({ texto, distinto }))).map((t) => [t.texto, t.distinto, t.como]);
	expect(linea(['test tests::abre ... ok', false])).toEqual([
		['test tests::abre ... ', false, undefined],
		['ok', false, 'ok']
	]);
	expect(linea(['test tests::abre ... ', false], ['FAILED', true])).toEqual([
		['test tests::abre ... ', false, undefined],
		['FAILED', true, 'FAILED']
	]);
	// Lo distinto puede empezar antes, o en mitad de la palabra.
	expect(linea(['test tests::', false], ['cierra ... o', true], ['k', false])).toEqual([
		['test tests::', false, undefined],
		['cierra ... ', true, undefined],
		['o', true, 'ok'],
		['k', false, 'ok']
	]);
	expect(linea(['test result: ', false], ['ok', true])).toEqual([
		['test result: ', false, undefined],
		['ok', true, undefined]
	]);
});
