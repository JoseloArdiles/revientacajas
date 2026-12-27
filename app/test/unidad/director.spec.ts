// La puesta en escena y el director (plan 4.15.4, 5.7 y 6.5.4), sin navegador: qué pasos salen de cada cosa
// que pasa, y que la cola no pierda ninguno. Lo que solo se ve en un navegador (las regiones que lee un lector
// de pantalla, la pestaña oculta) está en `e2e/director.spec.ts`.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import {
	SONIDO_POR_DEFECTO,
	type AjustesDeSonido
} from '../../src/lib/audio/ajustes-sonido.ts';
import type { MotorDeSonido } from '../../src/lib/audio/motor.ts';
import { SONIDOS } from '../../src/lib/audio/sonidos.ts';
import { Director, type OpcionesDelDirector, type Sonido } from '../../src/lib/director/director.ts';
import {
	type De,
	type LoQueHaPasado,
	momentoDe,
	type Paso,
	puesta
} from '../../src/lib/director/puesta.ts';
import {
	type Asunto,
	type ClaseCaja,
	type Evento,
	type Explicacion,
	initSync,
	Motor,
	type VistaInsignia,
	type VistaPartida
} from '../../src/lib/nucleo/generado/nucleo.js';
import { jugar } from '../../src/routes/dev/director/jugar.ts';

// El motor de verdad vale tal cual: si un día deja de encajar, esto no compila.
export type ElMotorEncaja = MotorDeSonido extends Sonido ? true : never;
export const elMotorEncaja: ElMotorEncaja = true;

// --- Lo que ha pasado ---------------------------------------------------------------------------------

/** La vista de verdad de la caja de ejemplo del núcleo, recién empezada. Las demás se sacan de esta. */
let deEjemplo: VistaPartida;

test.beforeAll(() => {
	const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);
	initSync({ module: readFileSync(wasm) });
	deEjemplo = empezar(new Motor(undefined, undefined, 7n));
});

function empezar(motor: Motor): VistaPartida {
	const { parada, id: caja } = motor.vista().cajas[0]!;
	return motor.despachar({ tipo: 'EmpezarCaja', parada, caja }, 600).vista;
}

interface Cambios {
	clase?: ClaseCaja;
	pilotos?: number;
	marcha?: 'normal' | 'baja';
	sin_alarma?: boolean;
	ronda?: Asunto;
	dificultad?: 'aprendiz' | 'oficial';
	abierta?: boolean;
}

function vista(cambios: Cambios = {}): VistaPartida {
	const v = structuredClone(deEjemplo);
	const enJuego = v.en_juego!;
	if (cambios.clase) enJuego.caja!.clase = cambios.clase;
	if (cambios.ronda) Object.assign(enJuego, { caja: null, ronda: cambios.ronda });
	if (cambios.abierta) enJuego.abierta = true;
	if (cambios.dificultad) v.ajustes.dificultad = cambios.dificultad;
	if (enJuego.cerradura.tipo === 'Ruedas') {
		enJuego.cerradura.pilotos = cambios.pilotos ?? 0;
		enJuego.cerradura.marcha = cambios.marcha ?? 'normal';
		enJuego.cerradura.sin_alarma = cambios.sin_alarma ?? false;
	}
	v.paradas = [
		{ ...v.paradas[0]!, parada: 5, nombre: 'El Puerto' },
		{ ...v.paradas[0]!, parada: 6, nombre: 'El Archivo Municipal' }
	];
	return v;
}

const insignia = (id: string, nombre: string, metal: VistaInsignia['metal']): VistaInsignia => ({
	id,
	categoria: 'habitos',
	metal,
	solo_escritorio: false,
	texto: { nombre, descripcion: '', ambiente: null, titulo: null },
	conseguida: 1,
	lugar: null,
	progreso: null
});
const ESTUCHE = [
	insignia('esta_vez_si', 'Esta vez sí', 'hierro'),
	insignia('un_dueno', 'Una llave, un dueño', 'laton')
];

function explicacion(veredicto: Explicacion['veredicto'], porque?: boolean): Evento {
	return {
		tipo: 'ExplicacionLista',
		reto: 'R05.01',
		explicacion: {
			veredicto,
			partes: [],
			conjunto: null,
			diferencias: [],
			soluciones: [],
			dictamen: null,
			avisos: [],
			explicacion: '',
			guion: null,
			porque: porque === undefined ? null : { bien: porque, comentario: null, razon_buena: '' }
		}
	};
}

