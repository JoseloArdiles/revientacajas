// La partitura de la apertura (plan 5.7.4), sin navegador: que cada cosa se vea cuando suena, que se siga en
// orden aunque el equipo se atasque y que se pueda saltar. Verla de verdad está en `e2e/apertura.spec.ts`.
import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { SONIDO_POR_DEFECTO } from '../../src/lib/audio/ajustes-sonido.ts';
import { girado } from '../../src/lib/caja/anillo.ts';
import {
	COMPASES,
	type Compas,
	type Manifiesto,
	NOMBRES_DE_CAJA,
	PARTITURAS,
	partituraDe,
	RENDERS,
	saltaCon,
	seguirPartitura,
	tipoDeCaja,
	type TipoDeCaja
} from '../../src/lib/caja/apertura.ts';
import { puesta } from '../../src/lib/director/puesta.ts';
import type { ClaseCaja, Evento, VistaPartida } from '../../src/lib/nucleo/generado/nucleo.js';

/** El paso del director con el que se abre una caja. */
function pasoDeAbrir(clase: ClaseCaja, evento: Evento) {
	const vista = { en_juego: { caja: { clase }, ronda: null }, paradas: [] } as unknown as VistaPartida;
	const pasos = puesta({
		eventos: [evento],
		antes: vista,
		despues: vista,
		movimiento: 'completo',
		sonido: SONIDO_POR_DEFECTO
	});
	return pasos.find((p) => p.evento === evento)!;
}

test.describe('la partitura y el sonido', () => {
	for (const [nombre, tipo, version, clase, evento] of [
		['la del distrito', 'distrito', 'completa', 'Distrito', { tipo: 'CajaDistritoAbierta', parada: 5 }],
		['la corta', 'caja-fuerte', 'corta', 'CajaFuerte', { tipo: 'CajaAbierta', caja: '05-el-puerto/muelle' }],
		['la de la hucha', 'hucha', 'corta', 'Hucha', { tipo: 'CajaAbierta', caja: '05-el-puerto/lonja' }],
		['la de la cámara', 'camara', 'completa', 'Sala', { tipo: 'CamaraAbierta' }]
	] as const) {
		test(`en ${nombre}, cada cosa se mueve cuando suena`, () => {
			const { entra, dura, fotogramas, fps, cuantosPestillos, entrePestillos } = partituraDe(tipo, version);
			const paso = pasoDeAbrir(clase, evento);
			const suena = (id: string) => paso.sonidos.filter((s) => s.id === id).map((s) => s.en);
			expect(paso.duracion).toBe(dura);
			expect(suena('cerca_cae')).toEqual([entra.cerca]);
			expect(suena('puerta_abre')).toEqual([entra.puerta]);
			// La puerta acaba de abrirse antes de que se pase a la pantalla siguiente.
			expect(entra.puerta! + ((fotogramas - 1) * 1000) / fps).toBeLessThanOrEqual(dura);
			if (version === 'corta') return;
			const pestillos = Array.from(
				{ length: cuantosPestillos },
				(_, i) => entra.pestillos! + i * entrePestillos
			);
			// Todos se han retirado cuando la puerta empieza a girar.
			expect(pestillos.at(-1)).toBeLessThan(entra.puerta!);
			expect(suena('pestillo')).toEqual(pestillos);
			expect(suena('luz_dentro')).toEqual([entra.puerta]);
			expect(suena('sello_conforme')).toEqual(entra.sello === undefined ? [] : [entra.sello]);
			expect(suena('monedas')).toEqual([entra.botin]);
		});
	}

	test('los compases van en su orden', () => {
		const deLaCamara = [partituraDe('camara', 'completa'), partituraDe('camara', 'corta')];
		for (const { entra, dura } of [...Object.values(PARTITURAS), ...deLaCamara]) {
			const cuando = COMPASES.flatMap((c) => entra[c] ?? []);
			expect(cuando).toEqual([...cuando].sort((a, b) => a - b));
			expect(cuando.at(-1)).toBeLessThan(dura);
		}
	});
});

/** El manifiesto de una caja, tal como se publica. */
function manifiestoDe(base: string): Manifiesto {
	const archivo = new URL(`../../static${base}/manifiesto.json`, import.meta.url);
	return JSON.parse(readFileSync(archivo, 'utf8')) as Manifiesto;
}

for (const [tipo, { base, frontal }] of Object.entries(RENDERS)) {
	test(`${tipo}: están los fotogramas que pide cada versión, y casan con su capa`, () => {
		const { recursos } = manifiestoDe(base);
		const { tam_2x, anclajes } = recursos[frontal]!;
		for (const version of ['completa', 'corta'] as const) {
			const { secuencia, fotogramas, fps, elegidos, entra, dura } = partituraDe(tipo as TipoDeCaja, version);
			const recurso = recursos[secuencia]!;
			if (elegidos) {
				// Los que se cogen de una más larga van en orden, del primero al último: la puerta queda igual de abierta.
				expect(elegidos).toHaveLength(fotogramas);
				expect([elegidos[0], elegidos.at(-1)]).toEqual([1, recurso.fotogramas]);
				expect(elegidos).toEqual([...new Set(elegidos)].sort((a, b) => a - b));
			} else expect(recurso.fotogramas).toBe(fotogramas);
			expect(entra.puerta! + ((fotogramas - 1) * 1000) / fps).toBeLessThanOrEqual(dura);
			// En el mismo sitio que la capa frontal: al cambiar una por otra, nada salta.
			expect(recurso.anclajes_base).toEqual(tam_2x);
			expect(recurso.anclajes?.dial).toEqual(anclajes?.dial);
			const [x0, y0, x1, y1] = recurso.recorte ?? [0, 0, ...tam_2x];
			expect(recurso.tam_2x).toEqual([x1 - x0, y1 - y0]);
			expect(Math.min(x0, y0, tam_2x[0] - x1, tam_2x[1] - y1)).toBeGreaterThanOrEqual(0);
		}
	});
}

