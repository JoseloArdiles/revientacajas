// Lo que las pantallas le cuentan al diario de sesión (plan 6.11.6): cuándo se apunta cada cosa y qué dice. La
// pantalla de verdad se prueba en `test/e2e/diario.spec.ts`; lo que sale después de aquí, en `datos-uso.spec.ts`.
import { readdirSync, readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import type { Apunte, Entrada } from '../../src/lib/diario/apuntes.ts';
import { Diario } from '../../src/lib/diario/diario.ts';
import { pantallaDe } from '../../src/lib/diario/donde.ts';
import {
	COMPILACION_LARGA,
	errorDelTaller,
	LecturaDelPlan,
	limiteDe,
	loVisto,
	mirarLamina,
	OfertaDePista,
	RetoDelTaller,
	type InformeDelTaller,
	type Lamina
} from '../../src/lib/diario/mirado.ts';
import { initSync, Motor, type Accion } from '../../src/lib/nucleo/generado/nucleo.js';

const EQUIPO = { plataforma: 'web', juego: '0.1.0', contenido: '0123456789ab' } as const;

test.beforeAll(() => {
	const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);
	initSync({ module: readFileSync(wasm) });
});

test.beforeEach(() => {
	const value = { getItem: () => null, setItem: () => {} };
	Object.defineProperty(globalThis, 'localStorage', { value, configurable: true });
});

/** Un diario recién abierto y un reloj que solo avanza cuando se le dice. */
function abierto() {
	let ahora = 0;
	const motor = new Motor(undefined, undefined, 7n);
	const diario = new Diario(motor, EQUIPO, () => ahora);
	const hacer = (accion: Accion) => diario.hecha(accion, 0, motor.despachar(accion, 0));
	hacer({ tipo: 'EmpezarCaja', parada: 0, caja: '00-ejemplo/hucha' });
	const reto = () => {
		const cerradura = motor.vista().en_juego?.cerradura;
		return (cerradura?.tipo === 'Ruedas' && cerradura.reto?.id) || '';
	};
	return {
		diario,
		hacer,
		reto,
		reloj: () => ahora,
		pasan: (ms: number) => (ahora += ms),
		/** Lo que se ha apuntado, sin las acciones ni el principio. */
		apuntes: () =>
			diario.sesion.entradas
				.filter(({ que }) => que !== 'inicio' && que !== 'accion')
				.map(({ t: _, ...apunte }: Entrada) => apunte as Apunte)
	};
}

const lamina = (vistos: number[], guion = 'G05-mover-string', pasos = 9): Lamina => ({
	guion,
	pasos,
	vistos: new Set(vistos)
});

// -------------------------------------------------------------------------------------------------
// Cuándo se apunta
// -------------------------------------------------------------------------------------------------

test('lo que se mira se apunta una sola vez, al dejar de mirarlo', () => {
	const { diario, apuntes } = abierto();
	const dejar = diario.mirar(() => ({ que: 'pista_ofrecida', aceptada: false }));
	const nada = diario.mirar(() => undefined);
	expect(apuntes()).toEqual([]);
	dejar();
	dejar();
	nada();
	expect(apuntes()).toEqual([{ que: 'pista_ofrecida', aceptada: false }]);
});

test('si se contesta sin haberlo dejado, va delante de la respuesta', () => {
	const { diario, hacer, reto } = abierto();
	const dejar = mirarLamina(diario, lamina([1, 2]), 'reto');
	hacer({ tipo: 'NoLoSe', reto: reto() });
	dejar();
	const orden = diario.sesion.entradas.map((e) => (e.que === 'accion' ? e.accion.tipo : e.que));
	expect(orden).toEqual(['inicio', 'EmpezarCaja', 'lamina', 'NoLoSe']);
});

test('al cerrar la partida se apunta lo que se estaba mirando, y después nada más', async () => {
	const { diario, apuntes } = abierto();
	const dejar = mirarLamina(diario, lamina([1]), 'cuaderno');
	const { sesion } = diario;
	await diario.cerrar();
	expect(apuntes()).toMatchObject([{ que: 'lamina', origen: 'cuaderno' }]);
	const cuantas = sesion.entradas.length;
	dejar();
	diario.apuntar({ que: 'error', error: 'P28-2', pantalla: 'P06' });
	expect(diario.sesion.entradas).toHaveLength(cuantas);
});

// -------------------------------------------------------------------------------------------------
// Las láminas y el plan del Jefe
// -------------------------------------------------------------------------------------------------

