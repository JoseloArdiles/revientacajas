// Las decisiones del sonido (plan 5.13 y 3.12.6): qué suena, a qué volumen y qué se escribe en la banda de
// subtítulos. Funciones puras: ni abren navegador ni hacen falta altavoces. Lo que toca Web Audio se prueba
// en `e2e/sonido.spec.ts`.

import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import {
	SONIDO_POR_DEFECTO,
	sonidoDesdeBloque,
	sonidoEnBloque,
	type AjustesDeSonido
} from '../../src/lib/audio/ajustes-sonido.ts';
import { efectoDeAlarma } from '../../src/lib/audio/alarmas.ts';
import { coser } from '../../src/lib/audio/bucle.ts';
import { MANIFIESTO } from '../../src/lib/audio/manifiesto.ts';
import {
	decibelios,
	enPausa,
	ganancia,
	mezclar,
	type Escucha
} from '../../src/lib/audio/mezcla.ts';
import { MotorDeSonido } from '../../src/lib/audio/motor.ts';
import {
	capasDe,
	DURA_EL_FALLO,
	duracionDelBucle,
	duracionDelCompas,
	porCapas,
	siguienteCompas,
	type Fallo,
	type Momento
} from '../../src/lib/audio/musica.ts';
import {
	comoSeLee,
	escribir,
	escribirEfecto,
	proximaQueSeQuita,
	vigentes,
	type Linea
} from '../../src/lib/audio/subtitulos.ts';
import { SONIDOS } from '../../src/lib/audio/sonidos.ts';
import { deVezEnCuando, Sorteo } from '../../src/lib/audio/sueltos.ts';
import { EFECTOS, type Suelto, type TablaDeSonidos, type Trozo } from '../../src/lib/audio/tipos.ts';
import { cambioDeTono, elegirVariacion, Variador } from '../../src/lib/audio/variaciones.ts';
import { esUnViaje, lugarDe, seLee, seMueveElDial } from '../../src/lib/estado/sonido-interfaz.ts';

const con = (cambios: Partial<AjustesDeSonido>): AjustesDeSonido => ({
	...SONIDO_POR_DEFECTO,
	...cambios
});

/** La tabla del juego. Solo cambia la luz, con dos grabaciones, para ver que se turnan sin cambiar de tono. */
const TABLA: TablaDeSonidos = {
	...SONIDOS,
	luz_dentro: { ...SONIDOS.luz_dentro, variaciones: 2 }
};

/** Un azar que da estos números, uno detrás de otro, y vuelve a empezar. */
function azarCon(...numeros: number[]) {
	let i = 0;
	return () => numeros[i++ % numeros.length]!;
}

/** El último número que puede dar `Math.random`. */
const CASI_UNO = 1 - Number.EPSILON;

test.describe('los ajustes de Sonido', () => {
	test('sin nada guardado, los de por defecto del canon', () => {
		expect(sonidoDesdeBloque({})).toEqual({
			general: 80,
			musica: 60,
			ambiente: 50,
			efectos: 80,
			interfaz: 60,
			voces: 70,
			subtitulos: true,
			subtitulosTamano: 'normal',
			musicaCapas: true,
			bajarAlLeer: true,
			mono: false,
			calma: false,
			sinFoco: true,
			alarmaDistrito: 'timbre'
		});
	});

	test('lo guardado se lee con las claves del plan', () => {
		const sonido = {
			general: 0,
			musica: 100,
			ambiente: 10,
			efectos: 20,
			interfaz: 30,
			voces: 40,
			subtitulos: false,
			subtitulos_tamano: 'grande',
			musica_capas: false,
			bajar_al_leer: false,
			mono: true,
			calma: true,
			sin_foco: false,
			alarma_distrito: 'solo_visual'
		};
		const ajustes = sonidoDesdeBloque({ sonido });
		expect(ajustes).toEqual({
			general: 0,
			musica: 100,
			ambiente: 10,
			efectos: 20,
			interfaz: 30,
			voces: 40,
			subtitulos: false,
			subtitulosTamano: 'grande',
			musicaCapas: false,
			bajarAlLeer: false,
			mono: true,
			calma: true,
			sinFoco: false,
			alarmaDistrito: 'solo_visual'
		});
		expect(sonidoEnBloque({}, ajustes)).toEqual({ sonido });
	});

	test('un valor que no se entiende vale el de por defecto y no estropea los demás', () => {
		const sonido = {
			general: 130,
			musica: -1,
			ambiente: '50',
			efectos: null,
			interfaz: 25,
			subtitulos: 'no',
			subtitulos_tamano: 'enorme',
			calma: 1,
			alarma_distrito: 'sirena'
		};
		expect(sonidoDesdeBloque({ sonido })).toEqual(con({ interfaz: 25 }));
	});

	test('una sección dañada no hace fallar nada', () => {
		for (const sonido of [null, 'roto', 7, []]) {
			const bloque = { sonido } as unknown as Parameters<typeof sonidoDesdeBloque>[0];
			expect(sonidoDesdeBloque(bloque)).toEqual(SONIDO_POR_DEFECTO);
		}
	});

	test('al guardar se conserva lo que no es nuestro', () => {
		const antes = { aspecto: { modo_color: 'dia' }, sonido: { general: 10, del_futuro: 1 } };
		const despues = sonidoEnBloque(antes, SONIDO_POR_DEFECTO);
		expect(despues.aspecto).toEqual({ modo_color: 'dia' });
		expect(despues.sonido).toMatchObject({ general: 80, del_futuro: 1 });
		expect(antes.sonido.general).toBe(10);
	});
});

