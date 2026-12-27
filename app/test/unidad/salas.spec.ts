// Qué sala se enseña en el Archivo Municipal y en el Banco Central. Las cajas de aquí son de mentira.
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
		parada: 6,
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
		{ id: 'hucha', parada: 5, sala: null, acceso: 'Abierta' },
		{ id: 'J05', parada: 5, sala: null, acceso: 'Disponible' }
	];
	expect(salaQueToca(cajas)).toBeUndefined();
	expect(salaQueToca(cajas, { tipo: 'AlTerminar' })).toBeUndefined();
	expect(salaQueToca([], { tipo: 'AlLlegar' })).toBeUndefined();
});

/** Las seis fases del Banco con `abiertas` ya abiertas. La quinta es la que abre la cámara. */
const fases = (abiertas: number, siguiente: Acceso = 'Disponible'): Cajas =>
	['PF1', 'PF2', 'PF3', 'PF4', 'PF5', 'PF6'].map((id, i) => ({
		id,
		parada: 'banco',
		sala: null,
		acceso: i < abiertas ? 'Abierta' : i === abiertas ? siguiente : 'Bloqueada'
	}));

test('en el Banco se entra en la cámara con la penúltima caja, y con todas se llega al final', () => {
	for (const abiertas of [0, 1, 3, 4]) expect(salaQueToca(fases(abiertas))).toBe('vestibulo');
	expect(salaQueToca(fases(4, 'AMedias'))).toBe('vestibulo');
	expect(salaQueToca(fases(5))).toBe('camara');
	expect(salaQueToca(fases(5, 'AMedias'))).toBe('camara');
	expect(salaQueToca(fases(6))).toBe('epilogo');
});

test('en el Banco, una escena pasa donde le toca, se vaya por donde se vaya', () => {
	// Con todo abierto, las que se vuelven a ver siguen pasando en su sitio.
	for (const cajas of [fases(5), fases(6)]) {
		expect(salaQueToca(cajas, { tipo: 'AlLlegar' })).toBe('vestibulo');
		expect(salaQueToca(cajas, { tipo: 'Tras', caja: 'PF4' })).toBe('vestibulo');
		expect(salaQueToca(cajas, { tipo: 'AntesDe', caja: 'PF5' })).toBe('vestibulo');
		expect(salaQueToca(cajas, { tipo: 'Tras', caja: 'PF5' })).toBe('camara');
		expect(salaQueToca(cajas, { tipo: 'Giro' })).toBe('camara');
		expect(salaQueToca(cajas, { tipo: 'AntesDe', caja: 'PF6' })).toBe('camara');
		expect(salaQueToca(cajas, { tipo: 'Tras', caja: 'PF6' })).toBe('camara');
		expect(salaQueToca(cajas, { tipo: 'AlTerminar' })).toBe('camara');
		expect(salaQueToca(cajas, { tipo: 'Epilogo' })).toBe('epilogo');
		expect(salaQueToca(cajas, { tipo: 'Secreta', tras: 'PF2' })).toBe('vestibulo');
		expect(salaQueToca(cajas, { tipo: 'Secreta', tras: 'PF5' })).toBe('camara');
	}
	expect(salaQueToca(fases(2), { tipo: 'Secreta' })).toBe('vestibulo');
});

test('mientras el Banco no tenga cajas, solo tienen sala las dos escenas que son suyas', () => {
	expect(salaQueToca([])).toBeUndefined();
	expect(salaQueToca([], { tipo: 'Giro' })).toBe('camara');
	expect(salaQueToca([], { tipo: 'Epilogo' })).toBe('epilogo');
});