const AVISO = { codigo: 'unused_variables', linea: 2, texto: 'warning: unused variable: `caja`' };
const RUEDA: Evento = { tipo: 'RuedaAlineada', rueda: 3, alineadas: 3, total: 5 };
const A_LA_BOLSA: Evento = { tipo: 'BotinALaBolsa', monedas: 15 };
const LLAVE: Evento = {
	tipo: 'LlaveCambia',
	concepto: 'C05.4',
	talla: 'tallada',
	dientes: 2,
	oxido: 'ninguno'
};
const OFICIO: Evento = { tipo: 'OficioSube', puntos: 10, motivo: 'rueda' };
const ACIERTO = [explicacion('Abierta'), RUEDA, A_LA_BOLSA, LLAVE, OFICIO];
const FALLO = [
	explicacion('Alarma'),
	{ tipo: 'PilotoEncendido', pilotos: 2 },
	LLAVE,
	{ tipo: 'RuedaEnEspera', rueda: 3, vuelve_tras: 5 }
] satisfies Evento[];
const ALARMA_GENERAL = [
	explicacion('Alarma'),
	{ tipo: 'PilotoEncendido', pilotos: 3 },
	{ tipo: 'AlarmaGeneral', bolsa_perdida: 20 }
] satisfies Evento[];
const CAJA_ABIERTA = [
	...ACIERTO,
	{ tipo: 'BotinCobrado', monedas: 62, prima: 6 },
	{ tipo: 'CajaAbierta', caja: '05-el-puerto/aduana' },
	{ tipo: 'OficioSube', puntos: 20, motivo: 'caja' },
	{ tipo: 'InsigniaConseguida', logro: 'esta_vez_si' }
] satisfies Evento[];
const DISTRITO_ABIERTO = [
	...ACIERTO,
	{ tipo: 'BotinCobrado', monedas: 150, prima: 0 },
	{ tipo: 'CajaDistritoAbierta', parada: 5 },
	{ tipo: 'OficioSube', puntos: 60, motivo: 'caja_del_distrito' },
	{ tipo: 'PestilloRetirado', parada: 5, dorado: false },
	{ tipo: 'ParadaAbierta', parada: 6 }
] satisfies Evento[];

const poner = (eventos: Evento[], opciones: Partial<LoQueHaPasado> = {}) =>
	puesta({
		eventos,
		antes: vista(),
		despues: vista(),
		movimiento: 'completo',
		sonido: SONIDO_POR_DEFECTO,
		insignias: () => ESTUCHE,
		...opciones
	});

const anuncios = (pasos: Paso[]) => pasos.flatMap((p) => p.anuncio ?? []);
const efectos = (pasos: Paso[]) => pasos.flatMap((p) => p.sonidos.map((s) => s.id));
const tipos = (pasos: Paso[]) => pasos.map((p) => p.evento.tipo);
const duraciones = (pasos: Paso[]) => pasos.map((p) => p.duracion);
const con = (cambios: Partial<AjustesDeSonido>) => ({ ...SONIDO_POR_DEFECTO, ...cambios });

test.describe('los anuncios de la tabla del plan (4.15.4)', () => {
	test('un acierto', () => {
		const pasos = poner(ACIERTO);
		expect(anuncios(pasos)).toEqual(['La rueda encaja. +15 monedas a la bolsa.']);
		expect(efectos(pasos)).toEqual(['rueda_alineada']);
		expect(tipos(pasos)).toEqual([
			'ExplicacionLista',
			'RuedaAlineada',
			'BotinALaBolsa',
			'LlaveCambia'
		]);
		expect(duraciones(pasos)).toEqual([200, 240, 600, 0]);
		expect(pasos[0]!.musica).toEqual({ fallo: false, leyendo: true });
		expect(pasos[1]!.musica).toEqual({ momento: { tipo: 'caja', alineadas: 3, total: 5 } });
	});

	test('un fallo', () => {
		const pasos = poner(FALLO);
		expect(anuncios(pasos)).toEqual(['Esta vez no. Ha saltado la alarma. Alarmas: 2 de 3.']);
		expect(efectos(pasos)).toEqual(['escribano_rechaza']);
		// Dos latidos de medio segundo, con la explicación ya delante.
		expect(duraciones(pasos).slice(0, 2)).toEqual([200, 1000]);
		expect(pasos[0]).toMatchObject({ urge: true, musica: { fallo: true, leyendo: true } });
	});

	test('si el programa se detuvo al ejecutar, después del timbre llega la inspectora', () => {
		const primero = explicacion('Alarma');
		if (primero.tipo !== 'ExplicacionLista') throw new Error('No es una explicación');
		primero.explicacion.dictamen = { tipo: 'Panico', linea: 4, mensaje: 'attempt to add with overflow', salida: '' };
		const [paso] = poner([primero]);
		expect(paso!.sonidos).toEqual([
			{ id: 'escribano_rechaza', cual: undefined, en: 0 },
			{ id: 'linterna', en: 450 }
		]);
	});

	test('un aviso del compilador suena al final, con el lápiz de su nota al margen', () => {
		const primero = explicacion('AbiertaConNota');
		if (primero.tipo !== 'ExplicacionLista') throw new Error('No es una explicación');
		primero.explicacion.avisos = [AVISO, AVISO];
		const [paso] = poner([primero]);
		expect(paso!.sonidos).toEqual([{ id: 'nota_margen', en: 1100 }]);
	});

	test('la alarma general late y se dice una sola vez', () => {
		const pasos = poner(ALARMA_GENERAL);
		expect(anuncios(pasos)).toEqual(['Esta vez no. Alarma general. La bolsa pierde 20 monedas.']);
		expect(duraciones(pasos)).toEqual([200, 0, 1500]);
		expect(efectos(pasos)).toEqual(['alarma_suave']);
		expect(efectos(poner(ALARMA_GENERAL, { despues: vista({ clase: 'Distrito' }) }))).toEqual([
			'alarma_general'
		]);
		const callada = con({ alarmaDistrito: 'solo_visual' });
		const deVer = poner(ALARMA_GENERAL, {
			despues: vista({ clase: 'Distrito' }),
			sonido: callada
		});
		expect(efectos(deVer)).toEqual([]);
		expect(anuncios(deVer)).toEqual(anuncios(pasos));
	});

	test('una caja abierta espera a la manivela, y su resultado se dice una vez', () => {
		const pasos = poner(CAJA_ABIERTA);
		expect(anuncios(pasos)).toEqual([
			'La rueda encaja. Todas las ruedas están alineadas. +15 monedas a la bolsa.',
			'Caja abierta. Botín: 68 monedas. Insignia conseguida: Esta vez sí.'
		]);
		const abre = pasos.findIndex((p) => p.espera);
		expect(tipos(pasos).slice(abre)).toEqual(['CajaAbierta', 'BotinCobrado', 'InsigniaConseguida']);
		expect(pasos.filter((p) => p.espera)).toHaveLength(1);
		expect(pasos[abre]).toMatchObject({
			duracion: 800,
			sonidos: [{ id: 'cerca_cae' }, { id: 'puerta_abre' }],
			musica: { momento: { tipo: 'apertura' }, leyendo: false }
		});

		const sinInsignia = CAJA_ABIERTA.filter((e) => e.tipo !== 'InsigniaConseguida');
		expect(anuncios(poner(sinInsignia))[1]).toBe('Caja abierta. Botín: 68 monedas.');
	});

	test('una caja del distrito', () => {
		const pasos = poner(DISTRITO_ABIERTO, { despues: vista({ clase: 'Distrito' }) });
		expect(anuncios(pasos)[1]).toBe('Caja del distrito abierta. Pestillo 5 retirado.');
		const abre = pasos.find((p) => p.espera)!;
		expect(abre.evento.tipo).toBe('CajaDistritoAbierta');
		expect(abre.duracion).toBe(2600);
		expect(abre.sonidos.map((s) => s.id)).toEqual([
			...['dial_trinquete', 'dial_trinquete', 'dial_trinquete', 'cerca_cae'],
			...['pestillo', 'pestillo', 'pestillo'],
			...['puerta_abre', 'luz_dentro', 'sello_conforme', 'monedas']
		]);
		// Todo suena dentro de la animación, y las monedas no suenan otra vez al contarlas.
		expect(abre.sonidos.every((s) => s.en < abre.duracion)).toBe(true);
		expect(abre.sonidos.find((s) => s.id === 'puerta_abre')).toMatchObject({ cual: 5 });
		expect(pasos.slice(pasos.indexOf(abre) + 1).flatMap((p) => p.sonidos)).toEqual([]);
	});

	test('el refuerzo de Reme y el rango nuevo', () => {
		const refuerzo: Evento = {
			tipo: 'RefuerzoOfrecido',
			concepto: 'C05.4',
			guion: 'G05-mover-string',
			ejemplo: { codigo: '', salida: '' },
			se_abre: true
		};
		expect(anuncios(poner([refuerzo]))).toEqual([
			'Reme te ofrece un refuerzo: lámina, ejemplo resuelto y un reto sin alarma.'
		]);
		expect(anuncios(poner([{ ...refuerzo, guion: null }]))).toEqual([
			'Reme te ofrece un refuerzo: ejemplo resuelto y un reto sin alarma.'
		]);
		expect(anuncios(poner([{ tipo: 'RangoNuevo', rango: 7 }]))).toEqual([
			'Nuevo rango: Oído de estetoscopio.'
		]);
	});
});