test.describe('la mezcla', () => {
	const jugando: Escucha = { silenciado: false, delante: true, leyendo: false };
	const enDb = (antes: number, despues: number) => 20 * Math.log10(despues / antes);

	test('el regulador va del silencio al volumen entero, y a la mitad baja unos 12 dB', () => {
		expect(ganancia(0)).toBe(0);
		expect(ganancia(100)).toBe(1);
		expect(enDb(1, ganancia(50))).toBeCloseTo(-12, 1);
		for (let v = 1; v <= 100; v++) expect(ganancia(v)).toBeGreaterThan(ganancia(v - 1));
		expect(ganancia(-5)).toBe(0);
		expect(ganancia(250)).toBe(1);
	});

	test('cada bus lleva su volumen, y el general va aparte', () => {
		const ajustes = con({ general: 100, musica: 50, ambiente: 0, efectos: 100, interfaz: 10 });
		expect(mezclar(ajustes, jugando)).toEqual({
			general: 1,
			musica: ganancia(50),
			ambiente: 0,
			efectos: 1,
			interfaz: ganancia(10)
		});
	});

	test('al leer, la música baja 8 dB y lo demás se queda igual', () => {
		const antes = mezclar(SONIDO_POR_DEFECTO, jugando);
		const leyendo = mezclar(SONIDO_POR_DEFECTO, { ...jugando, leyendo: true });
		expect(enDb(antes.musica, leyendo.musica)).toBeCloseTo(-8, 6);
		expect({ ...leyendo, musica: antes.musica }).toEqual(antes);
		expect(decibelios(-20)).toBeCloseTo(0.1, 10);
	});

	test('«Bajar la música al leer» se puede apagar', () => {
		const ajustes = con({ bajarAlLeer: false });
		expect(mezclar(ajustes, { ...jugando, leyendo: true })).toEqual(mezclar(ajustes, jugando));
	});

	test('silenciar calla el general y deja los demás como estaban, para devolverlo', () => {
		const mudo = mezclar(SONIDO_POR_DEFECTO, { ...jugando, silenciado: true });
		expect(mudo).toEqual({ ...mezclar(SONIDO_POR_DEFECTO, jugando), general: 0 });
	});

	test('al cambiar de ventana se calla y se suspende, salvo que se diga que no', () => {
		const detras = { ...jugando, delante: false };
		expect(enPausa(SONIDO_POR_DEFECTO, jugando)).toBe(false);
		expect(enPausa(SONIDO_POR_DEFECTO, detras)).toBe(true);
		expect(mezclar(SONIDO_POR_DEFECTO, detras).general).toBe(0);

		const sigue = con({ sinFoco: false });
		expect(enPausa(sigue, detras)).toBe(false);
		expect(mezclar(sigue, detras)).toEqual(mezclar(sigue, jugando));
	});

	test('el Modo calma no baja ningún volumen: cambia qué suena', () => {
		expect(mezclar(con({ calma: true }), jugando)).toEqual(mezclar(con({}), jugando));
	});
});

test('la tabla del juego tiene los 24 efectos del plan, en su orden, y la lija', () => {
	expect(EFECTOS).toHaveLength(25);
	expect(EFECTOS.at(-1)).toBe('lija');
	expect(Object.keys(SONIDOS)).toEqual([...EFECTOS]);
	// Baja con la música y no sale en los subtítulos.
	expect(SONIDOS.luz_dentro).toEqual({ bus: 'musica', variaciones: 1, afinado: true });
});

