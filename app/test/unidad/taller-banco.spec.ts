// El proyecto final en el taller: de dónde sale cada archivo de una fase, cómo se guardan y lo que mide la rúbrica.
import { expect, test } from '@playwright/test';
import { hayQueLeerLaPuerta } from '../../src/lib/director/puesta.ts';
import type { Criterio, MedidasProyecto } from '../../src/lib/nucleo/motor.ts';
import type { Archivo, InformeProyecto } from '../../src/lib/taller.ts';
import { conPiezas, estanPuestas, fasesEscritas, piezasPropias } from '../../src/lib/taller/piezas.ts';
import { CRITERIOS, ESCALONES, loMedido } from '../../src/lib/taller/rubrica.ts';
import { comoSeTeclean, resumenDeMedir } from '../../src/lib/taller/textos.ts';

const archivo = (ruta: string, codigo = `// ${ruta}`): Archivo => ({ ruta, codigo });
const fase = (rutas: string[], hechos: string[]) => ({ archivos: rutas.map((r) => archivo(r)), hechos });

const PRIMERA = fase(['src/main.rs', 'src/pista.rs'], ['src/main.rs']);
const SEGUNDA = fase(['src/main.rs', 'src/comparador.rs', 'src/pista.rs'], ['src/main.rs', 'src/pista.rs']);
const CUARTA = fase(
	['src/main.rs', 'src/caja.rs', 'src/comparador.rs', 'src/pista.rs'],
	['src/main.rs', 'src/comparador.rs', 'src/pista.rs']
);

test('cada archivo ya hecho se cambia por el que se escribió en su fase, y no por otro', () => {
	const antes = [
		{ reto: PRIMERA, trabajo: [archivo('src/main.rs', 'suyo'), archivo('src/pista.rs', 'la primera')] },
		// En la segunda también está la pista, pero ya hecha: no es ahí donde se escribió.
		{ reto: SEGUNDA, trabajo: [archivo('src/pista.rs', 'del Jefe'), archivo('src/comparador.rs', 'la segunda')] }
	];
	const piezas = piezasPropias(CUARTA, antes);
	expect(piezas).toEqual([archivo('src/comparador.rs', 'la segunda'), archivo('src/pista.rs', 'la primera')]);

	const puestos = conPiezas(CUARTA.archivos, piezas);
	expect(puestos.map((a) => a.ruta)).toEqual(CUARTA.archivos.map((a) => a.ruta));
	expect(estanPuestas(puestos, piezas)).toBe(true);
	expect(estanPuestas(CUARTA.archivos, piezas)).toBe(false);
	// El principal de cada fase y lo que hay que escribir no se tocan.
	expect(puestos[0]).toEqual(archivo('src/main.rs'));
	expect(puestos[1]).toEqual(archivo('src/caja.rs'));
});

test('sin fases escritas, o si se ha borrado lo escrito, se usa lo del Jefe', () => {
	expect(piezasPropias(CUARTA, [])).toEqual([]);
	expect(piezasPropias(CUARTA, [{ reto: PRIMERA, trabajo: null }])).toEqual([]);
	expect(fasesEscritas('{}')).toEqual([]);
	expect(fasesEscritas('{"historia":{"paradas":{"banco":{"escritas":["PF1","PF3"]}}}}')).toEqual(['PF1', 'PF3']);
});

test('los argumentos se enseñan como se teclean', () => {
	expect(comoSeTeclean(['alarma', 'radio.txt'])).toBe('alarma radio.txt');
	expect(comoSeTeclean(['falsa alarma', '', 'radio.txt'])).toBe('"falsa alarma" "" radio.txt');
});

test('la cámara se queda en la pantalla solo si se enseña entera y sin animación', () => {
	const eventos = [{ tipo: 'CamaraAbierta' as const }];
	expect(hayQueLeerLaPuerta({ eventos, movimiento: 'reducido' })).toBe(true);
	expect(hayQueLeerLaPuerta({ eventos, movimiento: 'completo' })).toBe(false);
	expect(hayQueLeerLaPuerta({ eventos, movimiento: 'reducido', ajusteApertura: 'corta' })).toBe(false);
	expect(hayQueLeerLaPuerta({ eventos: [], movimiento: 'reducido' })).toBe(false);
});

const medidas = (cambios: Partial<MedidasProyecto> = {}): MedidasProyecto => ({
	atraco_limpio: true,
	pruebas_propias: 9,
	prueba_vacio: true,
	prueba_repetidos: true,
	prueba_tildes: true,
	descubre_chapuzas: true,
	sin_panicos: true,
	errores_claros: true,
	display_de_errores: true,
	avisos: 0,
	funcion_mas_larga: 12,
	nombres_cortos: 0,
	sin_documentar: 0,
	modulos_aparte: 4,
	biblioteca: true,
	...cambios
});

test('la rúbrica dice lo que ha medido en cada criterio, en singular y en plural', () => {
	const dice = (criterio: Criterio, cambios: Partial<MedidasProyecto> = {}) =>
		loMedido(criterio, medidas(cambios)).join(' ');
	expect(dice('Funciona')).toBe('El gran golpe sale limpio.');
	expect(dice('Funciona', { atraco_limpio: false })).toBe('En el gran golpe salta la alarma.');
	expect(dice('PruebasPropias')).toBe('Pasan 9 pruebas. De lo raro, prueban: nada escrito, cifras repetidas, tildes.');
	expect(dice('PruebasPropias', { pruebas_propias: 1, prueba_vacio: false })).toBe(
		'Pasa 1 prueba. De lo raro, prueban: cifras repetidas, tildes. Falta probar: nada escrito.'
	);
	expect(dice('Legibilidad', { avisos: 1, nombres_cortos: 2, sin_documentar: 1 })).toBe(
		'1 aviso de `rustc`. La función más larga tiene 12 líneas. 2 nombres de una o dos letras. Sin comentario `///`: 1 cosa pública.'
	);
	expect(dice('Diseno', { modulos_aparte: 1, biblioteca: false })).toBe(
		'1 módulo en su propio archivo. No hay ninguna biblioteca.'
	);
	const chapuzas = [true, false, true].map((descubierta) => ({ nombre: 'x', descubierta, por: null }));
	expect(loMedido('PruebasPropias', medidas(), chapuzas).at(-1)).toBe('Descubren 2 de las 3 chapuzas del Palanca.');
	// Cada criterio pide algo distinto para cada metal.
	for (const { pide } of Object.values(CRITERIOS)) {
		expect(new Set(ESCALONES.map((e) => pide[e])).size).toBe(3);
	}
});

test('medir acaba en una frase', () => {
	const informe = { parado: false, error: null, rechazo: null, compila: true, diagnosticos: [] };
	const de = (cambios = {}) => ({ ...informe, ...cambios }) as unknown as InformeProyecto;
	expect(resumenDeMedir(de(), { notas: [], orfebre: true })).toContain('pan de oro en los cinco');
	expect(resumenDeMedir(de(), { notas: [], orfebre: false })).toMatch(/^Medido\./);
	expect(resumenDeMedir(de({ compila: false }))).toBe('Tu proyecto no compila: 0 errores.');
	expect(resumenDeMedir(de({ parado: true }))).toBe('Parado.');
});