test.describe('los tres niveles de movimiento', () => {
	test('Reducidas: sin latidos, sin giros y con un solo «clac»', () => {
		const fallo = poner(ALARMA_GENERAL, { movimiento: 'reducido' });
		expect(duraciones(fallo)).toEqual([120, 0, 0]);
		const distrito = poner(DISTRITO_ABIERTO, { movimiento: 'reducido' });
		const abre = distrito.find((p) => p.espera)!;
		expect(abre.duracion).toBe(200);
		expect(abre.sonidos.map((s) => s.id)).toEqual(['cerca_cae']);
	});

	test('Mínimas: nada dura, un sonido por golpe y los mismos anuncios', () => {
		const completas = poner(CAJA_ABIERTA);
		const pasos = poner(CAJA_ABIERTA, { movimiento: 'ninguno' });
		expect(new Set(duraciones(pasos))).toEqual(new Set([0]));
		expect(efectos(pasos)).toEqual(['rueda_alineada', 'cerca_cae']);
		expect(tipos(pasos)).toEqual(tipos(completas));
		expect(anuncios(pasos)).toEqual(anuncios(completas));
		// Girar la manivela no es una animación: también se espera.
		expect(pasos.filter((p) => p.espera)).toHaveLength(1);
	});
});

test.describe('lo que se deduce', () => {
	const sinPiloto = [explicacion('Alarma'), LLAVE];
	const conTresPilotos = () => ({ antes: vista({ pilotos: 3 }) });

	test('fallar con los tres pilotos encendidos: late otra vez, con la campanilla suave', () => {
		const pasos = poner(sinPiloto, conTresPilotos());
		expect(tipos(pasos)).toEqual(['ExplicacionLista', 'PilotoEncendido', 'LlaveCambia']);
		expect(efectos(pasos)).toEqual(['alarma_suave']);
		expect(anuncios(pasos)).toEqual(['Esta vez no. Ha saltado la alarma. Alarmas: 3 de 3.']);
	});

	test('un fallo sin alarma no dice que haya saltado', () => {
		const baja = { antes: vista({ pilotos: 3, marcha: 'baja' }) };
		const conReme = { antes: vista({ pilotos: 3, sin_alarma: true }) };
		for (const opciones of [{}, baja, conReme]) {
			const pasos = poner(sinPiloto, opciones);
			expect(anuncios(pasos)).toEqual(['Esta vez no.']);
			expect(efectos(pasos)).toEqual(['escribano_rechaza']);
		}
		const silenciador: Evento = { tipo: 'SilenciadorGastado', quedan: 1 };
		expect(anuncios(poner([sinPiloto[0]!, silenciador], conTresPilotos()))).toEqual([
			'Esta vez no. El silenciador ha evitado la alarma.'
		]);
		expect(anuncios(poner([explicacion('Casi'), silenciador]))).toEqual([
			'Casi. El silenciador se ha gastado.'
		]);
		expect(anuncios(poner([explicacion('Abierta'), silenciador, RUEDA]))).toEqual([
			'La rueda encaja.'
		]);
	});

	test('la alarma general que no cuesta nada', () => {
		const gratis: Evento[] = [explicacion('Alarma'), { tipo: 'AlarmaGeneral', bolsa_perdida: 0 }];
		expect(anuncios(poner(gratis))).toEqual([
			'Esta vez no. Alarma general. La bolsa no pierde nada.'
		]);
		expect(anuncios(poner(gratis, { despues: vista({ dificultad: 'aprendiz' }) }))).toEqual([
			'Esta vez no. Alarma general. En Aprendiz no cuesta nada: es solo un aviso.'
		]);
	});

	test('los demás veredictos: ni suenan ni bajan la música', () => {
		const dice: [Evento[], string][] = [
			[[explicacion('Casi')], 'Casi.'],
			[[explicacion('NoLoSe')], 'Vamos a mirarlo.'],
			[[explicacion('Desconocida')], 'No tengo esa respuesta en mis planos.'],
			// En la ronda del sereno: la respuesta está bien, pero la rueda no se alinea.
			[[explicacion('Abierta')], 'Bien, pero fuera de tiempo.']
		];
		for (const [eventos, texto] of dice) {
			const pasos = poner(eventos);
			expect(anuncios(pasos)).toEqual([texto]);
			expect(efectos(pasos)).toEqual([]);
			expect(pasos[0]!.musica.fallo).toBe(false);
		}
		expect(anuncios(poner([explicacion('Abierta', false), RUEDA]))).toEqual([
			'La rueda encaja con dudas.'
		]);
		expect(anuncios(poner([explicacion('AbiertaConNota', true), RUEDA]))).toEqual([
			'La rueda encaja.'
		]);
	});

	test('la explicación va la primera, llegue donde llegue', () => {
		const pasos = poner([RUEDA, A_LA_BOLSA, explicacion('Abierta')]);
		expect(tipos(pasos)).toEqual(['ExplicacionLista', 'RuedaAlineada', 'BotinALaBolsa']);
		expect(pasos[0]!.anuncio).toBe('La rueda encaja. +15 monedas a la bolsa.');
		expect(tipos(poner([{ tipo: 'PreguntaPorque', reto: 'R05.01', razones: [] }]))).toEqual([
			'PreguntaPorque'
		]);
	});

	test('la taquilla se abre sin manivela: no hay nada que leer antes', () => {
		const pasos = poner([
			{
				tipo: 'CombinacionProbada',
				intento: { cifras: [4, 8, 2], pistas: ['EnSuSitio', 'EnSuSitio', 'EnSuSitio'] },
				quedan: 3
			},
			{ tipo: 'BotinCobrado', monedas: 20, prima: 0 },
			{ tipo: 'CajaAbierta', caja: '00-estacion-del-norte/taquilla' }
		]);
		expect(tipos(pasos)).toEqual(['CombinacionProbada', 'CajaAbierta', 'BotinCobrado']);
		expect(anuncios(pasos)).toEqual(['Caja abierta. Botín: 20 monedas.']);
		expect(pasos.some((p) => p.espera)).toBe(false);
	});

	test('la cámara del Banco se abre una sola vez, con todo su botín', () => {
		const pasos = poner([
			explicacion('Abierta'),
			RUEDA,
			{ tipo: 'BotinCobrado', monedas: 100, prima: 25 },
			{ tipo: 'CajaAbierta', caja: 'banco/camara' },
			{ tipo: 'BotinCobrado', monedas: 500, prima: 0 },
			{ tipo: 'CamaraAbierta' }
		]);
		expect(anuncios(pasos)[1]).toBe('Cámara del Banco Central abierta. Botín: 625 monedas.');
		expect(duraciones(pasos).filter((d) => d === 2600)).toHaveLength(1);
		const abre = pasos.find((p) => p.espera)!;
		expect(abre.sonidos.filter((s) => s.id === 'pestillo')).toHaveLength(15);
		expect(abre.sonidos.every((s) => s.en < abre.duracion)).toBe(true);
	});

	test('en el Banco no se abren cajas: se terminan fases', () => {
		const enElBanco = (clase: ClaseCaja) => {
			const v = vista({ clase });
			v.en_juego!.caja!.parada = 'banco';
			return { despues: v };
		};
		const fase = poner([RUEDA, { tipo: 'CajaAbierta', caja: 'x' }], enElBanco('Sala'));
		expect(anuncios(fase).at(-1)).toBe('Fase terminada.');
		const ultima = poner(
			[RUEDA, { tipo: 'CajaDistritoAbierta', parada: 'banco' }, { tipo: 'FinalSuperado' }],
			enElBanco('Distrito')
		);
		expect(anuncios(ultima).at(-1)).toBe('Última fase terminada. Reto final superado.');
	});

	test('las rondas: solo el golpe del día acaba abriendo una caja', () => {
		const eventos: Evento[] = [
			explicacion('Abierta'),
			RUEDA,
			{ tipo: 'BotinCobrado', monedas: 12, prima: 0 },
			{ tipo: 'RondaTerminada', aciertos: 4, total: 5 },
			{ tipo: 'SelloPegado', sello: 12 },
			{ tipo: 'BotinCobrado', monedas: 30, prima: 0 }
		];
		const golpe = poner(eventos, { despues: vista({ ronda: { tipo: 'GolpeDelDia' } }) });
		expect(anuncios(golpe)).toEqual([
			'La rueda encaja. Todas las ruedas están alineadas. +12 monedas.',
			'Golpe del día terminado. A la primera: 4 de 5. Sello 12 de 40. Botín: 30 monedas.'
		]);
		expect(golpe.find((p) => p.espera)).toMatchObject({ duracion: 800 });

		const repaso = vista({ ronda: { tipo: 'Repaso', filtro: { tipo: 'Todo' } } });
		const deRepaso = eventos.filter((e) => e.tipo !== 'SelloPegado');
		expect(anuncios(poner(deRepaso, { despues: repaso }))).toEqual([
			'La rueda encaja. +12 monedas. Trabajito terminado. A la primera: 4 de 5. +30 monedas.'
		]);
	});

	test('varias insignias a la vez: se anuncian juntas y suena la primera, según su metal', () => {
		const pasos = poner([
			{ tipo: 'InsigniaConseguida', logro: 'un_dueno' },
			{ tipo: 'InsigniaConseguida', logro: 'esta_vez_si' }
		]);
		expect(anuncios(pasos)).toEqual([
			'Insignias conseguidas: Una llave, un dueño y Esta vez sí.'
		]);
		expect(pasos.flatMap((p) => p.sonidos)).toEqual([{ id: 'insignia', cual: 1, en: 0 }]);
	});

	test('cada clase de caja tiene su puerta y cada metal su insignia, en la tabla de sonidos', () => {
		const clases: ClaseCaja[] = ['Taquilla', 'Hucha', 'CajaFuerte', 'CajaBlindada', 'Sala', 'Distrito'];
		const metales = ['hierro', 'laton', 'plata', 'pan_de_oro'] as const;
		const cuales = (pasos: Paso[], id: string) =>
			pasos.flatMap((p) => p.sonidos.filter((s) => s.id === id).map((s) => s.cual));
		const todas = (cuantas: number) => Array.from({ length: cuantas }, (_, i) => i);

		const caja: Evento = { tipo: 'CajaAbierta', caja: 'x' };
		const puertas = clases.flatMap((clase) =>
			cuales(poner([caja], { despues: vista({ clase }) }), 'puerta_abre')
		);
		expect(puertas).toEqual(todas(SONIDOS.puerta_abre.variaciones));

		const suenan = metales.flatMap((metal) =>
			cuales(
				poner([{ tipo: 'InsigniaConseguida', logro: metal }], {
					insignias: () => [insignia(metal, metal, metal)]
				}),
				'insignia'
			)
		);
		expect(suenan).toEqual(todas(SONIDOS.insignia.variaciones));
	});

	test('por dónde va la música, según la vista', () => {
		expect(momentoDe(vista())).toEqual({ tipo: 'caja', alineadas: 0, total: 2 });
		expect(momentoDe(vista({ abierta: true }))).toEqual({ tipo: 'plano' });
		expect(momentoDe({ ...vista(), en_juego: null })).toEqual({ tipo: 'plano' });
	});
});