test.describe('las variaciones', () => {
	test('nunca se repite la anterior y salen todas las demás', () => {
		for (const cuantas of [2, 3, 6]) {
			for (let anterior = 0; anterior < cuantas; anterior++) {
				const salen = new Set<number>();
				for (let i = 0; i < 100; i++) {
					salen.add(elegirVariacion(cuantas, anterior, () => i / 100));
				}
				const otras = [...Array(cuantas).keys()].filter((v) => v !== anterior);
				expect([...salen].sort(), `${cuantas}, tras la ${anterior}`).toEqual(otras);
			}
		}
	});

	test('la primera vez puede salir cualquiera, sin pasarse de la última', () => {
		expect(elegirVariacion(6, undefined, () => 0)).toBe(0);
		expect(elegirVariacion(6, undefined, () => CASI_UNO)).toBe(5);
		expect(elegirVariacion(6, 5, () => CASI_UNO)).toBe(4);
	});

	test('con una sola grabación suena esa', () => {
		expect(elegirVariacion(1, undefined, () => 0.9)).toBe(0);
		expect(elegirVariacion(1, 0, () => 0.9)).toBe(0);
	});

	test('el tono cambia un 3 % como mucho', () => {
		expect(cambioDeTono(() => 0)).toBeCloseTo(0.97, 10);
		expect(cambioDeTono(() => 0.5)).toBe(1);
		expect(cambioDeTono(() => CASI_UNO)).toBeCloseTo(1.03, 10);
	});

	test('cada efecto recuerda la suya', () => {
		// Los números van por parejas: variación y tono.
		const variador = new Variador(TABLA, azarCon(0, 0.5));
		expect(variador.siguiente('dial_trinquete')).toEqual({ variacion: 0, tono: 1 });
		expect(variador.siguiente('ui_tecla').variacion).toBe(0);
		expect(variador.siguiente('dial_trinquete').variacion).toBe(1);
		expect(variador.siguiente('ui_tecla').variacion).toBe(1);
	});

	test('los efectos musicales cambian de variación, pero no de tono', () => {
		const variador = new Variador(TABLA, () => 0);
		expect(variador.siguiente('luz_dentro')).toEqual({ variacion: 0, tono: 1 });
		expect(variador.siguiente('luz_dentro')).toEqual({ variacion: 1, tono: 1 });
		expect(variador.siguiente('dial_trinquete').tono).toBeCloseTo(0.97, 10);
	});

	test('la puerta suena según la caja, no al azar', () => {
		const variador = new Variador(TABLA, () => CASI_UNO);
		expect(variador.siguiente('puerta_abre', 2).variacion).toBe(2);
		expect(variador.siguiente('puerta_abre', 2).variacion).toBe(2);
		expect(variador.siguiente('puerta_abre').variacion).toBe(0);
	});
});

test.describe('la música por capas', () => {
	const normal = { capas: true, calma: false };
	const caja = (alineadas: number, total: number, fallo?: Fallo): Momento => ({
		tipo: 'caja',
		alineadas,
		total,
		fallo
	});
	const volumenes = (momento: Momento, opciones = normal) => {
		const c = capasDe(momento, opciones);
		return [c.base.volumen, c.armonia.volumen, c.melodia.volumen, c.remate.volumen];
	};
	const alCompas = (volumen: number) => ({ volumen, cuando: 'compas', rampa: 0.5 });

	test('en el plano solo suena la base', () => {
		expect(volumenes({ tipo: 'plano' })).toEqual([1, 0, 0, 0]);
	});

	test('al empezar una caja entra la armonía en el siguiente compás', () => {
		expect(volumenes(caja(0, 4))).toEqual([1, 1, 0, 0]);
		expect(capasDe(caja(0, 4), normal).armonia).toEqual(alCompas(1));
	});

	test('la melodía entra con la mitad de las ruedas, en el siguiente compás', () => {
		expect(volumenes(caja(1, 4))).toEqual([1, 1, 0, 0]);
		expect(volumenes(caja(2, 4))).toEqual([1, 1, 1, 0]);
		expect(capasDe(caja(2, 4), normal).melodia).toEqual(alCompas(1));
		// Con ruedas impares no hay mitad justa: hace falta pasar de ella.
		expect(volumenes(caja(2, 5))).toEqual([1, 1, 0, 0]);
		expect(volumenes(caja(3, 5))).toEqual([1, 1, 1, 0]);
		expect(volumenes(caja(0, 0))).toEqual([1, 1, 0, 0]);
	});

	test('tras un fallo la melodía baja al 30 % durante 4 segundos', () => {
		const trasFallar = (hace: number) =>
			capasDe(caja(3, 4, { hace, alineadas: 3 }), normal);
		expect(DURA_EL_FALLO).toBe(4);
		expect(trasFallar(0).melodia).toEqual({ volumen: 0.3, cuando: 'ya', rampa: 0.5 });
		expect(trasFallar(3.9).melodia.volumen).toBe(0.3);
		expect(trasFallar(4).melodia).toEqual(alCompas(1));
		// La base y la armonía siguen como estaban.
		expect(trasFallar(0).base).toEqual(alCompas(1));
		expect(trasFallar(0).armonia).toEqual(alCompas(1));
	});

	test('un fallo no hace entrar la melodía antes de tiempo', () => {
		const antes = caja(1, 4, { hace: 1, alineadas: 1 });
		expect(capasDe(antes, normal).melodia.volumen).toBe(0);
		// Falla con una rueda y enseguida alinea la segunda: entra al compás, como siempre.
		const despues = caja(2, 4, { hace: 3, alineadas: 1 });
		expect(capasDe(despues, normal).melodia).toEqual(alCompas(1));
	});

	test('en la apertura todo se apaga en 300 ms y el remate suena con el «clac»', () => {
		const seApaga = { volumen: 0, cuando: 'ya', rampa: 0.3 };
		expect(capasDe({ tipo: 'apertura' }, normal)).toEqual({
			base: seApaga,
			armonia: seApaga,
			melodia: seApaga,
			remate: { volumen: 1, cuando: 'clac', rampa: 0 }
		});
	});

	test('con una sola pista no crece nada', () => {
		const simple = { capas: false, calma: false };
		for (const momento of [{ tipo: 'plano' } as const, caja(0, 4), caja(4, 4)]) {
			expect(volumenes(momento, simple)).toEqual([1, 0, 0, 0]);
		}
	});

	test('el Modo calma quita la música de tensión: la melodía', () => {
		expect(volumenes(caja(4, 4), { capas: true, calma: true })).toEqual([1, 1, 0, 0]);
	});

	test('hay capas si el ajuste, el lugar y la memoria lo permiten', () => {
		expect(porCapas(con({}), true, 8)).toBe(true);
		expect(porCapas(con({}), true)).toBe(true);
		expect(porCapas(con({}), true, 2)).toBe(false);
		expect(porCapas(con({}), false, 8)).toBe(false);
		expect(porCapas(con({ musicaCapas: false }), true, 8)).toBe(false);
	});
});

