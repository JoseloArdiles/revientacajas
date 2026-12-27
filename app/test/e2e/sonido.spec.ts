// El motor de sonido sobre Web Audio (plan 5.13), en el banco de pruebas `/dev/sonido` y, al final, en el juego.
//
// Nada se comprueba de oído. Lo que sale por los altavoces se calcula con un `OfflineAudioContext`, que da
// las muestras sin tocarlas: como los sonidos de prueba valen siempre lo mismo (una línea recta), lo que se
// lee a la salida es la ganancia. Lo que hace el motor de verdad se ve en lo que le pide al navegador.
//
// Solo en Chromium: el WebKit de Playwright para Windows no tiene audio y Firefox necesita una salida de
// sonido, que en la CI no hay [S7].

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import type { Grafo } from '../../src/lib/audio/grafo.ts';
import type { Musica } from '../../src/lib/audio/lugar.ts';
import type { mezclar } from '../../src/lib/audio/mezcla.ts';
import type { MotorDeSonido } from '../../src/lib/audio/motor.ts';
import type { capasDe } from '../../src/lib/audio/musica.ts';
import { MANIFIESTO } from '../../src/lib/audio/manifiesto.ts';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, seExplica } from './recorrido.ts';

test.skip(({ browserName }) => browserName !== 'chromium', 'el audio solo se mide en Chromium');

interface Espia {
	contextos: AudioContext[];
	/** Los sonidos que han empezado: adónde van y cuánto se repiten. */
	fuentes: { nodo: AudioBufferSourceNode; destino: AudioNode }[];
	/** Los sonidos descodificados, sin retenerlos en la memoria. */
	sonidos: WeakRef<AudioBuffer>[];
	/** La pista que se descodifica según suena. */
	transmitida?: HTMLMediaElement;
	/** Las rampas pedidas a los volúmenes: a los `dura` segundos ya han hecho el 95 % del camino. */
	rampas: { valor: number; espera: number; dura: number }[];
}

declare global {
	interface Window {
		espia: Espia;
		sonido: {
			motor: MotorDeSonido;
			Grafo: typeof Grafo;
			Musica: typeof Musica;
			mezclar: typeof mezclar;
			capasDe: typeof capasDe;
		};
	}
}

/** Apunta lo que el motor le pide a Web Audio, sin cambiarlo. */
function espiar() {
	const espia: Espia = { contextos: [], fuentes: [], sonidos: [], rampas: [] };
	window.espia = espia;
	window.AudioContext = class extends AudioContext {
		constructor() {
			super();
			espia.contextos.push(this);
		}
	};
	const { start, connect } = AudioBufferSourceNode.prototype;
	const destinos = new WeakMap<AudioNode, AudioNode>();
	AudioBufferSourceNode.prototype.connect = function (this: AudioNode, a: AudioNode) {
		destinos.set(this, a);
		return (connect as (a: AudioNode) => AudioNode).call(this, a);
	} as typeof connect;
	const { createMediaElementSource } = AudioContext.prototype;
	AudioContext.prototype.createMediaElementSource = function (elemento) {
		espia.transmitida = elemento;
		return createMediaElementSource.call(this, elemento);
	};
	AudioBufferSourceNode.prototype.start = function (...cuando) {
		// Los contextos sin altavoces son los que generan los sonidos de prueba.
		if (this.context instanceof AudioContext) {
			espia.fuentes.push({ nodo: this, destino: destinos.get(this)! });
		}
		start.apply(this, cuando);
	};
	const { decodeAudioData } = BaseAudioContext.prototype;
	BaseAudioContext.prototype.decodeAudioData = async function (datos: ArrayBuffer) {
		const sonido = await decodeAudioData.call(this, datos);
		espia.sonidos.push(new WeakRef(sonido));
		return sonido;
	};
	const { setTargetAtTime } = AudioParam.prototype;
	AudioParam.prototype.setTargetAtTime = function (valor, cuando, constante) {
		const ahora = espia.contextos[0]?.currentTime ?? 0;
		espia.rampas.push({ valor, espera: cuando - ahora, dura: constante * 3 });
		return setTargetAtTime.call(this, valor, cuando, constante);
	};
}

/** Los errores de la página. Que un archivo no exista lo apunta el propio navegador: eso no cuenta. */
function errores(page: Page): string[] {
	const lista: string[] = [];
	page.on('pageerror', (e) => lista.push(String(e)));
	page.on('console', (m) => {
		const esError = m.type() === 'error' || m.type() === 'warning';
		if (esError && !m.text().startsWith('Failed to load resource')) lista.push(m.text());
	});
	return lista;
}

async function abrir(page: Page, consulta = '') {
	await page.goto(`/dev/sonido${consulta}`);
	await expect(page.locator('main[data-listo]')).toBeVisible();
}

const boton = (page: Page, name: string) => page.getByRole('button', { name, exact: true });
const subtitulos = (page: Page) => page.getByTestId('subtitulos').locator('li');
const volumenDeLaMusica = (page: Page) => page.getByRole('slider', { name: 'Música' });
const estado = (page: Page) => page.evaluate(() => window.espia.contextos[0]?.state);

/** El primer clic, y a esperar a que estén los efectos del principio: la sonda y dos paquetes. */
async function arrancar(page: Page) {
	await page.getByRole('heading', { level: 1 }).click();
	await expect.poll(() => page.evaluate(() => window.espia.sonidos.length)).toBeGreaterThan(2);
	await expect.poll(() => estado(page)).toBe('running');
}