// Uno de cada tipo, solo, y lo que se anuncia. Si el núcleo añade un evento, aquí también falta.
const DE_CADA: { [T in Evento['tipo']]: [De<T>, string | null] } = {
	ExplicacionLista: [explicacion('Casi') as De<'ExplicacionLista'>, 'Casi.'],
	PreguntaPorque: [
		{ tipo: 'PreguntaPorque', reto: 'R05.01', razones: [] },
		'Conforme. Dígame por qué.'
	],
	RuedaAlineada: [RUEDA as De<'RuedaAlineada'>, null],
	PilotoEncendido: [
		{ tipo: 'PilotoEncendido', pilotos: 1 },
		'Ha saltado la alarma. Alarmas: 1 de 3.'
	],
	SilenciadorGastado: [{ tipo: 'SilenciadorGastado', quedan: 0 }, null],
	AlarmaGeneral: [
		{ tipo: 'AlarmaGeneral', bolsa_perdida: 1 },
		'Alarma general. La bolsa pierde 1 moneda.'
	],
	RuedaEnEspera: [{ tipo: 'RuedaEnEspera', rueda: 1, vuelve_tras: 3 }, null],
	BotinALaBolsa: [A_LA_BOLSA as De<'BotinALaBolsa'>, '+15 monedas a la bolsa.'],
	BotinCobrado: [{ tipo: 'BotinCobrado', monedas: 8, prima: 0 }, '+8 monedas.'],
	PistaAbierta: [
		{
			tipo: 'PistaAbierta',
			pista: {
				nivel: 1,
				texto: '¿Qué hace falta antes de `while`?',
				lineas: [],
				guion: null,
				paso_guion: null,
				ejemplo: null
			},
			gratis: false
		},
		'Estetoscopio: ¿Qué hace falta antes de while?'
	],
	TanteoDetectado: [{ tipo: 'TanteoDetectado' }, 'Reme: «Para un momento.»'],
	RuedaMasGuiada: [{ tipo: 'RuedaMasGuiada' }, 'La rueda volverá más guiada.'],
	RefuerzoOfrecido: [
		{ tipo: 'RefuerzoOfrecido', concepto: 'C05.4', guion: null, ejemplo: null, se_abre: false },
		'Reme te ofrece un refuerzo: un reto sin alarma.'
	],
	IdeaAnotada: [
		{ tipo: 'IdeaAnotada', malentendido: 'copia', texto: 'Un String se copia' },
		'Una idea a revisar, anotada en el Cuaderno.'
	],
	IdeaCorregida: [
		{ tipo: 'IdeaCorregida', malentendido: 'copia' },
		'Una idea a revisar, resuelta.'
	],
	LlaveCambia: [LLAVE as De<'LlaveCambia'>, null],
	AjusteCerraduras: [{ tipo: 'AjusteCerraduras', parada: 5, zona: 'mas_guiadas' }, null],
	CajaAbierta: [{ tipo: 'CajaAbierta', caja: 'x' }, 'Caja abierta.'],
	CajaDistritoAbierta: [
		{ tipo: 'CajaDistritoAbierta', parada: 5 },
		'Caja del distrito abierta.'
	],
	PestilloRetirado: [
		{ tipo: 'PestilloRetirado', parada: 5, dorado: true },
		'Pestillo 5 retirado, con todas sus llaves pulidas.'
	],
	PestilloDorado: [{ tipo: 'PestilloDorado', parada: 5 }, 'Pestillo 5 dorado.'],
	ParadaAbierta: [{ tipo: 'ParadaAbierta', parada: 6 }, 'Se abre: El Archivo Municipal.'],
	CamaraAbierta: [{ tipo: 'CamaraAbierta' }, 'Cámara del Banco Central abierta.'],
	FinalSuperado: [{ tipo: 'FinalSuperado' }, 'Reto final superado.'],
	RondaTerminada: [
		{ tipo: 'RondaTerminada', aciertos: 4, total: 5 },
		'Ronda terminada. A la primera: 4 de 5.'
	],
	AccesoAprobado: [{ tipo: 'AccesoAprobado', parada: 6 }, 'Parada convalidada.'],
	SelloPegado: [{ tipo: 'SelloPegado', sello: 12 }, 'Sello 12 de 40.'],
	RubricaLista: [
		{ tipo: 'RubricaLista', rubrica: { notas: [], orfebre: false } },
		'La rúbrica de tu proyecto está lista.'
	],
	CombinacionProbada: [
		{
			tipo: 'CombinacionProbada',
			intento: { cifras: [4, 8, 2], pistas: ['EnSuSitio', 'EnOtroSitio', 'NoEsta'] },
			quedan: 1
		},
		'4 8 2: el 4, en su sitio; el 8, en otro sitio; el 2 no está. Queda 1 intento.'
	],
	CombinacionRechazada: [
		{ tipo: 'CombinacionRechazada', motivo: 'No has escrito nada.' },
		'No has escrito nada.'
	],
	AlarmaClasica: [
		{ tipo: 'AlarmaClasica', combinacion: [4, 8, 2] },
		'Se acabaron los intentos. La combinación era 4 8 2.'
	],
	NocheClasicaTerminada: [
		{ tipo: 'NocheClasicaTerminada', monedas: 1200, rango: 4, detenido: false },
		'Se acabó la noche. Monedas de la máquina: 1200. Rango: Leyenda del hampa.'
	],
	OficioSube: [OFICIO as De<'OficioSube'>, null],
	RangoNuevo: [{ tipo: 'RangoNuevo', rango: 2 }, 'Nuevo rango: Carné de la banda.'],
	InsigniaConseguida: [
		{ tipo: 'InsigniaConseguida', logro: 'no_esta' },
		'Insignia conseguida.'
	]
};