test.describe('los compases', () => {
	const cuatro = { ppm: 96, pulsos: 4, compases: 16 };

	test('16 compases a 96 pulsos por minuto son 40 segundos', () => {
		expect(duracionDelCompas(cuatro)).toBe(2.5);
		expect(duracionDelBucle(cuatro)).toBe(40);
		// El organillo del Mercado, en 3/4.
		expect(duracionDelCompas({ ...cuatro, pulsos: 3 })).toBe(1.875);
	});

	test('el siguiente compás se cuenta desde que arrancó la música', () => {
		expect(siguienteCompas(11, 10, cuatro)).toBe(12.5);
		expect(siguienteCompas(13, 10, cuatro)).toBe(15);
		// Pasado el bucle, los compases siguen cayendo en el mismo sitio.
		expect(siguienteCompas(51, 10, cuatro)).toBe(52.5);
	});

	test('si el compás está encima, se espera al otro', () => {
		expect(siguienteCompas(12.4, 10, cuatro)).toBe(12.5);
		expect(siguienteCompas(12.49, 10, cuatro)).toBe(15);
		expect(siguienteCompas(12.5, 10, cuatro)).toBe(15);
	});

	test('si la música todavía no ha arrancado, cuenta su primer compás', () => {
		expect(siguienteCompas(5, 10, cuatro)).toBe(10);
	});
});

test.describe('los subtítulos', () => {
	const textos = (lineas: readonly Linea[]) => lineas.map(comoSeLee);
	const varias = (...lo: [string, number][]) =>
		lo.reduce<Linea[]>((lineas, [texto, hora]) => escribir(lineas, texto, hora), []);

	test('cada línea se ve 2,5 segundos', () => {
		const lineas = varias(['clac', 1000]);
		expect(textos(lineas)).toEqual(['[clac]']);
		expect(proximaQueSeQuita(lineas)).toBe(3500);
		expect(vigentes(lineas, 3499)).toHaveLength(1);
		expect(vigentes(lineas, 3500)).toEqual([]);
		expect(proximaQueSeQuita([])).toBeUndefined();
	});

	test('las repeticiones se agrupan y vuelven a empezar su tiempo', () => {
		const tic = 'tic del dial';
		const lineas = varias([tic, 0], ['clac', 100], [tic, 200], [tic, 400]);
		expect(textos(lineas)).toEqual(['[tic del dial] ×3', '[clac]']);
		expect(textos(vigentes(lineas, 2700))).toEqual(['[tic del dial] ×3']);
		expect(vigentes(lineas, 2900)).toEqual([]);
	});

	test('si la línea ya se había quitado, se cuenta desde uno', () => {
		expect(textos(varias(['tic del dial', 0], ['tic del dial', 2500]))).toEqual(['[tic del dial]']);
	});

	test('caben 3 líneas: la cuarta quita la que menos tiempo tenía', () => {
		expect(textos(varias(['a', 0], ['b', 10], ['c', 20], ['d', 30]))).toEqual(['[b]', '[c]', '[d]']);
		// «a» es la más antigua, pero acaba de sonar otra vez.
		const repetida = varias(['a', 0], ['b', 10], ['c', 20], ['a', 25], ['d', 30]);
		expect(textos(repetida)).toEqual(['[a] ×2', '[c]', '[d]']);
	});

	test('un efecto sale con el texto de su ficha, y sin texto no sale', () => {
		const dial = escribirEfecto([], 'dial_trinquete', TABLA, 0);
		expect(textos(dial)).toEqual(['[tic del dial]']);
		expect(escribirEfecto(dial, 'ui_tecla', TABLA, 10)).toEqual(dial);
	});

	test('la lista que se le da no cambia', () => {
		const antes = varias(['a', 0], ['b', 10], ['c', 20]);
		const copia = structuredClone(antes);
		escribir(antes, 'd', 30);
		escribir(antes, 'a', 30);
		expect(antes).toEqual(copia);
	});
});

