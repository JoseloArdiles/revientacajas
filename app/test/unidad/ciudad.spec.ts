// La maqueta de Herrumbre (`lib/ciudad`) contra lo que hay en el contenido: cada parada tiene su edificio en su sitio y cada
// obra se nota en el suyo. Y lo que dice cada parada en las dos vistas del plano (`lib/plano/paradas.ts`).
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { edificioDe } from '../../src/lib/ciudad/edificios.ts';
import { lasObras, QUE_SE_VE } from '../../src/lib/ciudad/obras.ts';
import { ALTO, ANCHO, CIUDAD, huecoDe } from '../../src/lib/ciudad/suelo.ts';
import type { Parada, VistaCaja, VistaCosmetico, VistaParada } from '../../src/lib/nucleo/motor.ts';
import { paradaActual, paradasDelPlano, sePuedeElegir, type Orden } from '../../src/lib/plano/paradas.ts';

const leer = (ruta: string) => readFileSync(new URL(`../../${ruta}`, import.meta.url), 'utf8');
const PARADAS: Parada[] = [...Array.from({ length: 16 }, (_, i) => i), 'banco'];

const obras = leer('../contenido/cosmeticos.toml')
	.split('[[cosmetico]]')
	.filter((c) => c.includes('categoria = "obra"'))
	.map((c) => {
		const desde = /^desde = "?(\w+)"?$/m.exec(c)![1]!;
		return { id: /^id = "(\w+)"$/m.exec(c)![1]!, parada: desde === 'banco' ? desde : Number(desde) };
	});

test('cada parada tiene su obra, con su texto, y la obra se nota en su edificio', () => {
	expect(obras.map((o) => o.parada)).toEqual(PARADAS);
	expect(Object.keys(QUE_SE_VE).sort()).toEqual(obras.map((o) => o.id).sort());
	for (const parada of PARADAS) {
		const { piezas, sin, con } = edificioDe(parada);
		expect(piezas.length, `parada ${parada}`).toBeGreaterThan(5);
		expect(con.length, `la obra de la parada ${parada}`).toBeGreaterThan(0);
		expect(con, `la obra de la parada ${parada}`).not.toEqual(sin);
		expect(JSON.stringify([piezas, sin, con])).not.toMatch(/NaN|null|Infinity/);
	}
});

test('los edificios caben en la maqueta y no se tapan unos a otros', () => {
	const huecos = PARADAS.map((parada) => ({ parada, ...huecoDe(parada) }));
	for (const h of huecos) {
		expect(h.x, `parada ${h.parada}`).toBeGreaterThanOrEqual(0);
		expect(h.y, `parada ${h.parada}`).toBeGreaterThanOrEqual(0);
		expect(h.x + h.ancho, `parada ${h.parada}`).toBeLessThanOrEqual(ANCHO);
		// Debajo va su letrero.
		expect(h.letrero[1], `parada ${h.parada}`).toBeLessThanOrEqual(ALTO - 40);
	}
	// Las cajas que los rodean se pueden rozar por una esquina; más de una décima parte ya sería taparse.
	const encimados = huecos.flatMap((a, i) =>
		huecos.slice(i + 1).flatMap((b) => {
			const w = Math.min(a.x + a.ancho, b.x + b.ancho) - Math.max(a.x, b.x);
			const h = Math.min(a.y + a.alto, b.y + b.alto) - Math.max(a.y, b.y);
			const parte = w > 0 && h > 0 ? (w * h) / Math.min(a.ancho * a.alto, b.ancho * b.alto) : 0;
			return parte > 0.1 ? [`${a.parada} y ${b.parada}: ${Math.round(parte * 100)} %`] : [];
		})
	);
	expect(encimados).toEqual([]);
	expect(JSON.stringify(CIUDAD)).not.toMatch(/NaN|null|Infinity/);
	expect(CIUDAD.capas.length).toBeGreaterThan(5);
});

test('las obras se cuentan por el catálogo: pagadas, por pagar y las que aún no salen', () => {
	const cosmetico = (id: string, desde: Parada, tuyo: boolean, a_la_venta: boolean) =>
		({ cosmetico: { id, nombre: id, categoria: 'obra', precio: 300, desde }, tuyo, a_la_venta }) as VistaCosmetico;
	const otra = { cosmetico: { id: 'x', categoria: 'esmalte_dial' }, tuyo: true } as VistaCosmetico;
	expect(lasObras([otra, cosmetico('a', 1, true, false), cosmetico('b', 2, false, true), cosmetico('c', 'banco', false, false)])).toEqual([
		{ id: 'a', nombre: 'a', parada: 1, precio: 300, pagada: true, sePuedePagar: false },
		{ id: 'b', nombre: 'b', parada: 2, precio: 300, pagada: false, sePuedePagar: true },
		{ id: 'c', nombre: 'c', parada: 'banco', precio: 300, pagada: false, sePuedePagar: false }
	]);
});

// --- Lo que dice cada parada --------------------------------------------------------------------------