test.describe('lo que sale por los altavoces', () => {
	test.beforeEach(({ page }) => abrir(page));

	const AJUSTES = { general: 80, musica: 60, ambiente: 50, efectos: 80, interfaz: 60 };
	const JUGANDO = { silenciado: false, delante: true, leyendo: false };

	test('cada efecto sale con la ganancia de su bus y la del general', async ({ page }) => {
		const salidas = await page.evaluate(
			async ({ ajustes, escucha }) => {
				const { Grafo, mezclar } = window.sonido;
				const medir = async (bus: 'musica' | 'ambiente' | 'efectos' | 'interfaz') => {
					const contexto = new OfflineAudioContext(2, 48_000, 48_000);
					const grafo = new Grafo(contexto);
					grafo.mezclar(mezclar(ajustes as never, escucha), 0);
					const sonido = contexto.createBuffer(1, 48_000, 48_000);
					sonido.getChannelData(0).fill(0.5);
					grafo.tocar(sonido, bus, { inicio: 0, duracion: 1 });
					return (await contexto.startRendering()).getChannelData(0)[40_000]! / 0.5;
				};
				return {
					musica: await medir('musica'),
					ambiente: await medir('ambiente'),
					efectos: await medir('efectos'),
					interfaz: await medir('interfaz')
				};
			},
			{ ajustes: AJUSTES, escucha: JUGANDO }
		);
		// El cuadrado de cada regulador, por el del general.
		expect(salidas.musica).toBeCloseTo(0.6 ** 2 * 0.8 ** 2, 3);
		expect(salidas.ambiente).toBeCloseTo(0.5 ** 2 * 0.8 ** 2, 3);
		expect(salidas.efectos).toBeCloseTo(0.8 ** 2 * 0.8 ** 2, 3);
		expect(salidas.interfaz).toBeCloseTo(0.6 ** 2 * 0.8 ** 2, 3);
	});

	test('en mono, lo de un lado se oye en los dos', async ({ page }) => {
		const lados = await page.evaluate(async () => {
			const medir = async (mono: boolean) => {
				const contexto = new OfflineAudioContext(2, 48_000, 48_000);
				const grafo = new window.sonido.Grafo(contexto);
				grafo.mono(mono);
				grafo.mezclar({ general: 1, musica: 1, ambiente: 1, efectos: 1, interfaz: 1 }, 0);
				const sonido = contexto.createBuffer(2, 48_000, 48_000);
				sonido.getChannelData(0).fill(0.4); // solo la izquierda
				grafo.tocar(sonido, 'efectos', { inicio: 0, duracion: 1 });
				const salida = await contexto.startRendering();
				return [salida.getChannelData(0)[40_000]!, salida.getChannelData(1)[40_000]!];
			};
			return { estereo: await medir(false), mono: await medir(true) };
		});
		expect(lados.estereo[0]).toBeCloseTo(0.4, 3);
		expect(lados.estereo[1]).toBeCloseTo(0, 3);
		expect(lados.mono[0]).toBeCloseTo(0.2, 3);
		expect(lados.mono[1]).toBeCloseTo(0.2, 3);
	});

	test('al leer, la música baja 8 dB sin chasquidos', async ({ page }) => {
		const { antes, despues, salto } = await page.evaluate(
			async ({ ajustes, escucha }) => {
				const { Grafo, mezclar } = window.sonido;
				const contexto = new OfflineAudioContext(1, 96_000, 48_000);
				const grafo = new Grafo(contexto);
				const conLectura = { ...ajustes, bajarAlLeer: true } as never;
				grafo.mezclar(mezclar(conLectura, escucha), 0);
				const sonido = contexto.createBuffer(1, 4_800, 48_000);
				sonido.getChannelData(0).fill(0.5);
				grafo.pista(sonido, 'musica', { bucle: { inicio: 0, duracion: 0.1 } });
				void contexto.suspend(1).then(() => {
					grafo.mezclar(mezclar(conLectura, { ...escucha, leyendo: true }));
					void contexto.resume();
				});
				const salida = (await contexto.startRendering()).getChannelData(0);
				let salto = 0;
				for (let i = 24_001; i < salida.length; i++) {
					salto = Math.max(salto, Math.abs(salida[i]! - salida[i - 1]!));
				}
				return { antes: salida[47_000]!, despues: salida[90_000]!, salto };
			},
			{ ajustes: AJUSTES, escucha: JUGANDO }
		);
		expect(20 * Math.log10(despues / antes)).toBeCloseTo(-8, 1);
		// Un corte en seco sería un salto de `antes - despues`: aquí se reparte en cientos de muestras.
		expect(salto).toBeLessThan((antes - despues) / 100);
	});

	test('si el volumen cambia mientras no suena nada, el siguiente efecto ya sale con él', async ({
		page
	}) => {
		// Cuando se acaba el último sonido de un bus, Chromium deja de calcularlo: la rampa se quedaba
		// esperando al siguiente efecto. Con un `OfflineAudioContext` no pasa; hace falta uno de verdad.
		// Se mira el máximo porque el volumen viejo podía durar solo 2 ms: un chasquido.
		await page.getByRole('heading', { level: 1 }).click();
		const nivel = await page.evaluate(async () => {
			const esperar = (ms: number) => new Promise((listo) => setTimeout(listo, ms));
			const contexto = new AudioContext();
			await contexto.resume();
			const grafo = new window.sonido.Grafo(contexto);
			const volumenes = { general: 1, musica: 1, ambiente: 1, efectos: 1, interfaz: 1 };
			grafo.mezclar(volumenes, 0);
			const analizador = contexto.createAnalyser();
			analizador.fftSize = 32_768; // más de medio segundo
			grafo.buses.interfaz.connect(analizador);
			const sonido = contexto.createBuffer(1, contexto.sampleRate, contexto.sampleRate);
			sonido.getChannelData(0).fill(0.5);
			const tocar = () => grafo.tocar(sonido, 'interfaz', { inicio: 0, duracion: 0.04 });
			tocar();
			await esperar(300);
			grafo.mezclar({ ...volumenes, interfaz: 0.1 });
			await esperar(1000);
			tocar();
			await esperar(200);
			const onda = new Float32Array(analizador.fftSize);
			analizador.getFloatTimeDomainData(onda);
			await contexto.close();
			return onda.reduce((mayor, m) => Math.max(mayor, m), 0) / 0.5;
		});
		expect(nivel).toBeCloseTo(0.1, 2);
	});

	test('muchos efectos a la vez no saturan', async ({ page }) => {
		const pico = await page.evaluate(async () => {
			const contexto = new OfflineAudioContext(1, 48_000, 48_000);
			const grafo = new window.sonido.Grafo(contexto);
			grafo.mezclar({ general: 1, musica: 1, ambiente: 1, efectos: 1, interfaz: 1 }, 0);
			const sonido = contexto.createBuffer(1, 48_000, 48_000);
			sonido.getChannelData(0).forEach((_, i, m) => (m[i] = Math.sin(i / 20) * 0.5));
			for (let i = 0; i < 8; i++) grafo.tocar(sonido, 'efectos', { inicio: 0, duracion: 1 });
			// Sin el primer instante: el limitador tarda 3 ms en reaccionar.
			const salida = (await contexto.startRendering()).getChannelData(0).slice(4_800);
			return salida.reduce((mayor, m) => Math.max(mayor, Math.abs(m)), 0);
		});
		// Entrarían 4; saturar es pasar de 1.
		expect(pico).toBeLessThan(1);
		expect(pico).toBeGreaterThan(0.5);
	});

	test('la música entra poco a poco y su bucle no tiene costura', async ({ page }) => {
		const { al, salto } = await page.evaluate(async () => {
			const { Grafo, Musica, capasDe } = window.sonido;
			const contexto = new OfflineAudioContext(1, 48_000 * 12, 48_000);
			const grafo = new Grafo(contexto);
			grafo.mezclar({ general: 1, musica: 1, ambiente: 1, efectos: 1, interfaz: 1 }, 0);
			// Un compás de 2 segundos, con una décima delante y otra detrás. Fuera del bucle hay un ruido que no debe oírse.
			const sonido = contexto.createBuffer(1, 48_000 * 2.2, 48_000);
			sonido.getChannelData(0).forEach((_, i, m) => (m[i] = i < 4_800 || i >= 100_800 ? 0.9 : 0.1));
			const ritmo = { ppm: 120, pulsos: 4, compases: 1 };
			const musica = new Musica(grafo, ritmo, { base: sonido }, undefined, 0.1);
			musica.poner(capasDe({ tipo: 'plano' }, { capas: false, calma: false }), 4);
			const salida = (await contexto.startRendering()).getChannelData(0);
			let salto = 0;
			for (let i = 4_801; i < salida.length; i++) {
				salto = Math.max(salto, Math.abs(salida[i]! - salida[i - 1]!));
			}
			return { al: [0.3, 1, 5, 11].map((s) => salida[s * 48_000]!), salto };
		});
		expect(al[0]).toBeLessThan(0.03);
		expect(al[1]).toBeGreaterThan(al[0]!);
		expect(al[1]).toBeLessThan(0.06);
		expect(al[2]).toBeGreaterThan(0.09);
		expect(al[3]).toBeCloseTo(0.1, 2);
		expect(salto).toBeLessThan(0.001);
	});

	test('las capas entran en su compás y se apagan juntas en la apertura', async ({ page }) => {
		// Cada capa vale un número distinto: la suma dice cuáles suenan.
		const niveles = await page.evaluate(async () => {
			const { Grafo, Musica, capasDe } = window.sonido;
			const contexto = new OfflineAudioContext(1, 48_000 * 9, 48_000);
			const grafo = new Grafo(contexto);
			grafo.mezclar({ general: 1, musica: 1, ambiente: 1, efectos: 1, interfaz: 1 }, 0);
			const pista = (valor: number) => {
				const sonido = contexto.createBuffer(1, 48_000 * 2, 48_000);
				sonido.getChannelData(0).fill(valor);
				return sonido;
			};
			// Compases de 1 segundo. La música arranca a los 0,1 s.
			const musica = new Musica(
				grafo,
				{ ppm: 240, pulsos: 4, compases: 2 },
				{ base: pista(0.1), armonia: pista(0.2), melodia: pista(0.4), remate: pista(0.05) }
			);
			const con = { capas: true, calma: false };
			const caja = (alineadas: number) => ({ tipo: 'caja', alineadas, total: 4 }) as const;
			musica.poner(capasDe({ tipo: 'plano' }, con));
			const en = (segundo: number, hacer: () => void) =>
				void contexto.suspend(segundo).then(() => {
					hacer();
					void contexto.resume();
				});
			en(1.5, () => musica.poner(capasDe(caja(0), con))); // entra en el compás de 2,1 s
			en(3.5, () => musica.poner(capasDe(caja(2), con))); // entra en el de 4,1 s
			en(6, () => musica.poner(capasDe({ tipo: 'apertura' }, con)));
			en(6.7, () => musica.rematar());
			const salida = (await contexto.startRendering()).getChannelData(0);
			return [1.4, 2.05, 3.4, 4.05, 5.9, 6.65, 8].map((s) => salida[Math.round(s * 48_000)]!);
		});
		const [plano, antesDelCompas, armonia, antesDelOtro, melodia, apagada, remate] = niveles;
		expect(plano).toBeCloseTo(0.1, 2);
		expect(antesDelCompas).toBeCloseTo(0.1, 2);
		expect(armonia).toBeCloseTo(0.3, 2);
		expect(antesDelOtro).toBeCloseTo(0.3, 2);
		expect(melodia).toBeCloseTo(0.7, 2);
		expect(apagada).toBeLessThan(0.01);
		expect(remate).toBeCloseTo(0.05, 2);
	});
});

