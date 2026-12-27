// Los encargos de las 14 etapas (T14): los que hay, en qué orden salen y lo que se gana con ellos, con el contenido y el
// núcleo de verdad. Que cada uno se pueda hacer lo comprueba `escritorio/encargos.spec.ts`, con `rustc`.
import { readdirSync, readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { initSync, Motor, type Evento } from '../../src/lib/nucleo/generado/nucleo.js';
import type { InformeEtapa } from '../../src/lib/nucleo/generado/taller.d.ts';
import { elSiguiente, encargosHechos, hechosPorEtapa, porEtapa, resumenDelEncargo } from '../../src/lib/taller/encargos.ts';
import { resolver, SOLUCIONES } from '../escritorio/soluciones.ts';

const contenido = new URL('../../static/contenido/', import.meta.url);
const ejemplos = new URL('../../../examples/', import.meta.url);
const leer = (ruta: string) => readFileSync(new URL(ruta, contenido), 'utf8');

const indice = leer('indice.json');
const { distritos } = JSON.parse(indice) as { distritos: { archivos?: { ruta: string }[] }[] };
const encargos = porEtapa(distritos.flatMap((d) => d.archivos ?? []).map(({ ruta }) => leer(ruta)));
const etapas = readdirSync(ejemplos)
	.filter((n) => /^etapa\d\d_\w+\.rs$/.test(n))
	.map((n) => n.slice(0, -3))
	.sort();

/** Un motor con las insignias cargadas, como el de la app. */
function motorEntero(): Motor {
	initSync({ module: readFileSync(new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url)) });
	const motor = new Motor(indice, undefined, 7n);
	motor.cargar_coleccion(leer(motor.coleccion_por_cargar()!));
	return motor;
}

const hacer = (motor: Motor, etapa: string, encargo: string): Evento[] =>
	motor.despachar({ tipo: 'RegistrarTaller', informe: { tipo: 'Encargo', etapa, encargo } }, 600).eventos;

test('cada etapa tiene dos o tres encargos, de menos a más y con sus tres pistas', () => {
	expect(etapas).toHaveLength(14);
	expect([...encargos.keys()].sort()).toEqual(etapas);
	for (const [etapa, suyos] of encargos) {
		expect(suyos.length, etapa).toBeGreaterThanOrEqual(2);
		expect(suyos.length, etapa).toBeLessThanOrEqual(3);
		const niveles = suyos.map((e) => e.nivel);
		expect(niveles, etapa).toEqual(niveles.toSorted());
		for (const { id, pistas, enunciado, texto } of suyos) {
			expect(pistas, id).toHaveLength(3);
			// Si acaba en dos puntos, detrás va lo que tiene que salir en la terminal.
			expect(enunciado.endsWith(':'), id).toBe(texto !== undefined);
		}
	}
});

test('todos tienen su solución, y lo que cambia sigue estando en la etapa', () => {
	const todos = [...encargos.values()].flat();
	expect(Object.keys(SOLUCIONES).sort()).toEqual(todos.map((e) => e.id).sort());
	for (const { id, etapa } of todos) {
		const original = readFileSync(new URL(`${etapa}.rs`, ejemplos), 'utf8').replaceAll('\r\n', '\n');
		expect(resolver(id, original), id).not.toBe(original);
	}
});

test('se cobran la primera vez, y con uno en cada etapa se gana «La ruta completa»', () => {
	const motor = motorEntero();
	const ganadas: string[] = [];
	etapas.forEach((etapa, i) => {
		const { id } = encargos.get(etapa)![0]!;
		const eventos = hacer(motor, etapa, id);
		expect(eventos.map((e) => e.tipo), etapa).toEqual(expect.arrayContaining(['BotinCobrado', 'OficioSube']));
		expect(hacer(motor, etapa, id), 'otra vez, nada').toEqual([]);
		expect(encargosHechos(motor.exportar()).size).toBe(i + 1);
		expect(hechosPorEtapa(motor.exportar()).get(etapa)).toBe(1);
		const suyas = eventos.flatMap((e) => (e.tipo === 'InsigniaConseguida' ? [e.logro] : []));
		// La insignia no llega ni una etapa antes.
		expect(suyas.includes('la_ruta_completa'), etapa).toBe(i === 13);
		ganadas.push(...suyas);
	});
	expect(ganadas).toContain('la_ruta_completa');
	expect(motor.estuche().find((i) => i.id === 'la_ruta_completa')?.conseguida).not.toBeNull();
	motor.free();
});

test('el siguiente es el primero que falta', () => {
	const suyos = encargos.get('etapa01_hola')!;
	const [uno, dos, tres] = suyos.map((e) => e.id) as [string, string, string];
	const tras = (hechos: string[], este: string) => elSiguiente(suyos, new Set(hechos), este)?.id;
	expect(tras([], uno)).toBe(dos);
	expect(tras([uno, dos], dos)).toBe(tres);
	// Si se han hecho salteados, vuelve al que se dejó atrás.
	expect(tras([dos, tres], tres)).toBe(uno);
	expect(tras([uno, dos, tres], tres)).toBeUndefined();
	expect(encargosHechos('{}').size).toBe(0);
	expect(hechosPorEtapa('{}').size).toBe(0);
});

test('al comprobarlo se dice qué falta o lo que se gana', () => {
	const informe = (cambios: Partial<InformeEtapa>, corte = {}): InformeEtapa => ({
		etapa: 'etapa01_hola',
		superado: false,
		nota: '**Todavía compila.** El encargo es romperla hasta que salga E0384.',
		informe: {
			parado: false,
			error: null,
			rechazo: null,
			compila: true,
			diagnosticos: [],
			ejecucion: null,
			ms_compilacion: 1,
			...corte
		},
		propias: [],
		apunte: null,
		...cambios
	});
	const hecho = informe({ superado: true, nota: '**Encargo hecho.** Conforme.' });
	const pago: Evento[] = [
		{ tipo: 'BotinCobrado', monedas: 25, prima: 0 },
		{ tipo: 'OficioSube', puntos: 20, motivo: 'taller' as never }
	];
	expect(resumenDelEncargo(informe({}), [], true)).toMatch(/Todavía compila/);
	expect(resumenDelEncargo(informe({ nota: null }, { parado: true }), [], true)).toBe('Parado.');
	expect(resumenDelEncargo(informe({ nota: null }, { rechazo: 'No se puede usar `unsafe`.' }), [], true)).toBe(
		'No se puede usar `unsafe`.'
	);
	expect(resumenDelEncargo(hecho, pago, true)).toBe(
		'**Encargo hecho.** Conforme. Te llevas 25 monedas y 20 de oficio.'
	);
	expect(resumenDelEncargo(hecho, [], true)).toMatch(/cada encargo se paga una vez\.$/);
	expect(resumenDelEncargo(hecho, [], false)).toMatch(/Sin una partida abierta no se cobra/);
});