test('de una lámina se apuntan los pasos vistos, si se llegó al final y cuánto se miró', () => {
	const { diario, apuntes, reloj, pasan } = abierto();
	const vistos = new Set([1]);
	const mirada = { guion: 'G05-mover-string', pasos: 3, vistos };
	const dejar = mirarLamina(diario, mirada, 'plan', undefined, reloj);
	pasan(4200);
	vistos.add(2).add(3);
	dejar();
	mirarLamina(diario, lamina([1, 2]), 'cuaderno', () => true, reloj)();
	expect(apuntes()).toEqual([
		{
			que: 'lamina',
			guion: 'G05-mover-string',
			origen: 'plan',
			pasos_vistos: 3,
			pasos_total: 3,
			hasta_el_final: true,
			tiempo_ms: 4200
		},
		expect.objectContaining({ hasta_el_final: false, de_la_llave: true })
	]);
});

test('una lámina abierta dos veces en el mismo resultado se cuenta entera; si son varias, la última', () => {
	expect(loVisto([])).toBeUndefined();
	const otra = lamina([1], 'G05-otra', 4);
	const visto = loVisto([lamina([1, 2]), otra, lamina([2, 5])])!;
	expect(visto).toMatchObject({ guion: 'G05-mover-string', pasos: 9 });
	expect([...visto.vistos]).toEqual([1, 2, 5]);
	expect(loVisto([lamina([1, 2]), otra])).toEqual(otra);
});

test('del plan se apuntan las páginas y lo que se acierta a la primera, con las dos del final aparte', () => {
	const { diario, apuntes, reloj, pasan } = abierto();
	const plan = {
		pantallas: [
			{ bloques: [{ tipo: 'Texto' }, { tipo: 'Lamina' }] },
			{ bloques: [{ tipo: 'Pregunta' }, { tipo: 'Texto' }, { tipo: 'Pregunta' }] }
		],
		sin_chuleta: ['R05.8', 'R05.9']
	};
	const lectura = new LecturaDelPlan(diario, '5', plan, reloj);
	for (const pagina of [1, 2, 1, 3]) lectura.pagina(pagina);
	lectura.contestada('R05.1', false);
	// Ya se ha visto la solución: repetirla bien no cuenta.
	lectura.contestada('R05.1', true);
	lectura.contestada('R05.2', true);
	lectura.contestada('R05.8', true);
	pasan(90_000);
	lectura.cerrar();
	const suyo = {
		que: 'plan',
		parada: '5',
		pantallas_vistas: 3,
		pantallas_total: 4,
		micro_acertadas: 1,
		micro_total: 2,
		sin_chuleta_acertadas: 1,
		saltado: false,
		tiempo_ms: 90_000
	};
	expect(apuntes()).toEqual([suyo]);

	const saltada = new LecturaDelPlan(diario, '5', plan, reloj);
	saltada.pagina(1);
	saltada.saltado = true;
	saltada.cerrar();
	expect(apuntes()[1]).toMatchObject({ pantallas_vistas: 1, micro_acertadas: 0, saltado: true });
});

// -------------------------------------------------------------------------------------------------
// La pista que se ofrece
// -------------------------------------------------------------------------------------------------

test('la pista ofrecida se acepta si se miran las pistas en esa rueda, aunque la pausa la quite antes', () => {
	const { diario, apuntes } = abierto();
	const oferta = new OfertaDePista();
	const mirar = (vez: number, ofrecida: boolean, conPistas = false) =>
		oferta.mirar(diario, vez, ofrecida, conPistas);
	// En la primera rueda no se ofrece nada: pedir las pistas no es aceptarla.
	mirar(1, false);
	mirar(1, false, true);
	expect(apuntes()).toEqual([]);
	// En la segunda se ofrece, se pone la pausa, vuelve a salir y se acepta. Es una sola oferta.
	mirar(2, true);
	mirar(2, false);
	mirar(2, true);
	mirar(2, false, true);
	mirar(2, false);
	expect(apuntes()).toEqual([{ que: 'pista_ofrecida', aceptada: true }]);
	// En la tercera se sigue sin ella, y en la cuarta se deja la caja.
	mirar(3, true);
	mirar(4, false);
	mirar(4, true);
	oferta.cerrar();
	oferta.cerrar();
	expect(apuntes().slice(1)).toEqual([
		{ que: 'pista_ofrecida', aceptada: false },
		{ que: 'pista_ofrecida', aceptada: false }
	]);
});

// -------------------------------------------------------------------------------------------------
// El taller
// -------------------------------------------------------------------------------------------------

const informe = (cambios: Partial<InformeDelTaller> & { parado?: boolean; superado?: boolean } = {}) => ({
	parado: false,
	superado: false,
	error: null,
	diagnosticos: [],
	pruebas: [],
	propias: [],
	atraco: null,
	...cambios
});