test.describe('el motor', () => {
	test('arranca con el primer gesto y no antes', async ({ page }) => {
		const problemas = errores(page);
		await page.addInitScript(espiar);
		const pedidos: string[] = [];
		page.on('request', (r) => pedidos.push(new URL(r.url()).pathname));
		await abrir(page);
		await page.waitForTimeout(300);
		expect(await page.evaluate(() => window.espia.contextos.length)).toBe(0);
		expect(pedidos.filter((p) => p.startsWith('/audio/'))).toEqual([]);

		await arrancar(page);
		await page.keyboard.press('a');
		expect(await page.evaluate(() => window.espia.contextos.length)).toBe(1);
		// Chromium entiende Opus en WebM: se pide ese y no el otro.
		expect(pedidos.filter((p) => p.startsWith('/audio/'))).toEqual([
			'/audio/prueba/tic_dial.1cfcd121.webm'
		]);
		expect(problemas).toEqual([]);
	});

	test('un efecto suena una vez por su bus y escribe su subtítulo', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		await boton(page, 'ui_tecla').click();
		await boton(page, 'rueda_alineada').click();
		await boton(page, 'rueda_alineada').click();
		await expect(subtitulos(page)).toHaveText(['[la rueda encaja] ×2']);

		// La tecla va por la interfaz (60) y la rueda, por los efectos (80): cada una, el cuadrado.
		const volumenes = () =>
			page.evaluate(() =>
				window.espia.fuentes.map(({ destino }) => (destino as GainNode).gain.value.toFixed(2))
			);
		await expect.poll(volumenes).toEqual(['0.36', '0.64', '0.64']);
		await expect(subtitulos(page)).toHaveCount(0, { timeout: 4000 });
	});

	test('un bucle suena hasta que se para', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		const bucle = boton(page, 'Bucle: el Escribano lee');
		const suelto = () => page.evaluate(() => window.espia.fuentes[0]?.nodo.buffer === null);
		await bucle.click();
		await expect(subtitulos(page)).toHaveText(['[el Escribano lee]']);
		await page.waitForTimeout(600); // tres veces lo que dura
		expect(await suelto()).toBe(false);
		await bucle.click();
		await expect.poll(suelto).toBe(true);
	});

	test('con otra ventana delante se suspende y al volver sigue', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		const ponerPestana = (visible: boolean) =>
			page.evaluate((estado) => {
				Object.defineProperty(document, 'visibilityState', { value: estado, configurable: true });
				document.dispatchEvent(new Event('visibilitychange'));
			}, visible ? 'visible' : 'hidden');

		await ponerPestana(false);
		await expect.poll(() => estado(page)).toBe('suspended');
		// Lo que pasa mientras no se guarda para sonar todo junto al volver.
		await page.evaluate(() => window.sonido.motor.tocar('rueda_alineada'));
		expect(await page.evaluate(() => window.espia.fuentes.length)).toBe(0);
		await ponerPestana(true);
		await expect.poll(() => estado(page)).toBe('running');

		await page.evaluate(() => window.dispatchEvent(new Event('blur')));
		await expect.poll(() => estado(page)).toBe('suspended');
		await page.evaluate(() => window.dispatchEvent(new Event('focus')));
		await expect.poll(() => estado(page)).toBe('running');

		await page.getByLabel('Silenciar al cambiar de ventana').uncheck();
		await ponerPestana(false);
		await page.waitForTimeout(600);
		expect(await estado(page)).toBe('running');
	});

	test('la melodía baja tras un fallo y vuelve sola a los 4 segundos', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		await page.getByLabel('Lugar').selectOption('puerto');
		await expect(subtitulos(page)).toHaveText([
			'[olas; sirena de niebla a lo lejos]',
			'[música: un bandoneón solo]'
		]);
		await boton(page, 'Caja, 2 de 4').click();
		await expect(subtitulos(page).filter({ hasText: 'entra la trompeta' })).toBeVisible();

		const rampas = () => page.evaluate(() => window.espia.rampas);
		await page.evaluate(() => (window.espia.rampas = []));
		await boton(page, 'Fallo').click();
		const bajada = await rampas();
		expect(bajada).toHaveLength(1);
		expect(bajada[0]!.valor).toBe(0.3);
		expect(bajada[0]!.espera).toBeLessThan(0.05);
		await page.waitForTimeout(3000);
		expect(await rampas()).toHaveLength(1);
		await expect.poll(async () => (await rampas()).length).toBe(2);
		expect((await rampas())[1]!.valor).toBe(1);
	});

	test('el remate suena con el «clac» de la apertura, y no se descarga hasta que hay una caja', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		await page.evaluate(() => (window.espia.sonidos = []));
		const llegan = () => page.evaluate(() => window.espia.sonidos.length);
		await page.getByLabel('Lugar').selectOption('puerto');
		await expect(subtitulos(page).filter({ hasText: 'bandoneón' })).toBeVisible();
		const remate = subtitulos(page).filter({ hasText: 'toda la orquesta' });
		// El ambiente y las tres capas.
		expect(await llegan()).toBe(4);
		await boton(page, 'Caja, 2 de 4').click();
		// El remate y los efectos de la caja.
		await expect.poll(llegan).toBe(6);
		await boton(page, 'cerca_cae').click(); // fuera de la apertura, solo es un clac
		await boton(page, 'Apertura').click();
		await expect(remate).toHaveCount(0);
		await boton(page, 'cerca_cae').click();
		await expect(remate).toBeVisible();
	});

	test('al cambiar de lugar se suelta la memoria del anterior', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		await page.evaluate(() => (window.espia.sonidos = []));
		await page.getByLabel('Lugar').selectOption('puerto');
		await expect(subtitulos(page)).toHaveCount(2);
		// El ambiente y las tres capas.
		const vivos = () =>
			page.evaluate(() => window.espia.sonidos.slice(0, 4).filter((s) => s.deref()).length);
		expect(await page.evaluate(() => window.espia.sonidos.length)).toBe(4);
		expect(await vivos()).toBe(4);

		await page.getByLabel('Lugar').selectOption('estacion');
		await expect(subtitulos(page).filter({ hasText: 'piano solo' })).toBeVisible();
		await page.evaluate(() => (window.espia.fuentes = []));
		const cdp = await page.context().newCDPSession(page);
		await expect
			.poll(async () => {
				await cdp.send('HeapProfiler.collectGarbage');
				return vivos();
			})
			.toBe(0);
	});

	test('al cambiar de lugar, lo de antes se apaga despacio mientras entra lo nuevo', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		await page.getByLabel('Lugar').selectOption('puerto');
		await expect(subtitulos(page)).toHaveCount(2);
		await page.evaluate(() => (window.espia.rampas = []));
		await page.getByLabel('Lugar').selectOption('estacion');
		await expect(subtitulos(page).filter({ hasText: 'piano solo' })).toBeVisible();
		const rampas = await page.evaluate(() => window.espia.rampas);
		const seVan = rampas.filter((r) => r.valor === 0);
		// El ambiente y las tres capas que se repiten.
		expect(seVan).toHaveLength(4);
		for (const r of seVan) expect(r.dura).toBeCloseTo(1.5, 5);
		const entran = rampas.filter((r) => r.valor === 1).map((r) => Math.round(r.dura));
		expect(entran).toEqual([1, 4]);
	});

	test('lo que no se va a oír no se descarga hasta que se sube su volumen', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		await volumenDeLaMusica(page).fill('0');
		await page.evaluate(() => (window.espia.sonidos = []));
		const llegan = () => page.evaluate(() => window.espia.sonidos.length);
		await page.getByLabel('Lugar').selectOption('estacion');
		await expect(subtitulos(page)).toHaveText(['[lluvia en la marquesina]']);
		await page.waitForTimeout(400);
		expect(await llegan()).toBe(1);
		await volumenDeLaMusica(page).fill('60');
		await expect(subtitulos(page).filter({ hasText: 'piano solo' })).toBeVisible();
		expect(await llegan()).toBe(2);
	});

	test('en un lugar de una sola pista, el ajuste de las capas no la hace empezar otra vez', async ({ page }) => {
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		await page.getByLabel('Lugar').selectOption('estacion');
		await expect(subtitulos(page).filter({ hasText: 'piano solo' })).toBeVisible();
		const suenan = () => page.evaluate(() => window.espia.fuentes.length);
		expect(await suenan()).toBe(2);
		await page.getByLabel('Música que crece con las ruedas').uncheck();
		await page.waitForTimeout(400);
		expect(await suenan()).toBe(2);
	});

	test('con poca memoria la música se transmite, sin descodificarla entera', async ({ page }) => {
		const problemas = errores(page);
		await page.addInitScript(espiar);
		await abrir(page, '?memoria=2');
		await arrancar(page);
		await page.evaluate(() => (window.espia.sonidos = []));
		await page.getByLabel('Lugar').selectOption('puerto');
		// Es la pieza entera, y así se presenta.
		await expect(subtitulos(page)).toHaveText([
			'[olas; sirena de niebla a lo lejos]',
			'[música: bandoneón lento]'
		]);
		// Solo el ambiente.
		expect(await page.evaluate(() => window.espia.sonidos.length)).toBe(1);
		const segundo = () => page.evaluate(() => window.espia.transmitida!.currentTime);
		await expect.poll(segundo).toBeGreaterThan(0.2);
		await page.getByLabel('Lugar').selectOption('');
		await expect
			.poll(() => page.evaluate(() => window.espia.transmitida!.getAttribute('src')))
			.toBeNull();
		expect(problemas).toEqual([]);
	});

	test('de vez en cuando se oye algo por encima del ambiente, y en el Modo calma no', async ({ page }) => {
		// Entre uno y otro pasan de 8 a 25 segundos: se adelanta el reloj de la página.
		await page.clock.install();
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		await page.evaluate(() => (window.espia.sonidos = []));
		const sueltos = () => page.evaluate(() => window.espia.fuentes.filter(({ nodo }) => !nodo.loop).length);
		await page.getByLabel('Lugar').selectOption('patio');
		await expect(subtitulos(page)).toHaveText(['[un patio]']);
		await expect.poll(() => page.evaluate(() => window.espia.sonidos.length)).toBe(2);
		// Se dice al poco de llegar, cuando ya se ha leído lo demás.
		await page.clock.fastForward(5000);
		await expect(subtitulos(page)).toHaveText(['[una gota de vez en cuando]']);
		expect(await sueltos()).toBe(0);
		await page.clock.fastForward(21_000);
		await expect.poll(sueltos).toBe(1);
		await page.clock.fastForward(26_000);
		await expect.poll(sueltos).toBe(2);

		await page.getByLabel('Modo calma').check();
		await page.clock.fastForward(26_000);
		await page.clock.fastForward(26_000);
		expect(await sueltos()).toBe(2);
		await page.getByLabel('Lugar').selectOption('');
		await page.getByLabel('Lugar').selectOption('patio');
		await expect(subtitulos(page)).toHaveText(['[un patio]']);
		await page.clock.fastForward(5000);
		await expect(subtitulos(page)).toHaveCount(0);
	});

	test('el dial suena con lo que se lleve puesto, menos en el Modo calma', async ({ page }) => {
		await page.addInitScript(espiar);
		const pedidos: string[] = [];
		page.on('request', (r) => pedidos.push(new URL(r.url()).pathname));
		const delDial = () => pedidos.filter((p) => p.includes('efectos-dial')).length;
		await abrir(page);
		await arrancar(page);
		const largo = await page.evaluate(() => window.espia.sonidos.length);
		/** Lo que dura el archivo del que sale el último sonido: el de serie es uno de prueba, muy corto. */
		const archivo = () => page.evaluate(() => window.espia.fuentes.at(-1)!.nodo.buffer!.duration);

		await page.evaluate(() => window.sonido.motor.dial('sonido_trinquete'));
		await boton(page, 'dial_trinquete').click();
		expect(await archivo()).toBeLessThan(0.2);
		expect(delDial()).toBe(0);

		await page.evaluate(() => window.sonido.motor.dial('sonido_candado'));
		await expect.poll(() => page.evaluate(() => window.espia.sonidos.length)).toBe(largo + 1);
		expect(delDial()).toBe(1);
		await boton(page, 'dial_trinquete').click();
		expect(await archivo()).toBeGreaterThan(1);

		await page.getByLabel('Modo calma').check();
		await boton(page, 'dial_trinquete').click();
		expect(await archivo()).toBeLessThan(0.2);

		// En la tienda se oye el que se prueba, varias veces seguidas, aunque haya otro puesto.
		const antes = await page.evaluate(() => window.espia.fuentes.length);
		await page.evaluate(() => window.sonido.motor.escucharDial('sonido_abaco'));
		expect(await page.evaluate(() => window.espia.fuentes.length)).toBe(antes + 4);
		expect(await archivo()).toBeGreaterThan(1);
		expect(delDial()).toBe(1);
	});
});