test.describe('las alarmas', () => {
	const ALARMAS = ['piloto', 'general', 'repetida'] as const;
	const suenan = (distrito: boolean, cambios: Partial<AjustesDeSonido> = {}) =>
		ALARMAS.map((alarma) => efectoDeAlarma(alarma, distrito, con(cambios)));

	test('la alarma de una caja normal es siempre la campanilla suave, diga lo que diga el ajuste', () => {
		for (const alarmaDistrito of ['timbre', 'campanilla_suave', 'solo_visual'] as const) {
			for (const calma of [false, true]) {
				expect(suenan(false, { alarmaDistrito, calma })).toEqual([
					'escribano_rechaza',
					'alarma_suave',
					'alarma_suave'
				]);
			}
		}
	});

	test('en la del distrito, el timbre suena una sola vez, con el tercer piloto', () => {
		expect(suenan(true)).toEqual(['escribano_rechaza', 'alarma_general', 'alarma_suave']);
	});

	test('el ajuste la cambia por la campanilla o la deja solo a la vista', () => {
		expect(suenan(true, { alarmaDistrito: 'campanilla_suave' })).toEqual([
			'escribano_rechaza',
			'alarma_suave',
			'alarma_suave'
		]);
		expect(suenan(true, { alarmaDistrito: 'solo_visual' })).toEqual([
			'escribano_rechaza',
			null,
			null
		]);
	});

	test('con el Modo calma no hay timbre, y «Solo visual» sigue sin sonar', () => {
		expect(suenan(true, { calma: true })[1]).toBe('alarma_suave');
		expect(suenan(true, { calma: true, alarmaDistrito: 'solo_visual' })[1]).toBeNull();
	});
});

test('sin Web Audio (aquí, en Node, no lo hay) el motor calla, pero escribe los subtítulos', () => {
	let banda: string[] = [];
	const motor = new MotorDeSonido({
		tabla: TABLA,
		manifiesto: { paquetes: [], lugares: {} },
		ajustes: SONIDO_POR_DEFECTO,
		alEscribir: (lineas) => (banda = lineas.map(comoSeLee))
	});
	motor.arrancar();
	motor.lugar('puerto');
	motor.momento({ tipo: 'caja', alineadas: 0, total: 4 });
	motor.fallo();
	motor.silenciar(true);
	motor.tocar('dial_trinquete');
	motor.tocar('dial_trinquete');
	motor.tocar('ui_tecla');
	motor.bucle('puerta_abre')();
	expect(banda).toEqual(['[tic del dial] ×2', '[la puerta se abre]']);

	motor.ajustar(con({ subtitulos: false }));
	expect(banda).toEqual([]);
	motor.tocar('dial_trinquete');
	expect(banda).toEqual([]);
	motor.cerrar();
});