test('todos los eventos están tratados', () => {
	for (const [tipo, [evento, anuncio]] of Object.entries(DE_CADA)) {
		for (const movimiento of ['completo', 'reducido', 'ninguno'] as const) {
			const pasos = poner([evento], { movimiento });
			expect(anuncios(pasos), tipo).toEqual(anuncio === null ? [] : [anuncio]);
			// Lo único que no se enseña en el momento.
			const seVe = tipo !== 'OficioSube' && tipo !== 'AjusteCerraduras';
			expect(pasos, tipo).toHaveLength(seVe ? 1 : 0);
		}
	}
});

// --- El director ---------------------------------------------------------------------------------------

/** Un reloj que solo corre cuando se le dice. */
class RelojDeMentira {
	ahora = 0;
	private citas = new Map<number, { cuando: number; hacer: () => void }>();
	private ultima = 0;

	poner(hacer: () => void, ms: number): number {
		this.citas.set(++this.ultima, { cuando: this.ahora + ms, hacer });
		return this.ultima;
	}
	quitar(id: unknown): void {
		this.citas.delete(id as number);
	}
	/** Deja pasar el tiempo, y hace lo que toque en su momento. */
	correr(ms: number): void {
		const hasta = this.ahora + ms;
		for (;;) {
			const [cita] = [...this.citas].sort(([, a], [, b]) => a.cuando - b.cuando);
			if (!cita || cita[1].cuando > hasta) break;
			this.citas.delete(cita[0]);
			this.ahora = cita[1].cuando;
			cita[1].hacer();
		}
		this.ahora = hasta;
	}
	get pendientes(): number {
		return this.citas.size;
	}
}

