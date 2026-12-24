// Qué sala del Archivo Municipal se enseña: su distrito todavía no tiene cajas, así que las de aquí son de mentira.
import { expect, test } from '@playwright/test';
import { salaQueToca } from '../../src/lib/escena/salas.ts';

type Cajas = Parameters<typeof salaQueToca>[0];
type Acceso = Cajas[number]['acceso'];

/** Tres cajas en cada sala, y la blindada, que es de todo el distrito. */
const DEL_ARCHIVO = [
	['ujier', 'p06a'],
	['fichero', 'p06a'],
	['J06', 'p06a'],
	['teletipo', 'p06b'],
	['recortes', 'p06b'],
	['J07', 'p06b'],
	['blindada', null]
] as const;

/** Las del Archivo con `abiertas` ya abiertas, y la siguiente como se diga. */
const conAbiertas = (abiertas: number, siguiente: Acceso = 'Disponible'): Cajas =>
	DEL_ARCHIVO.map(([id, sala], i) => ({
		id,
		sala,
		acceso: i < abiertas ? 'Abierta' : i === abiertas ? siguiente : 'Bloqueada'
	}));

test('la ficha enseña la sala de la caja que toca', () => {
	expect(salaQueToca(conAbiertas(0))).toBe('p06a');
	expect(salaQueToca(conAbiertas(2, 'AMedias'))).toBe('p06a');
	expect(salaQueToca(conAbiertas(3))).toBe('p06b');
	expect(salaQueToca(conAbiertas(5, 'AMedias'))).toBe('p06b');
	// Con las de las dos salas abiertas ya no toca ninguna, aunque quede la blindada.
	expect(salaQueToca(conAbiertas(6))).toBeUndefined();
	expect(salaQueToca(conAbiertas(7))).toBeUndefined();
});

test('una escena pasa en la sala de su caja, se vaya por donde se vaya', () => {
	// Tras el pase de obra se está todavía en la primera sala, aunque lo siguiente ya sea de la otra.
	expect(salaQueToca(conAbiertas(3), { tipo: 'Tras', caja: 'J06' })).toBe('p06a');
	expect(salaQueToca(conAbiertas(3), { tipo: 'AntesDe', caja: 'teletipo' })).toBe('p06b');
	expect(salaQueToca(conAbiertas(6), { tipo: 'Tras', caja: 'J07' })).toBe('p06b');
	expect(salaQueToca(conAbiertas(6), { tipo: 'Tras', caja: 'blindada' })).toBeUndefined();
	expect(salaQueToca(conAbiertas(4), { tipo: 'Secreta' })).toBe('p06b');
});

test('se llega por la primera sala y se termina en la última', () => {
	expect(salaQueToca(conAbiertas(4), { tipo: 'AlLlegar' })).toBe('p06a');
	expect(salaQueToca(conAbiertas(6), { tipo: 'AlTerminar' })).toBe('p06b');
	expect(salaQueToca(conAbiertas(7), { tipo: 'AlTerminar' })).toBe('p06b');
});

test('las demás paradas no tienen salas', () => {
	const cajas: Cajas = [
		{ id: 'hucha', sala: null, acceso: 'Abierta' },
		{ id: 'J05', sala: null, acceso: 'Disponible' }
	];
	expect(salaQueToca(cajas)).toBeUndefined();
	expect(salaQueToca(cajas, { tipo: 'AlTerminar' })).toBeUndefined();
	expect(salaQueToca([], { tipo: 'AlLlegar' })).toBeUndefined();
});