const NOMBRES = ['Estación', 'Casilleros', 'Mercado', 'Oficios', 'Cocheras', 'Puerto'];
const parada = (n: Parada, estado: VistaParada['estado'], mas: Partial<VistaParada> = {}) =>
	({ parada: n, nombre: n === 'banco' ? 'Banco' : NOMBRES[n], estado, pestillo: estado === 'terminada' ? 'retirado' : 'echado', llaves_por_repasar: 0, ...mas }) as VistaParada;
/** Las cuatro cajas de una parada, con tantas abiertas; `blindada`, cómo está la quinta. */
const cajas = (n: Parada, abiertas: number, siguiente: VistaCaja['acceso'] = 'Bloqueada', blindada?: VistaCaja['acceso']) =>
	[
		...Array.from({ length: 4 }, (_, i) => ({
			parada: n,
			clase: 'CajaFuerte',
			acceso: i < abiertas ? 'Abierta' : i === abiertas ? siguiente : 'Bloqueada'
		})),
		...(blindada ? [{ parada: n, clase: 'CajaBlindada', acceso: blindada }] : [])
	] as VistaCaja[];
const ORDEN: Orden = [
	{ parada: 0 },
	{ parada: 1, tras: [0] },
	{ parada: 2, tras: [1] },
	{ parada: 3, tras: [1] },
	{ parada: 4, tras: [2, 3] },
	{ parada: 5, tras: [4] }
];

test('la caja blindada va aparte: ni se cuenta, ni hace falta, ni es donde se está', () => {
	const vista = {
		paradas: [parada(1, 'terminada'), parada(2, 'terminada', { pestillo: 'dorado' }), parada(3, 'abierta')],
		cajas: [...cajas(1, 4, undefined, 'Disponible'), ...cajas(2, 4, undefined, 'Abierta'), ...cajas(3, 1, 'Disponible')]
	};
	const aqui = paradaActual(vista);
	expect(aqui).toBe(3);
	const [una, dos, tres] = paradasDelPlano(vista, aqui, ORDEN);
	expect(una).toMatchObject({ comoVa: 'Terminada: 4 de 4 cajas', cajas: 4, abiertas: 4, blindada: false, dorado: false });
	expect(dos).toMatchObject({ comoVa: 'Terminada: 4 de 4 cajas y la blindada, pestillo dorado', blindada: true, dorado: true });
	expect(tres).toMatchObject({ comoVa: '1 de 4 cajas abiertas', cartel: 'Estás aquí', blindada: undefined });
});

test('cada parada cerrada dice cuál la abre, aunque no sea la de antes', () => {
	const vista = {
		paradas: [parada(1, 'abierta'), parada(2, 'bloqueada'), parada(3, 'bloqueada'), parada(4, 'bloqueada'), parada('banco', 'bloqueada')],
		cajas: [...cajas(1, 0, 'Disponible'), ...cajas(2, 0), ...cajas(3, 0), ...cajas(4, 0)]
	};
	const dicho = paradasDelPlano(vista, 1, ORDEN).map((p) => p.comoVa);
	expect(dicho).toEqual([
		'0 de 4 cajas abiertas',
		'Se abre al terminar Casilleros',
		'Se abre al terminar Casilleros',
		'Se abre al terminar Mercado y Oficios',
		'Se abre con los 15 pestillos retirados'
	]);
	// Solo la primera cerrada y el Banco lo repiten en pantalla.
	expect(paradasDelPlano(vista, 1, ORDEN).map((p) => p.seLee)).toEqual([true, true, false, false, true]);
	// Sin el índice todavía, la de antes.
	expect(paradasDelPlano(vista, 1)[3]!.comoVa).toBe('Se abre al terminar Oficios');
});

test('«Empieza aquí», «Puedes elegir el orden» y las llaves que piden repaso', () => {
	const vista = {
		paradas: [parada(1, 'terminada', { llaves_por_repasar: 2 }), parada(2, 'abierta'), parada(3, 'abierta')],
		cajas: [...cajas(1, 4), ...cajas(2, 0, 'Disponible'), ...cajas(3, 0, 'Disponible')]
	};
	const paradas = paradasDelPlano(vista, paradaActual(vista), ORDEN);
	expect(paradas.map((p) => p.cartel)).toEqual([undefined, 'Empieza aquí', undefined]);
	expect(paradas.map((p) => p.repaso)).toEqual([2, 0, 0]);
	expect(paradas[2]!.comoVa).toBe('Disponible');
	expect(sePuedeElegir(paradas)).toBe(true);
	// Con una ya empezada, no hay nada que elegir.
	const empezada = { ...vista, cajas: [...cajas(1, 4), ...cajas(2, 0, 'AMedias'), ...cajas(3, 0, 'Disponible')] };
	const despues = paradasDelPlano(empezada, paradaActual(empezada), ORDEN);
	expect(despues[1]!.cartel).toBe('Estás aquí');
	expect(sePuedeElegir(despues)).toBe(false);
});