/** Una pestaña que se puede esconder. */
class Pestana extends EventTarget {
	visibilityState: DocumentVisibilityState = 'visible';
	esconder(si: boolean) {
		this.visibilityState = si ? 'hidden' : 'visible';
		this.dispatchEvent(new Event('visibilitychange'));
	}
}

/** Un director que lo apunta todo, con su instante delante. */
function montar(opciones: Partial<OpcionesDelDirector> = {}) {
	const reloj = new RelojDeMentira();
	const pestana = new Pestana();
	const apuntes: string[] = [];
	const dichos: string[] = [];
	const apuntar = (que: string) => apuntes.push(`${reloj.ahora} ${que}`);
	const sonido: Sonido = {
		tocar: (id) => apuntar(`suena ${id}`),
		momento: ({ tipo }) => apuntar(`música: ${tipo}`),
		fallo: () => apuntar('música: fallo'),
		leyendo: (si) => apuntar(`música: ${si ? 'se aparta' : 'vuelve'}`)
	};
	const director = new Director({
		anunciador: { decir: (texto) => dichos.push(texto) },
		alPaso: (paso) => apuntar(paso.evento.tipo),
		alSaltar: () => apuntar('saltar'),
		alEsperar: () => apuntar('esperar'),
		alAcabar: () => apuntar('acabar'),
		sonido,
		reloj,
		documento: pestana as unknown as OpcionesDelDirector['documento'],
		...opciones
	});
	/** Los pasos que han llegado a la pantalla. */
	const vistos = () => apuntes.map((a) => a.split(' ')[1]!).filter((a) => /^[A-Z]/.test(a));
	return { director, reloj, pestana, apuntes, dichos, sonido, vistos };
}