test('un reto del taller: cuántas veces se compila, qué códigos salen y cómo queda', () => {
	const { diario, apuntes, reloj, pasan } = abierto();
	const reto = new RetoDelTaller(diario, 'J05', 4, reloj);
	const pasa = { resultado: { tipo: 'Pasa', ms: 1 } } as const;
	const falla = { resultado: { tipo: 'Falla', obtenido: '1', esperado: '2' } } as const;
	reto.compilado(informe({ diagnosticos: [{ codigo: 'E0382' }, { codigo: null }, { codigo: 'E0382' }] }));
	reto.compilado(informe({ parado: true }));
	reto.compilado(informe({ diagnosticos: [{ codigo: 'unused_mut' }], pruebas: [pasa, falla, falla, pasa] }));
	pasan(60_000);
	reto.cerrar();
	expect(apuntes()).toEqual([
		{
			que: 'taller',
			reto: 'J05',
			compilaciones: 2,
			errores: ['E0382', 'unused_mut'],
			pruebas_pasan: 2,
			pruebas_total: 4,
			resultado: 'dejado',
			tiempo_ms: 60_000
		}
	]);

	// Abrirlo y dejarlo sin compilar también cuenta. Una vez resuelto, seguir probando no lo estropea.
	new RetoDelTaller(diario, 'J05', 4).cerrar();
	const otro = new RetoDelTaller(diario, 'J05', 2);
	otro.compilado(informe({ superado: true, pruebas: [pasa, pasa] }));
	otro.compilado(informe({ pruebas: [{ resultado: { tipo: 'SinMemoria' } }, falla] }));
	otro.cerrar();
	expect(apuntes().slice(1)).toMatchObject([
		{ compilaciones: 0, resultado: 'dejado', pruebas_pasan: 0, pruebas_total: 4 },
		{ compilaciones: 2, resultado: 'resuelto', pruebas_pasan: 2, pruebas_total: 2 }
	]);
});

test('los límites del taller salen de las pruebas, de lo ejecutado o de una compilación muy larga', () => {
	const larga = `${COMPILACION_LARGA} 60 segundos y se ha parado.`;
	const casos: [InformeDelTaller, string | undefined, string | undefined][] = [
		[informe(), undefined, undefined],
		[informe({ error: 'No se encuentra rustc.' }), undefined, undefined],
		[informe({ pruebas: [{ resultado: { tipo: 'Panico', mensaje: 'uy', linea: 1 } }] }), undefined, undefined],
		[informe({ error: larga }), 'limite_tiempo', 'P28-9'],
		[{ informe: { error: larga }, propias: [] }, 'limite_tiempo', 'P28-9'],
		[informe({ pruebas: [{ resultado: { tipo: 'SinTiempo', ms: 5000 } }] }), 'limite_tiempo', 'P28-10'],
		[{ ejecucion: { fin: { tipo: 'sin_tiempo' } } }, 'limite_tiempo', 'P28-10'],
		[{ ejecucion: { fin: { tipo: 'sin_memoria' } } }, 'limite_memoria', 'P28-11'],
		[informe({ atraco: { fin: { tipo: 'salida_demasiado_larga' } } }), 'limite_salida', 'P28-11'],
		[
			informe({ propias: [{ resultado: { tipo: 'Cortada', causa: { tipo: 'SinMemoria' } } }] }),
			'limite_memoria',
			'P28-11'
		]
	];
	for (const [suyo, limite, error] of casos) {
		expect([limiteDe(suyo), errorDelTaller(suyo)]).toEqual([limite, error]);
	}
	// La compilación larga solo se reconoce por cómo empieza su mensaje: si cambia allí, tiene que cambiar aquí.
	const compilar = new URL('../../../crates/taller/src/compilar.rs', import.meta.url);
	expect(readFileSync(compilar, 'utf8')).toContain(`"${COMPILACION_LARGA} {} segundos`);
});

// -------------------------------------------------------------------------------------------------
// Las pantallas
// -------------------------------------------------------------------------------------------------

test('cada pantalla del juego tiene su número, y una dirección que no existe es la de los errores', () => {
	const paginas = readdirSync(new URL('../../src/routes/', import.meta.url), {
		recursive: true,
		encoding: 'utf8'
	});
	const rutas = paginas
		.map((ruta) => `/${ruta.replaceAll('\\', '/')}`)
		.filter((ruta) => ruta.endsWith('/+page.svelte') && !ruta.startsWith('/dev/'))
		.map((ruta) => ruta.replace(/\/\+page\.svelte$/, '') || '/');
	expect(rutas.length).toBeGreaterThan(30);
	const sinNumero = rutas.filter((ruta) => !/^P(?!28)\d\d$/.test(pantallaDe(ruta)));
	expect(sinNumero).toEqual([]);

	expect(pantallaDe('/')).toBe('P01');
	expect(pantallaDe('/(juego)/distrito/[id]/plan')).toBe('P07');
	expect(pantallaDe('/(juego)/distrito/[id]/caja/[caja]/rueda/[n]')).toBe('P08');
	expect(pantallaDe('/(juego)/distrito/[id]/caja/[caja]/resumen')).toBe('P14');
	expect(pantallaDe('/(juego)/distrito/[id]/caja/[caja]/taller')).toBe('P25');
	expect(pantallaDe(null)).toBe('P28');
});