test.describe('los archivos de sonido', () => {
	/** La escena de la cámara del Banco: un piano solo, sin nada detrás. */
	const SOLO_MUSICA = 'banco-camara';
	const trozos = Object.assign({}, ...MANIFIESTO.paquetes.map((p) => p.efectos)) as Record<string, Trozo[]>;

	test('están todos los efectos, cada uno en un paquete y con todas sus grabaciones', () => {
		const ids = MANIFIESTO.paquetes.flatMap((p) => Object.keys(p.efectos));
		expect(ids.toSorted()).toEqual(EFECTOS.toSorted());
		for (const id of EFECTOS) expect(trozos[id], id).toHaveLength(SONIDOS[id].variaciones);
	});

	test('los de la interfaz se descargan con el primer gesto, sin esperar a una caja', () => {
		const alPrincipio = MANIFIESTO.paquetes.filter((p) => p.cuando === 'inicio');
		const ids = alPrincipio.flatMap((p) => Object.keys(p.efectos));
		for (const id of EFECTOS) if (SONIDOS[id].bus === 'interfaz') expect(ids).toContain(id);
	});

	test('hay un sonido del dial por cada uno del Mercado, con las mismas grabaciones que el de serie', () => {
		const vendidos = [...readFileSync(new URL('../../../contenido/cosmeticos.toml', import.meta.url), 'utf8').matchAll(/^id = "(sonido_\w+)"/gm)].map((m) => m[1]!);
		const { sonidos } = MANIFIESTO.dial!;
		// El de serie es el efecto de siempre: no va en este paquete.
		expect(['sonido_trinquete', ...Object.keys(sonidos)].toSorted()).toEqual(vendidos.toSorted());
		const duran = (lista: Trozo[]) => lista.map((t) => t.duracion);
		for (const [id, suyos] of Object.entries(sonidos)) expect(duran(suyos), id).toEqual(duran(trozos.dial_trinquete!));
	});

	test('cada lugar con ambiente tiene lo que se oye de vez en cuando', () => {
		for (const [id, { ambiente, sueltos }] of Object.entries(MANIFIESTO.lugares)) {
			expect(!!sueltos, id).toBe(!!ambiente);
			if (!sueltos) continue;
			expect(sueltos.subtitulo, id).toBeTruthy();
			// Con uno solo, sus grabaciones se oirían siempre las mismas.
			const cuantas = sueltos.sonidos.reduce((suma, s) => suma + s.trozos.length, 0);
			expect(cuantas, id).toBeGreaterThanOrEqual(3);
		}
	});

	test('dentro de un paquete, ninguno pisa al siguiente', () => {
		const deVezEnCuando = Object.values(MANIFIESTO.lugares).map((l) =>
			Object.fromEntries((l.sueltos?.sonidos ?? []).map((s) => [s.id, s.trozos]))
		);
		for (const efectos of [...MANIFIESTO.paquetes.map((p) => p.efectos), MANIFIESTO.dial!.sonidos, ...deVezEnCuando]) {
			// Dos cajas parecidas comparten la grabación de la puerta: cuenta una vez.
			const distintos = new Map(Object.values(efectos).flatMap((e) => e.map((t) => [t.inicio, t])));
			const enOrden = [...distintos.values()].toSorted((a, b) => a.inicio - b.inicio);
			enOrden.slice(1).forEach((trozo, i) => {
				const antes = enOrden[i]!;
				expect(trozo.inicio).toBeGreaterThan(antes.inicio + antes.duracion);
			});
		}
	});

	test('todo lo que se repite trae antes un poco de su final, para coserlo', () => {
		for (const id of EFECTOS) {
			if (SONIDOS[id].bucle) for (const { inicio } of trozos[id]!) expect(inicio, id).toBeGreaterThan(0.03);
		}
		for (const [id, { ambiente }] of Object.entries(MANIFIESTO.lugares)) {
			if (id === SOLO_MUSICA) continue;
			expect(ambiente?.inicio, id).toBeGreaterThan(0.03);
			expect(ambiente?.subtitulo, id).toBeTruthy();
		}
	});

	test('cada parada que ya se juega tiene su ambiente y su música, entera y por capas', () => {
		const { lugares } = MANIFIESTO;
		expect(Object.keys(lugares).toSorted()).toEqual(['p00', 'p01', 'p02', 'p03', 'p04', 'p05', 'p06', 'p07', 'p08', 'p09', 'p10', 'p11', 'p12', 'p13', 'p14', 'p15', 'plano', 'banco', SOLO_MUSICA].toSorted());
		const archivos: (string | undefined)[] = [];
		for (const [id, { ambiente, musica }] of Object.entries(lugares)) {
			if (id === SOLO_MUSICA) expect(ambiente, id).toBeUndefined();
			else expect(ambiente, id).toBeDefined();
			expect(musica?.subtitulo, id).toMatch(/^música: \w/);
			const { base, armonia, melodia } = musica?.capas ?? {};
			archivos.push(...[musica?.pista, base, armonia, melodia].filter(Boolean).map((a) => a!.webm));
			// Cada capa dice qué entra con ella, para quien no la oye, y ninguna dice lo de una que no hay.
			const { entradas } = musica!;
			expect([!!entradas?.base, !!entradas?.armonia, !!entradas?.melodia], id).toEqual([!!base, !!armonia, !!melodia]);
		}
		// Ninguno repetido.
		expect(new Set(archivos).size).toBe(archivos.length);
	});

	test('la música crece en cada parada; la de la portada, que es el tema, y la de la cámara suenan enteras', () => {
		const enteras = Object.entries(MANIFIESTO.lugares).filter(([, { musica }]) => !musica?.capas?.base);
		expect(enteras.map(([id]) => id).toSorted()).toEqual([SOLO_MUSICA, 'plano']);
		// Una base sola no crecería nunca.
		for (const [id, { musica }] of Object.entries(MANIFIESTO.lugares)) {
			if (musica?.capas?.base) expect(musica.capas.melodia, id).toBeDefined();
		}
	});

	test('el remate de la apertura es el mismo en toda la ciudad, y en la escena de la cámara no hay', () => {
		const remates = Object.entries(MANIFIESTO.lugares).map(([id, { musica }]) => [id, musica?.capas?.remate?.webm, musica?.entradas?.remate]);
		const [, archivo, texto] = remates.find(([id]) => id === 'p00')!;
		expect(archivo).toContain('comun_musica-remate');
		expect(texto).toBeTruthy();
		for (const [id, suyo, suTexto] of remates) {
			expect([suyo, suTexto], id).toEqual(id === SOLO_MUSICA ? [undefined, undefined] : [archivo, texto]);
		}
	});

	test('las músicas duran de 60 a 90 segundos, en compases de muestras justas y con su repaso delante', () => {
		for (const [id, { musica }] of Object.entries(MANIFIESTO.lugares)) {
			const { ritmo, inicio } = musica!;
			expect(inicio, id).toBeGreaterThan(0.03);
			expect(duracionDelBucle(ritmo), id).toBeGreaterThanOrEqual(60);
			expect(duracionDelBucle(ritmo), id).toBeLessThanOrEqual(90);
			expect((duracionDelCompas(ritmo) * 48_000) % 1, id).toBeCloseTo(0, 6);
		}
		expect(MANIFIESTO.lugares.p02?.musica?.ritmo.pulsos).toBe(3);
		expect(MANIFIESTO.lugares.p07?.musica?.ritmo.pulsos).toBe(5);
	});
});