test.describe('la cola', () => {
	test('cada paso a su tiempo, y avisa al acabar', () => {
		const { director, reloj, apuntes, dichos } = montar();
		director.encolar(poner(FALLO));
		// La explicación y su anuncio, ya: sin esperar a nada.
		expect(dichos).toEqual(['Esta vez no. Ha saltado la alarma. Alarmas: 2 de 3.']);
		reloj.correr(5000);
		expect(apuntes).toEqual([
			'0 música: fallo',
			'0 música: se aparta',
			'0 ExplicacionLista',
			'200 PilotoEncendido',
			'200 suena escribano_rechaza',
			'1200 LlaveCambia',
			'1200 RuedaEnEspera',
			'1200 acabar'
		]);
	});

	test('la caja no se abre hasta que se gira la manivela, y entonces suena a su hora', () => {
		const { director, reloj, apuntes, dichos } = montar();
		director.encolar(poner(CAJA_ABIERTA));
		reloj.correr(60_000);
		expect(apuntes.at(-1)).toBe('1040 esperar');
		expect(dichos).toHaveLength(1);

		apuntes.length = 0;
		director.girarLaManivela();
		expect(dichos[1]).toBe('Caja abierta. Botín: 68 monedas. Insignia conseguida: Esta vez sí.');
		reloj.correr(5000);
		expect(apuntes).toEqual([
			'60000 música: apertura',
			'60000 música: vuelve',
			'60000 CajaAbierta',
			'60250 suena cerca_cae',
			'60400 suena puerta_abre',
			'60800 BotinCobrado',
			'60800 suena monedas',
			'61400 InsigniaConseguida',
			'61400 suena insignia',
			'61960 acabar'
		]);
		director.girarLaManivela(); // ya no hay nada que girar
		expect(apuntes.at(-1)).toBe('61960 acabar');
	});

	test('saltar lleva al final sin perder ni un paso ni un anuncio', () => {
		const { director, reloj, apuntes, dichos, vistos } = montar();
		const pasos = poner(CAJA_ABIERTA);
		director.encolar(pasos);
		reloj.correr(100);
		director.saltar();
		// Se para en la manivela: saltar una animación no abre la caja.
		expect(apuntes.at(-1)).toBe('100 esperar');
		director.saltar();
		expect(apuntes.at(-1)).toBe('100 esperar');

		director.girarLaManivela();
		reloj.correr(100);
		director.saltar();
		// Se callan los adornos, menos el «clac», que es el que trae el remate de la música.
		expect(apuntes.slice(-5)).toEqual([
			'200 saltar',
			'200 suena cerca_cae',
			'200 BotinCobrado',
			'200 InsigniaConseguida',
			'200 acabar'
		]);
		expect(vistos()).toEqual(tipos(pasos));
		expect(dichos).toEqual(anuncios(pasos));
		expect(reloj.pendientes).toBe(0);
		director.saltar(); // sin nada en marcha no hace nada
		expect(apuntes.at(-1)).toBe('200 acabar');
	});

	test('se puede saltar desde el propio aviso de un paso', () => {
		const saltados: string[] = [];
		const { director, reloj, dichos } = montar({
			alPaso: ({ evento, duracion }) => {
				saltados.push(`${evento.tipo} ${duracion}`);
				if (evento.tipo === 'RuedaAlineada') director.saltar();
			}
		});
		director.encolar(poner(ACIERTO));
		reloj.correr(200);
		expect(saltados).toEqual([
			'ExplicacionLista 200',
			'RuedaAlineada 240',
			'BotinALaBolsa 0',
			'LlaveCambia 0'
		]);
		expect(reloj.pendientes).toBe(0);
		expect(dichos).toHaveLength(1);
	});

	test('lo nuevo espera su turno, sin mezclarse', () => {
		const { director, reloj, apuntes, vistos } = montar();
		const insignias: Evento[] = [
			{ tipo: 'InsigniaConseguida', logro: 'un_dueno' },
			{ tipo: 'RangoNuevo', rango: 2 }
		];
		director.encolar(poner(insignias));
		reloj.correr(100);
		director.encolar(poner([{ tipo: 'SelloPegado', sello: 3 }]));
		reloj.correr(5000);
		expect(vistos()).toEqual(['InsigniaConseguida', 'RangoNuevo', 'SelloPegado']);
		expect(apuntes.filter((a) => a.endsWith('acabar'))).toEqual(['760 acabar']);
		director.encolar([]);
		expect(apuntes.at(-1)).toBe('5100 acabar');
	});

	test('una explicación nueva no espera a los adornos de antes, ni los pierde', () => {
		const { director, reloj, apuntes, dichos, vistos } = montar();
		const antes = poner(CAJA_ABIERTA);
		director.encolar(antes); // se queda sin girar la manivela
		reloj.correr(300);
		director.encolar(poner(FALLO));
		expect(apuntes.at(-1)).toBe('300 ExplicacionLista');
		expect(vistos()).toEqual([...tipos(antes), 'ExplicacionLista']);
		expect(dichos).toEqual([...anuncios(antes), ...anuncios(poner(FALLO))]);
		// Nadie ha visto abrirse la caja: la música no se queda esperando un «clac» que no llega.
		expect(apuntes.join()).not.toContain('apertura');
	});

	test('con la pestaña oculta no se queda esperando', () => {
		const { director, reloj, pestana, apuntes, vistos } = montar();
		director.encolar(poner(FALLO));
		reloj.correr(300);
		pestana.esconder(true);
		expect(apuntes.slice(-4)).toEqual([
			'300 saltar',
			'300 LlaveCambia',
			'300 RuedaEnEspera',
			'300 acabar'
		]);
		director.encolar(poner(ACIERTO));
		expect(apuntes.at(-1)).toBe('300 acabar');
		expect(vistos().slice(-4)).toEqual(tipos(poner(ACIERTO)));
		expect(reloj.pendientes).toBe(0);

		pestana.esconder(false);
		director.encolar(poner(ACIERTO));
		expect(reloj.pendientes).toBe(1);
		director.cerrar();
		expect(reloj.pendientes).toBe(0);
	});

	test('sin sonido todo funciona igual, y si llega tarde se pone al día', () => {
		const con = montar();
		const sin = montar({ sonido: undefined });
		for (const { director, reloj } of [con, sin]) {
			director.cambiarDeSitio(momentoDe(vista()));
			director.encolar(poner(FALLO));
			reloj.correr(5000);
		}
		expect(sin.dichos).toEqual(con.dichos);
		expect(sin.apuntes).toEqual(con.apuntes.filter((a) => !/suena|música/.test(a)));

		sin.apuntes.length = 0;
		sin.director.conectarSonido(sin.sonido);
		expect(sin.apuntes).toEqual(['5000 música: caja', '5000 música: se aparta']);
		sin.director.cerrarExplicacion();
		sin.director.cambiarDeSitio({ tipo: 'plano' });
		expect(sin.apuntes.slice(2)).toEqual(['5000 música: vuelve', '5000 música: plano']);
	});
});

