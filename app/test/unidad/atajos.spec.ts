// El registro de atajos (plan 4.2.6 y 3.12.9): qué tecla es cada uno, cuáles no se pueden poner y cómo se lee lo guardado.
import { expect, test } from '@playwright/test';
import {
	ATAJOS,
	conTecla,
	DE_SERIE,
	esSuelta,
	estaReservada,
	leerTeclas,
	partesDe,
	quienUsa,
	teclaEn,
	teclaPulsada,
	type Teclas
} from '../../src/lib/estado/atajos.ts';
import { desdeBloque, enBloque } from '../../src/lib/estado/catalogo.ts';
import { DONDE, porQueNo, QUE_HACE } from '../../src/lib/interfaz/atajos.ts';

const pulsar = (key: string, code = '', mas: { ctrlKey?: boolean; altKey?: boolean; metaKey?: boolean } = {}) =>
	teclaPulsada({ key, code, ctrlKey: false, altKey: false, metaKey: false, ...mas });

test('una tecla se escribe siempre igual, se pulse como se pulse', () => {
	expect(pulsar('n', 'KeyN')).toBe('n');
	expect(pulsar('N', 'KeyN')).toBe('n');
	expect(pulsar('Ñ', 'Semicolon')).toBe('ñ');
	expect(pulsar('/', 'Digit7')).toBe('/');
	// Con Ctrl y Alt, un teclado español escribe otra cosa: cuenta la tecla.
	expect(pulsar('€', 'KeyE', { ctrlKey: true, altKey: true })).toBe('Ctrl+Alt+e');
	expect(pulsar('˜', 'KeyN', { altKey: true })).toBe('Alt+n');
	// Las que no tienen letra no son un atajo, y las de Cmd son del sistema.
	expect(pulsar('ArrowDown')).toBeUndefined();
	expect(pulsar('Control', 'ControlLeft', { ctrlKey: true })).toBeUndefined();
	expect(pulsar('k', 'KeyK', { metaKey: true })).toBeUndefined();

	expect(partesDe('Ctrl+Alt+n')).toEqual(['Ctrl', 'Alt', 'n']);
	expect(partesDe('+')).toEqual(['+']);
	expect(partesDe('Alt++')).toEqual(['Alt', '+']);
	expect([esSuelta('n'), esSuelta('Alt+n')]).toEqual([true, false]);
});

test('de serie, cada tecla es de un solo atajo y ninguna está reservada', () => {
	const teclas = Object.values(DE_SERIE);
	expect(new Set(teclas).size).toBe(teclas.length);
	expect(teclas.filter(estaReservada)).toEqual([]);
	// Todos se explican y salen en la hoja, una vez.
	const enLaHoja = DONDE.flatMap(({ atajos }) => atajos.filter((a) => typeof a === 'string'));
	expect([...enLaHoja].sort()).toEqual([...ATAJOS].sort());
	expect(ATAJOS.filter((a) => !QUE_HACE[a])).toEqual([]);
});

test('Espacio, la interrogación y las del navegador no se pueden poner, y se dice por qué', () => {
	for (const tecla of [' ', '?', 'Ctrl+w', 'Ctrl+1', 'Alt+d']) {
		expect(estaReservada(tecla), tecla).toBe(true);
		expect(porQueNo(tecla), tecla).toMatch(/\.$/);
	}
	for (const tecla of ['x', 'ñ', 'Alt+x', 'Ctrl+Alt+n']) expect(estaReservada(tecla), tecla).toBe(false);
});

test('se cambia una, se intercambian dos y se vuelve a la de serie sin dejar rastro', () => {
	const con = conTecla({}, 'noLoSe', 'x');
	expect(con).toEqual({ noLoSe: 'x' });
	expect([quienUsa(con, 'x'), quienUsa(con, 'n'), quienUsa(con, 'p')]).toEqual(['noLoSe', undefined, 'pista']);
	expect(conTecla(con, 'noLoSe', 'n')).toEqual({});
	const cambiadas = conTecla(conTecla({}, 'noLoSe', 'p'), 'pista', 'n');
	expect([quienUsa(cambiadas, 'n'), quienUsa(cambiadas, 'p')]).toEqual(['pista', 'noLoSe']);
	// Y así se guardan y se leen.
	const guardadas = enBloque({}, { teclas: cambiadas });
	expect(guardadas).toEqual({ acceso: { reasignar: { noLoSe: 'p', pista: 'n' } } });
	expect(desdeBloque(guardadas).teclas).toEqual(cambiadas);
});

test('lo guardado se lee sin fiarse', () => {
	expect(leerTeclas(undefined)).toEqual({});
	expect(leerTeclas('n')).toEqual({});
	const raro = { noLoSe: 'x', pista: 7, lamina: 'Ctrl+w', cuaderno: '', otra: 'y', sonido: 'mm' };
	expect(leerTeclas(raro)).toEqual({ noLoSe: 'x' });
	// Dos con la misma: el que la había tomado vuelve a la suya.
	expect(leerTeclas({ noLoSe: 'p' })).toEqual({});
	const sinChoques = (teclas: Teclas) =>
		expect(new Set(ATAJOS.map((a) => teclaEn(teclas, a))).size).toBe(ATAJOS.length);
	sinChoques(leerTeclas({ noLoSe: 'x', pista: 'x' }));
	sinChoques(leerTeclas({ noLoSe: 'p', pista: 'l', lamina: 'l' }));
});