test('la corta del distrito abre la puerta al paso de la corta de la caja fuerte', () => {
	const { elegidos, secuencia } = partituraDe('distrito', 'corta');
	const { grados } = manifiestoDe('/arte/caja-distrito').recursos[secuencia]!;
	const gira = elegidos!.map((n) => grados![n - 1]!);
	// La curva de su receta: `cubic-bezier(0.3, 0, 0.2, 1)`, en doce fotogramas y hasta los 105 grados.
	const comoLaCorta = [0, 4, 19, 42.7, 63.4, 78.1, 88.3, 95.3, 100, 102.9, 104.5, 105];
	for (const [i, grado] of gira.entries()) expect(Math.abs(grado - comoLaCorta[i]!)).toBeLessThan(8);
});

test('el esmalte del dial sigue a la puerta mientras gira', () => {
	const { anclajes, grados } = manifiestoDe('/arte/hucha').recursos['comun_hucha-apertura']!;
	const { dial, bisagra } = anclajes!;
	expect(grados![0]).toBe(0);
	expect(grados!.at(-1)).toBe(105);
	expect(girado(dial!, bisagra!, 0)).toEqual({ x: dial!.x, y: dial!.y, rx: dial!.r, ry: dial!.r });
	// De canto, solo se ve lo que sobresale, y a la izquierda de la bisagra.
	const deCanto = girado(dial!, bisagra!, 90);
	expect(deCanto.rx).toBeCloseTo(0);
	expect(deCanto.x).toBeCloseTo(bisagra!.x - (bisagra!.fondo! - dial!.fondo!));
	// A medio abrir, más estrecho y sin cambiar de altura.
	const aMedias = girado(dial!, bisagra!, 60);
	expect(aMedias.rx).toBeCloseTo(dial!.r! / 2);
	expect(aMedias).toMatchObject({ y: dial!.y, ry: dial!.r });
});

test('la puerta de la cámara tiene un pestillo por distrito, y tarda lo mismo que las demás', () => {
	const { cuantosPestillos, dura } = partituraDe('camara', 'completa');
	expect(cuantosPestillos).toBe(15);
	expect(dura).toBe(PARTITURAS.completa.dura);
	expect(NOMBRES_DE_CAJA.camara).toBe('La cámara del Banco Central');
});

test.describe('seguir la partitura', () => {
	let ahora = 0;
	let pendiente: (() => void) | undefined;
	const antes = { pedir: globalThis.requestAnimationFrame, quitar: globalThis.cancelAnimationFrame };

	test.beforeEach(() => {
		ahora = 1000;
		pendiente = undefined;
		globalThis.requestAnimationFrame = (paso) => {
			pendiente = () => paso(ahora);
			return 1;
		};
		globalThis.cancelAnimationFrame = () => (pendiente = undefined);
	});
	test.afterEach(() => {
		globalThis.requestAnimationFrame = antes.pedir;
		globalThis.cancelAnimationFrame = antes.quitar;
	});

	/** Pasa el tiempo y llega el fotograma siguiente de la pantalla. */
	function pasan(ms: number) {
		ahora += ms;
		const paso = pendiente;
		pendiente = undefined;
		paso?.();
	}
	function seguir() {
		const entran: Compas[] = [];
		return { entran, ...seguirPartitura(PARTITURAS.completa, (c) => entran.push(c), () => ahora) };
	}

	test('avisa de cada compás en su momento y acaba sola', async () => {
		const { entran, terminada } = seguir();
		expect(entran).toEqual(['dial']);
		pasan(399);
		expect(entran).toEqual(['dial']);
		pasan(1);
		expect(entran).toEqual(['dial', 'cerca']);
		for (let i = 0; i < 50; i++) pasan(50);
		expect(entran).toEqual([...COMPASES]);
		expect(await terminada).toBe(false);
		expect(pendiente).toBeUndefined();
	});

	test('si el equipo se atasca, no se pierde ninguno', async () => {
		const { entran, terminada } = seguir();
		pasan(5000);
		expect(entran).toEqual([...COMPASES]);
		expect(await terminada).toBe(false);
	});

	test('al saltarla no entra nada más', async () => {
		const { entran, terminada, saltar } = seguir();
		pasan(500);
		saltar();
		saltar();
		pasan(5000);
		expect(entran).toEqual(['dial', 'cerca']);
		expect(await terminada).toBe(true);
	});
});

test('se salta con cualquier tecla, pero no con las que sirven para otra cosa', () => {
	const tecla = (key: string, mas = {}) => ({ key, ctrlKey: false, altKey: false, metaKey: false, ...mas });
	for (const key of ['Escape', ' ', 'Enter', 'a', 'ArrowDown']) expect(saltaCon(tecla(key))).toBe(true);
	for (const key of ['Tab', 'Shift', 'Control', 'Alt']) expect(saltaCon(tecla(key))).toBe(false);
	// «Ctrl» y «+» agranda la página: es de quien juega, no de la animación.
	expect(saltaCon(tecla('+', { ctrlKey: true }))).toBe(false);
});

test('cada clase de caja tiene su dibujo', () => {
	expect(tipoDeCaja('Hucha')).toBe('hucha');
	expect(tipoDeCaja('Taquilla')).toBe('hucha');
	expect(tipoDeCaja('Distrito')).toBe('distrito');
	for (const clase of ['CajaFuerte', 'CajaBlindada', 'Sala', undefined] as const) {
		expect(NOMBRES_DE_CAJA[tipoDeCaja(clase)]).toBe('La caja fuerte');
	}
});