// La caja de ejemplo del núcleo, de principio a fin y con todo de verdad menos el reloj.
test('una caja entera, desde el núcleo', () => {
	const motor = new Motor(undefined, undefined, 7n);
	let antes = empezar(motor);
	const { director, reloj, dichos, apuntes, vistos } = montar();
	director.cambiarDeSitio(momentoDe(antes));

	for (let i = 0; i < 20 && !antes.en_juego!.abierta; i++) {
		const { eventos, vista: despues } = jugar(motor, antes, i === 0 ? 'mal' : 'bien', 600);
		const pasos = puesta({
			eventos,
			antes,
			despues,
			movimiento: 'completo',
			sonido: SONIDO_POR_DEFECTO
		});
		apuntes.length = 0;
		director.encolar(pasos);
		reloj.correr(10_000);
		director.girarLaManivela();
		reloj.correr(10_000);
		expect(vistos()).toEqual(tipos(pasos));
		expect(apuntes.at(-1)).toMatch(/acabar$/);
		director.cerrarExplicacion();
		antes = despues;
	}
	expect(antes.en_juego!.abierta).toBe(true);
	expect(dichos[0]).toBe('Esta vez no. Ha saltado la alarma. Alarmas: 1 de 3.');
	expect(dichos.at(-1)).toMatch(/^Caja abierta\. Botín: \d+ monedas\./);
	expect(dichos.some((d) => /^La rueda encaja\. \+\d+ monedas a la bolsa\.$/.test(d))).toBe(true);
});