test.describe('lo que se oye de vez en cuando', () => {
	const trozo = (inicio: number, duracion = 1): Trozo => ({ inicio, duracion });
	const PALOMAS: Suelto = { id: 'palomas', trozos: [trozo(0), trozo(2), trozo(4)], veces: 3 };
	const CAMPANA: Suelto = { id: 'campana', trozos: [trozo(6, 5)], afinado: true };

	test('en cada vuelta sale lo que toca de cada uno, y dos veces seguidas solo si no queda otra cosa', () => {
		const sorteo = new Sorteo([PALOMAS, CAMPANA], Math.random);
		for (let vuelta = 0; vuelta < 20; vuelta++) {
			const salen = Array.from({ length: 4 }, () => sorteo.siguiente().id);
			expect(salen.filter((id) => id === 'palomas')).toHaveLength(3);
		}
		const iguales = new Sorteo([{ ...PALOMAS, veces: 1 }, CAMPANA], Math.random);
		const orden = Array.from({ length: 40 }, () => iguales.siguiente().id);
		orden.slice(1).forEach((id, i) => expect(id).not.toBe(orden[i]));
	});

	test('cambia de grabación, de fuerza y de lado, y a lo que tiene notas no se le toca el tono', () => {
		const sorteo = new Sorteo([PALOMAS, CAMPANA], Math.random);
		let anterior: Trozo | undefined;
		for (let i = 0; i < 200; i++) {
			const { id, trozo, tono, volumen, lado } = sorteo.siguiente();
			expect(volumen).toBeGreaterThanOrEqual(0.55);
			expect(volumen).toBeLessThanOrEqual(1);
			expect(Math.abs(lado)).toBeLessThanOrEqual(0.8);
			if (id === 'campana') expect(tono).toBe(1);
			else {
				expect(Math.abs(tono - 1)).toBeLessThanOrEqual(0.03);
				expect(trozo).not.toBe(anterior);
				anterior = trozo;
			}
		}
	});

	test('pasan de 8 a 25 segundos, y siempre queda un rato en silencio detrás de uno largo', () => {
		const espera = (azar: number, duracion?: number) => new Sorteo([PALOMAS], () => azar).espera(duracion);
		expect(espera(0)).toBe(8);
		expect(espera(0.999)).toBeCloseTo(25, 1);
		expect(espera(0, 10.5)).toBe(14.5);
	});

	test('suenan uno tras otro hasta que se sale del lugar', () => {
		const relojes: { hacer: () => void; ms: number }[] = [];
		const { setTimeout: deVerdad, clearTimeout: quitar } = globalThis;
		globalThis.setTimeout = ((hacer: () => void, ms: number) => relojes.push({ hacer, ms })) as never;
		let quitados = 0;
		globalThis.clearTimeout = (() => quitados++) as never;
		try {
			const oidos: string[] = [];
			const salir = deVezEnCuando([CAMPANA], (toque) => oidos.push(toque.id), () => 0);
			expect(relojes.map((r) => r.ms)).toEqual([8000]);
			relojes[0]!.hacer();
			expect(oidos).toEqual(['campana']);
			// La campana dura 5 segundos, y luego vienen los 4 de descanso.
			expect(relojes.map((r) => r.ms)).toEqual([8000, 9000]);
			salir();
			expect(quitados).toBe(1);
		} finally {
			globalThis.setTimeout = deVerdad;
			globalThis.clearTimeout = quitar;
		}
	});
});