test('en el banco de pruebas, los sonidos del juego se oyen uno a uno', async ({ page }) => {
	const problemas = errores(page);
	await page.addInitScript(espiar);
	await abrir(page);
	const suenan = () => page.evaluate(() => window.espia.fuentes.length);
	for (const [i, nombre] of ['lija', 'sonido_abaco', 'El remate de la apertura', 'gaviotas'].entries()) {
		await page.getByRole('button', { name: `Oír ${nombre}, grabación 1` }).click();
		await expect.poll(suenan).toBe(i + 1);
	}
	await page.setViewportSize({ width: 320, height: 700 });
	expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
	const { violations } = await new AxeBuilder({ page }).include('section').analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`)).toEqual([]);
	expect(problemas).toEqual([]);
});

test.describe('cuando no se puede', () => {
	/** El juego sigue: los efectos no suenan, pero escriben su subtítulo, y no sale ningún error. */
	async function jugarEnSilencio(page: Page) {
		const problemas = errores(page);
		await abrir(page);
		await page.getByRole('heading', { level: 1 }).click();
		await page.getByLabel('Lugar').selectOption('puerto');
		await boton(page, 'Caja, 2 de 4').click();
		await boton(page, 'Fallo').click();
		await boton(page, 'Bucle: el Escribano lee').click();
		await boton(page, 'rueda_alineada').click();
		await expect(subtitulos(page)).toHaveText(['[el Escribano lee]', '[la rueda encaja]']);
		await page.waitForTimeout(500);
		expect(problemas).toEqual([]);
	}

	test('sin Opus en WebM se piden los AAC', async ({ page }) => {
		await page.addInitScript(espiar);
		await page.addInitScript(() => {
			const { decodeAudioData } = BaseAudioContext.prototype;
			BaseAudioContext.prototype.decodeAudioData = function (datos: ArrayBuffer) {
				// Los WebM empiezan por estos dos bytes.
				const [a, b] = new Uint8Array(datos);
				if (a === 0x1a && b === 0x45) return Promise.reject(new DOMException('no', 'EncodingError'));
				return decodeAudioData.call(this, datos);
			};
		});
		const pedido = page.waitForRequest('**/audio/prueba/*');
		await abrir(page);
		await page.getByRole('heading', { level: 1 }).click();
		expect(new URL((await pedido).url()).pathname).toBe('/audio/prueba/tic_dial.a71bf137.m4a');
	});

	test('sin ningún formato compatible', async ({ page }) => {
		await page.addInitScript(() => {
			BaseAudioContext.prototype.decodeAudioData = () =>
				Promise.reject(new DOMException('no', 'EncodingError'));
		});
		await jugarEnSilencio(page);
	});

	test('sin permiso para abrir el sonido', async ({ page }) => {
		await page.addInitScript(() => {
			window.AudioContext = class {
				constructor() {
					throw new DOMException('no', 'NotSupportedError');
				}
			} as unknown as typeof AudioContext;
		});
		await jugarEnSilencio(page);
	});

	test('sin altavoces: el contexto no arranca nunca y no contesta', async ({ page }) => {
		await page.addInitScript(() => {
			window.AudioContext = class extends AudioContext {
				constructor() {
					super();
					void super.suspend();
				}
				override get state() {
					return 'suspended' as const;
				}
				override resume() {
					return new Promise<void>(() => {});
				}
			};
		});
		const problemas = errores(page);
		await abrir(page);
		await page.getByRole('heading', { level: 1 }).click();
		await boton(page, 'rueda_alineada').click();
		await expect(subtitulos(page)).toHaveText(['[la rueda encaja]']);
		expect(problemas).toEqual([]);
	});

	test('si un archivo no existe, ese no suena y los demás sí', async ({ page }) => {
		const problemas = errores(page);
		await page.addInitScript(espiar);
		await abrir(page);
		await arrancar(page);
		const pedidos = Promise.all([
			page.waitForResponse('**/no-existe.webm'),
			page.waitForResponse('**/no-existe.webm')
		]);
		await page.getByLabel('Lugar').selectOption('perdido');
		await pedidos;
		// No está en ningún paquete: no suena, pero el subtítulo avisa igual a quien juega.
		await boton(page, 'linterna').click();
		await boton(page, 'rueda_alineada').click();
		await expect(subtitulos(page)).toHaveText(['[llega la inspectora]', '[la rueda encaja]']);
		expect(await page.evaluate(() => window.espia.fuentes.length)).toBe(1);
		expect(problemas).toEqual([]);
	});
});

test('en el juego, el primer clic arranca el motor y pide los efectos, y la M los calla', async ({ page }) => {
	const problemas = errores(page);
	await page.addInitScript(espiar);
	const pedidos: string[] = [];
	page.on('request', (r) => pedidos.push(new URL(r.url()).pathname));
	const audios = () => pedidos.filter((p) => p.startsWith('/audio/')).join(' ');
	const suenan = () => page.evaluate(() => window.espia.fuentes.length);
	/** Al ajustar la mezcla se ponen cinco volúmenes, los cuatro buses y el general, y solo callado hay uno a cero. */
	const callado = () => page.evaluate(() => window.espia.rampas.slice(-5).some((r) => r.valor === 0));

	await page.goto('/');
	const empezar = page.getByRole('link', { name: 'Empezar el golpe' });
	await expect(empezar).toBeVisible();
	await page.waitForTimeout(300);
	expect(await page.evaluate(() => window.espia.contextos.length)).toBe(0);
	expect(audios()).toBe('');

	await page.getByRole('heading', { level: 1 }).click();
	await expect.poll(() => estado(page)).toBe('running');
	// Los de la caja esperan a la primera caja, y los del dial, a que se compre uno. Lo último, lo que tarda en oírse.
	await expect.poll(audios).toMatch(
		/^\/audio\/comun_efectos-interfaz\.\w+\.webm \/audio\/comun_ambiente-plano\.\w+\.webm \/audio\/comun_musica-portada\.\w+\.webm \/audio\/comun_ambiente-plano-sueltos\.\w+\.webm$/
	);
	await expect.poll(suenan).toBe(2);
	const subtitulo = page.getByTestId('subtitulos-de-sonido');
	await expect(subtitulo).toContainText('[música: piano, contrabajo y trompeta con sordina]');
	// En un móvil van en una franja fina, abajo del todo: lo que se pega al borde la deja libre. Si dos no caben en una
	// fila, como el de la música con otro, el segundo sube: es mejor que esconderlo.
	const franja = () =>
		page.evaluate(() => {
			const alto = getComputedStyle(document.documentElement).getPropertyValue('--banda-sonido');
			const lista = document.querySelector('.subtitulos-de-sonido')!;
			return { alto, sube: innerHeight - (lista.firstElementChild ?? lista).getBoundingClientRect().top };
		});
	expect((await franja()).alto).toBe('');
	const antes = page.viewportSize()!;
	await page.setViewportSize({ width: 390, height: 844 });
	const { alto, sube } = await franja();
	expect(alto).toBe('1.75rem');
	expect(sube).toBeLessThanOrEqual(28);
	await page.setViewportSize(antes);

	// Un diálogo no los tapa: van en la capa de encima, y suben cuando se abre.
	const lista = page.locator('.subtitulos-de-sonido:popover-open');
	await expect(lista).toHaveCount(1);
	await lista.evaluate((ul) =>
		ul.addEventListener('beforetoggle', () => {
			ul.dataset.conDialogo = String(document.querySelector('dialog[open]') !== null);
		})
	);
	await page.keyboard.press('?');
	await expect(page.getByRole('dialog')).toBeVisible();
	await expect(lista).toHaveAttribute('data-con-dialogo', 'true');
	await page.keyboard.press('Escape');

	await page.keyboard.press('m');
	await expect.poll(callado).toBe(true);
	await page.keyboard.press('m');
	await expect.poll(callado).toBe(false);

	await empezar.click();
	await expect.poll(suenan).toBeGreaterThan(2);
	expect(problemas).toEqual([]);
});

/** Los bucles que han empezado, por lo que dura cada uno. */
const buclesDe = (page: Page) =>
	page.evaluate(() =>
		window.espia.fuentes
			.filter(({ nodo }) => nodo.loop && nodo.buffer)
			.map(({ nodo }) => Number((nodo.loopEnd - nodo.loopStart).toFixed(3)))
	);

/** Lo que tiene que sonar en un lugar: el ambiente y, a la vez, sus capas. */
const suenanEn = (lugar: string, [ambiente, musica]: readonly [number, number]) => {
	const { base, armonia, melodia } = MANIFIESTO.lugares[lugar]!.musica!.capas!;
	const capas = [base, armonia, melodia].filter((a) => a !== undefined);
	return {
		bucles: [ambiente, ...capas.map(() => musica)],
		archivos: [`/audio/${lugar}_ambiente`, ...capas.map((a) => a.webm.split('.')[0]!), `/audio/${lugar}_sueltos`]
	};
};

test('en el juego, cada sitio tiene su música, y se aparta al leer', async ({ page }) => {
	test.setTimeout(150_000);
	const problemas = errores(page);
	await entrarCon(page, partidaEnLaParada(2, 'Rosa'));
	await page.addInitScript(espiar);
	const pedidos: string[] = [];
	page.on('request', (r) => pedidos.push(new URL(r.url()).pathname));
	const bucles = () => buclesDe(page);
	/** Los volúmenes de la última mezcla, si la ha habido después de `olvidar`: general, música, ambiente… */
	const mezcla = () => page.evaluate(() => window.espia.rampas.slice(-5).map((r) => Number(r.valor.toFixed(3))));
	const olvidar = () => page.evaluate(() => void (window.espia.rampas = []));

	// La portada, con el ambiente del despacho y el tema del juego.
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible();
	await page.getByRole('heading', { level: 1 }).click();
	await expect.poll(bucles).toEqual([32, 66.667]);

	// Un diálogo es para leer: la música baja 8 dB, y lo demás se queda igual. Al cerrarlo, vuelve.
	await olvidar();
	await page.keyboard.press('?');
	await expect(page.getByRole('dialog')).toBeVisible();
	await expect.poll(mezcla).toEqual([0.64, 0.143, 0.25, 0.64, 0.36]);
	await page.keyboard.press('Escape');
	await expect.poll(mezcla).toEqual([0.64, 0.36, 0.25, 0.64, 0.36]);

	// En los ajustes sigue la que había, sin volver a empezar, y al volver también.
	const empezados = () => page.evaluate(() => window.espia.fuentes.filter(({ nodo }) => nodo.loop).length);
	await page.getByRole('link', { name: 'Ajustes', exact: true }).click();
	await expect(page.getByRole('heading', { name: 'Ajustes', level: 1 })).toBeVisible();
	await page.goBack();
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible();
	expect(await empezados()).toBe(2);

	// En el despacho, la misma.
	await page.goto('/plano');
	await page.getByRole('heading', { level: 1 }).click();
	await expect.poll(bucles).toEqual([32, 66.667]);

	// Con sitio, una parada cerrada enseña su ficha al lado del plano, y no se sale de él.
	await page.setViewportSize({ width: 1100, height: 800 });
	// En cada parada, la suya: la del despacho se apaga y se suelta. El Archivo tiene la misma en sus dos salas.
	for (const [parada, nombre, duraciones] of [
		[2, 'Mercado de Pesos y Medidas', [34, 67.5]],
		[3, 'Calle de los Oficios', [36, 67.2]],
		[4, 'Cocheras del Tranvía', [36, 64]],
		[5, 'El Puerto', [35, 64]],
		[6, 'El Archivo Municipal', [36, 66]],
		[7, 'La Jefatura', [34, 62.5]],
		[8, 'Casino Oriente', [36, 64]],
		[9, 'El Ayuntamiento', [36, 65]],
		[10, 'Gran Hotel Continental', [36, 64]],
		[11, 'Correos y Telégrafos', [36, 64]],
		[12, 'Barrio de los Gremios', [36, 64]],
		[13, 'La Torre del Reloj', [36, 64]],
		[14, 'La Maqueta', [36, 64]],
		[15, 'La Conservera del Muelle', [36, 64]]
	] as const) {
		await page.goto('/plano');
		await page.getByRole('heading', { level: 1 }).click();
		pedidos.length = 0;
		await page.getByRole('link', { name: `Parada ${parada}: ${nombre}` }).click();
		const suyo = suenanEn(`p${String(parada).padStart(2, '0')}`, duraciones);
		await expect.poll(bucles, { timeout: 15_000 }).toEqual(suyo.bucles);
		const deLaParada = () => pedidos.filter((p) => p.startsWith('/audio/p')).map((p) => p.split('.')[0]);
		await expect.poll(deLaParada).toEqual(suyo.archivos);
	}
	expect(problemas).toEqual([]);
});

test('el Banco Central tiene su música, y la cámara, otra', async ({ page }) => {
	test.setTimeout(120_000);
	const problemas = errores(page);
	await entrarCon(page, partidaEnLaParada(16, 'Rosa', { fases: 5 }));
	await page.addInitScript(espiar);
	await page.goto('/distrito/banco');
	const saltar = page.getByRole('button', { name: 'Saltar la escena' });
	await expect(page.getByRole('dialog', { name: 'La puerta redonda' })).toBeVisible();
	await page.keyboard.press('Shift');
	await saltar.click();
	// Primero, la escena de la cámara: un piano solo, sin ambiente.
	await expect(page.getByRole('dialog', { name: 'La cámara' })).toBeVisible();
	await expect.poll(async () => (await buclesDe(page)).at(-1), { timeout: 15_000 }).toBe(70);
	await saltar.click();
	await page.getByRole('dialog', { name: '¿Saltar el final' }).getByRole('button', { name: 'Saltar la escena' }).click();
	// Al acabar, lo de la parada.
	const { bucles } = suenanEn('banco', [36, 64]);
	await expect.poll(async () => (await buclesDe(page)).slice(-bucles.length), { timeout: 15_000 }).toEqual(bucles);
	expect(problemas).toEqual([]);
});

test('al llegar al plano con llaves oxidadas suena una, y solo la primera vez', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa', { haceDias: 9 }));
	const subtitulo = page.getByTestId('subtitulos-de-sonido').getByText('[llave oxidada]');
	await page.getByRole('heading', { level: 1 }).click();
	await expect(subtitulo).toBeVisible();
	await expect(subtitulo).toHaveCount(0);
	await page.getByRole('link', { name: 'Parada 2: Mercado de Pesos y Medidas' }).click();
	await expect(page).toHaveURL(/\/distrito\/2$/);
	await page.goBack();
	await expect(page).toHaveURL(/\/plano$/);
	await page.waitForTimeout(2000);
	await expect(subtitulo).toHaveCount(0);
});

test('al quitarle el óxido a una llave se oye la lija, y si se falla, no', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(2, 'Rosa', { haceDias: 9 }), '/repaso');
	const lija = page.getByTestId('subtitulos-de-sonido').getByText('[lija: la llave brilla]');
	const jugador = new Jugador(page, 0, 1);
	await jugador.contestar(false);
	await seExplica(page);
	await page.waitForTimeout(600);
	await expect(lija).toHaveCount(0);
	await jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/).click();
	await jugador.contestar(true);
	await expect(lija).toBeVisible();
});
