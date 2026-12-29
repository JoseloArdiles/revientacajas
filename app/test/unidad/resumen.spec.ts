// Lo que dicen la ficha de un distrito y los resúmenes, y los datos para practicar fuera del juego.
import { existsSync, readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import type { VistaCaja, VistaParada, VistaPartida, VistaResumen } from '../../src/lib/nucleo/generado/nucleo.js';
import * as frases from '../../src/lib/resumen/frases.ts';
import { codigoDeLaEtapa, fueraDelJuego, numeroDeEtapa } from '../../src/lib/resumen/fuera.ts';

const indice = JSON.parse(
	readFileSync(new URL('../../static/contenido/indice.json', import.meta.url), 'utf8')
) as { distritos: { parada: number | 'banco' }[] };

/** Una caja de la parada 5. Lo que no se diga es lo de una hucha sin tocar. */
const caja = (otra: Partial<VistaCaja>): VistaCaja => ({
	id: '05-el-puerto/consigna',
	parada: 5,
	sala: null,
	nombre: 'La hucha de la consigna',
	clase: 'Hucha',
	contador: { numero: 1, total: 4 },
	acceso: 'Disponible',
	ruedas: { cuantas: 0, total: 4 },
	reto_de_escribir: null,
	escrita: false,
	...otra
});
const parada = (estado: VistaParada['estado'], cual: VistaParada['parada'] = 5) =>
	({ parada: cual, estado, pestillo: 'echado' }) as VistaParada;

test('cada parada tiene su tema, y sus etapas existen en examples/', () => {
	for (const { parada: cual } of indice.distritos) {
		const fuera = fueraDelJuego(cual);
		expect(fuera?.tema, `parada ${cual}`).toMatch(/\S/);
		expect(fuera?.rustlings.length, `parada ${cual}`).toBeGreaterThan(0);
		// En la 13 no hay ninguna etapa: el juego de terminal no anota lifetimes.
		expect(fuera?.etapas.length === 0, `parada ${cual}`).toBe(cual === 13);
		for (const etapa of fuera?.etapas ?? []) {
			if (numeroDeEtapa(etapa) === undefined) continue;
			expect(existsSync(new URL(`../../../examples/${etapa.nombre}.rs`, import.meta.url)), etapa.nombre).toBe(true);
			expect(etapa.orden).toMatch(new RegExp(`^cargo (run|test) --example ${etapa.nombre}$`));
			expect(codigoDeLaEtapa(etapa)).toContain(`/examples/${etapa.nombre}.rs`);
		}
	}
	expect(fueraDelJuego(99)).toBeUndefined();
	expect(fueraDelJuego('banco')?.etapas[0]?.orden).toBe('cargo run');
});

test('toca la caja a medias; si no, la primera, y la blindada nunca', () => {
	const hucha = caja({ acceso: 'Abierta' });
	const fuerte = caja({ id: 'b', clase: 'CajaFuerte', contador: { numero: 2, total: 4 } });
	const blindada = caja({ id: 'c', clase: 'CajaBlindada', contador: null, acceso: 'AMedias' });
	const distrito = caja({ id: 'J05', clase: 'Distrito', contador: { numero: 4, total: 4 }, acceso: 'Bloqueada' });
	expect(frases.laQueToca([hucha, fuerte, blindada, distrito])).toBe(fuerte);
	expect(frases.laQueToca([hucha, blindada])).toBeUndefined();
	// Convalidada, o con el examen aprobado, la del distrito no espera a las demás.
	const lista = { ...distrito, acceso: 'Disponible' as const };
	expect(frases.laQueToca([caja({}), fuerte, blindada, lista])).toBe(lista);
	const aMedias = { ...fuerte, acceso: 'AMedias' as const };
	expect(frases.laQueToca([caja({}), aMedias, blindada, lista])).toBe(aMedias);
});

test('cómo va cada caja', () => {
	expect(frases.comoVa(caja({ acceso: 'Abierta', ruedas: { cuantas: 4, total: 4 } }))).toBe('abierta, 4 de 4 ruedas');
	expect(frases.comoVa(caja({ acceso: 'AMedias', ruedas: { cuantas: 2, total: 5 } }))).toBe('a medias, 2 de 5 ruedas');
	expect(frases.comoVa(caja({ acceso: 'Abierta', escrita: true, ruedas: { cuantas: 1, total: 1 } }))).toBe(
		'abierta y escrita en el taller, 1 de 1 rueda'
	);
	expect(frases.comoVa(caja({ acceso: 'Abierta' }), true)).toBe('abierta, la estás repitiendo');
	// La taquilla no tiene ruedas, y en el Banco no se abren cajas: se terminan fases.
	expect(frases.comoVa(caja({ clase: 'Taquilla', acceso: 'Abierta', ruedas: { cuantas: 0, total: 0 } }))).toBe('abierta');
	expect(frases.comoVa(caja({ parada: 'banco', acceso: 'Abierta', ruedas: { cuantas: 4, total: 4 } }))).toBe(
		'terminada, 4 de 4 ruedas'
	);
	expect(frases.comoVaLaBlindada({ acceso: 'Bloqueada' })).toBe('Caja blindada: sin abrir');
	expect(frases.comoVaLaBlindada({ acceso: 'Disponible' })).toBe('Caja blindada: sin abrir');
	expect(frases.comoVaLaBlindada({ acceso: 'Abierta' })).toBe('Caja blindada: abierta');
});

test('una caja solo se está repitiendo si es la que hay puesta y no se ha vuelto a abrir', () => {
	const suya = caja({ acceso: 'Abierta' });
	const con = (id: string, abierta: boolean) => ({ en_juego: { caja: { id }, abierta } }) as unknown as VistaPartida;
	expect(frases.seEstaRepitiendo(con(suya.id, false), suya)).toBe(true);
	expect(frases.seEstaRepitiendo(con(suya.id, true), suya)).toBe(false);
	expect(frases.seEstaRepitiendo(con('otra', false), suya)).toBe(false);
	expect(frases.seEstaRepitiendo(con(suya.id, false), caja({ acceso: 'AMedias' }))).toBe(false);
});

test('la ficha empieza por lo que toca hacer', () => {
	const cajas = [caja({}), caja({ id: 'b', acceso: 'Bloqueada' })];
	expect(frases.loQueTocaEn(parada('abierta'), cajas).titulo).toBe('Parada nueva');
	const empezada = [
		caja({ acceso: 'Abierta' }),
		caja({ clase: 'CajaFuerte', nombre: 'La aduana', contador: { numero: 2, total: 4 }, acceso: 'AMedias', ruedas: { cuantas: 4, total: 5 } })
	];
	expect(frases.loQueTocaEn(parada('abierta'), empezada)).toEqual({
		titulo: 'Ahora toca la caja fuerte 2 de 4',
		detalle: '«La aduana». La dejaste a medias: te queda 1 rueda.'
	});
	expect(frases.loQueTocaEn(parada('convalidada'), cajas).detalle).toContain('El pestillo pide su caja del distrito');
	expect(frases.loQueTocaEn(parada('terminada'), []).titulo).toBe('Pestillo 5 retirado');
	// El prólogo no tiene pestillo.
	expect(frases.loQueTocaEn(parada('terminada', 0), []).titulo).toBe('Prólogo terminado');
	expect(frases.loQueTocaEn(parada('terminada', 'banco'), []).titulo).toBe('El golpe del siglo está hecho');
	expect(frases.irA({ parada: 6, nombre: 'El Archivo' }, true)).toBe('Empezar El Archivo');
	expect(frases.irA({ parada: 6, nombre: 'El Archivo' }, false)).toBe('Seguir en El Archivo');
});

test('el dorado y las llaves de la parada', () => {
	expect(frases.paraDorarlo('retirado', 2, 9)).toBe('Para dorarlo, pule las 9 llaves del distrito. Llevas 2.');
	expect(frases.paraDorarlo('retirado', 0, 9)).toContain('Todavía no llevas ninguna');
	expect(frases.paraDorarlo('dorado', 9, 9)).toMatch(/^Está dorado/);
	const talla = (...cuales: string[]) => cuales.map((t) => ({ talla: t }));
	expect(frases.cuantasDeCada(talla('tallada', 'pulida', 'consolidada', 'tallada', 'en_bruto'))).toBe(
		'2 pulidas, 2 talladas y 1 en bruto'
	);
	expect(frases.cuantasDeCada(talla('tallada'))).toBe('1 tallada');
});

test('la barra del botín reparte todo lo que se podía ganar', () => {
	// Las cifras del ejemplo del plan (4.8.1).
	const composicion = { valian: 75, por_tropiezos: 9, por_pistas: 4, porcentaje_de_prima: 10, prima_posible: 19 };
	expect(frases.botinPosible(composicion)).toBe(94);
	const trozos = frases.trozosDelBotin(composicion, { bolsa: 62, prima: 6 }, 1);
	expect(trozos.map((t) => t.texto)).toEqual([
		'Ruedas: 62 de 75',
		'Prima: +6 (1 alarma: +10 %)',
		'Por tropiezos: −9',
		'Por pistas: −4'
	]);
	expect(trozos.reduce((suma, t) => suma + t.monedas, 0)).toBe(75 + 6);
	// Lo que no se ha perdido no se nombra, y lo ganado se dice siempre.
	const perfecta = { valian: 40, por_tropiezos: 0, por_pistas: 0, porcentaje_de_prima: 25, prima_posible: 10 };
	expect(frases.trozosDelBotin(perfecta, { bolsa: 40, prima: 10 }, 0).map((t) => t.texto)).toEqual([
		'Ruedas: 40 de 40',
		'Prima: +10 (sin alarmas: +25 %)'
	]);
	const nada = { valian: 40, por_tropiezos: 40, por_pistas: 0, porcentaje_de_prima: 0, prima_posible: 10 };
	expect(frases.trozosDelBotin(nada, { bolsa: 0, prima: 0 }, 3)[0]?.texto).toBe('Ruedas: 0 de 40');
});

const ruedas: VistaResumen['ruedas'] = [
	{ reto: 'a', intentos: 1, pista: 0, botin: 15 },
	{ reto: 'b', intentos: 2, pista: 0, botin: 6 },
	{ reto: 'c', intentos: 1, pista: 2, botin: 11 },
	{ reto: 'd', intentos: 3, pista: 1, botin: 3 },
	{ reto: 'e', intentos: 1, pista: 1, botin: 11 }
];

test('las ruedas que volvieron y las que se abrieron con pista', () => {
	expect(frases.comoFueron(ruedas)).toEqual(['Con pista: 3 (estetoscopio, rayos X).', 'Volvieron: 2.']);
	expect(frases.comoFueron(ruedas.slice(0, 1))).toEqual([]);
	expect(ruedas.map(frases.comoFue)).toEqual([
		'a la primera',
		'volvió 1 vez',
		'a la primera, con rayos X',
		'volvió 2 veces, con el estetoscopio',
		'a la primera, con el estetoscopio'
	]);
	expect(frases.comoFue({ intentos: 1, pista: 3 })).toBe('a la primera, con la chuleta');
});

test('lo que costó, con el día en que vuelve', () => {
	const cambio = (concepto: string, proximo_repaso: number) =>
		({ concepto, proximo_repaso }) as VistaResumen['llaves'][number];
	const llaves = ['C1', 'C2', 'C3', 'C4', 'C5'];
	const nombre = (id: string) => (id === 'C2' ? 'Mover un `String`' : undefined);
	const resumen = { ruedas, llaves: [cambio('C2', 11), cambio('C4', 14)] };
	expect(frases.loQueCosto(resumen, llaves, nombre, 10)).toEqual({
		nombres: ['Mover un `String`', 'C4'],
		vuelve: 'Los repasarás mañana, con otro código.'
	});
	const una = { ruedas: ruedas.slice(0, 2), llaves: resumen.llaves };
	expect(frases.loQueCosto(una, llaves, nombre, 11)?.vuelve).toBe('Lo puedes repasar hoy mismo, con otro código.');
	expect(frases.loQueCosto({ ruedas: ruedas.slice(0, 1), llaves: [] }, llaves, nombre, 10)).toBeUndefined();
});

test('los textos no llevan palabras que el juego no usa', () => {
	const cajas = ['a', 'b', 'c', 'd', 'e', 'f'].map(frases.loQueDiceReme);
	// Según la caja sale una u otra, y siempre la misma para la misma.
	expect(new Set(cajas).size).toBeGreaterThan(1);
	expect(frases.loQueDiceReme('J05')).toBe(frases.loQueDiceReme('J05'));
	const todos = [...cajas, frases.OPCIONAL, frases.queDaRepetir(5), frases.queDaRepetir('banco')].join(' ');
	expect(todos).not.toMatch(/vidas?\b|ganzúa|linterna|es fácil|bóveda|almacén/i);
	expect(frases.queDaRepetir('banco')).toMatch(/^Repetir una fase/);
});