test.describe('los bucles', () => {
	/** Un solo canal y mil muestras por segundo: cada una es un milisegundo. */
	const sonido = (datos: Float32Array<ArrayBuffer>) => ({
		sampleRate: 1000,
		numberOfChannels: 1,
		getChannelData: () => datos
	});

	test('al coserlo, el final acaba justo en lo que hay antes del principio', () => {
		// Lo de antes del bucle vale 1 y el bucle, 0: sin coser, cada vuelta daría un salto.
		const datos = new Float32Array(1100).fill(1, 0, 100);
		coser(sonido(datos), { inicio: 0.1, duracion: 1 });
		expect(datos[1099]).toBe(1);
		expect(datos[1069]).toBe(0);
		// Y llega hasta ahí poco a poco.
		for (let i = 1070; i < 1100; i++) expect(datos[i]! - datos[i - 1]!).toBeLessThan(0.04);
	});

	test('si no hay nada antes del bucle, se queda como estaba', () => {
		const datos = Float32Array.from({ length: 500 }, (_, i) => i);
		coser(sonido(datos), { inicio: 0, duracion: 0.5 });
		expect([...datos]).toEqual(Array.from({ length: 500 }, (_, i) => i));
	});
});

test.describe('lo que suena según la pantalla', () => {
	const DISTRITO = '/(juego)/distrito/[id]';

	test('cada distrito tiene su ambiente y lo demás del juego, el del despacho', () => {
		expect(lugarDe(DISTRITO, { id: '0' })).toBe('p00');
		expect(lugarDe(DISTRITO, { id: '01' })).toBe('p01');
		expect(lugarDe(DISTRITO, { id: '3' })).toBe('p03');
		expect(lugarDe(DISTRITO, { id: '4' })).toBe('p04');
		expect(lugarDe(DISTRITO, { id: '5' })).toBe('p05');
		// Las dos salas del Archivo suenan igual: van en la misma dirección.
		expect(lugarDe(DISTRITO, { id: '6' })).toBe('p06');
		expect(lugarDe(DISTRITO, { id: '7' })).toBe('p07');
		expect(lugarDe(DISTRITO, { id: '8' })).toBe('p08');
		expect(lugarDe(DISTRITO, { id: '9' })).toBe('p09');
		expect(lugarDe(DISTRITO, { id: '10' })).toBe('p10');
		expect(lugarDe(DISTRITO, { id: '11' })).toBe('p11');
		expect(lugarDe(`${DISTRITO}/plan`, { id: '12' })).toBe('p12');
		expect(lugarDe(DISTRITO, { id: 'banco' })).toBe('banco');
		expect(lugarDe('/(juego)/plano')).toBe('plano');
	});

	test('la portada suena como el despacho, y así al entrar no se corta', () => {
		expect(lugarDe('/')).toBe(lugarDe('/(juego)/plano'));
	});

	test('en las demás pantallas de fuera del juego sigue lo que hubiera', () => {
		expect(lugarDe('/ajustes')).toBeUndefined();
		expect(lugarDe(null)).toBeUndefined();
	});

	test('el tranvía solo pasa al ir del plano a un distrito', () => {
		expect(esUnViaje('/(juego)/plano', DISTRITO)).toBe(true);
		expect(esUnViaje(DISTRITO, '/(juego)/plano')).toBe(false);
		// Al abrir el juego ya en un distrito no se viene de ningún sitio.
		expect(esUnViaje(null, DISTRITO)).toBe(false);
	});

	test('el plan del Jefe y el Cuaderno son para leer', () => {
		expect(seLee(`${DISTRITO}/plan`)).toBe(true);
		expect(seLee('/(juego)/cuaderno/[seccion]/[[cual]]')).toBe(true);
		expect(seLee(DISTRITO)).toBe(false);
	});

	test('el dial suena al cambiar de opción, y no al llegar la rueda siguiente', () => {
		const con = (pregunta: string, cuales: string) => ({ pregunta, cuales });
		expect(seMueveElDial(con('a', '100'), con('a', '010'))).toBe(true);
		expect(seMueveElDial(con('a', '100'), con('a', '100'))).toBe(false);
		expect(seMueveElDial(con('a', '100'), con('b', '000'))).toBe(false);
		// Al echar el cierre, las opciones se apagan.
		expect(seMueveElDial(con('a', '100'), con('', ''))).toBe(false);
	});
});
