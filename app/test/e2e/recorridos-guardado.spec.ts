// Lo que se guarda de una partida, mirado desde fuera (plan 7.6.4): recargar a mitad de una caja (E2E-05), llevársela a
// otro navegador (E2E-06), encontrarla dañada (E2E-07) y abrir el juego con el modo de color ya elegido (E2E-08). El
// almacén por dentro está en `partidas.spec.ts`, y el primer fotograma, en `tema.spec.ts`.
import { readFile } from 'node:fs/promises';
import { readFileSync } from 'node:fs';
import { expect, firefox, test, type Page } from '@playwright/test';
import {
	archivo_de_partida,
	importar_partida,
	Motor,
	type VistaPartida
} from '../../src/lib/nucleo/generado/nucleo.js';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, seExplica, sinConsejos } from './recorrido.ts';

const CAJA = { parada: 2, id: '02-mercado-de-pesos-y-medidas/especias', ruta: '/distrito/2/caja/especias' } as const;

// ---------------------------------------------------------------------------------------------
// Lo guardado, leído por el núcleo de verdad
// ---------------------------------------------------------------------------------------------

const contenido = new URL('../../static/contenido/', import.meta.url);
const textoDe = (ruta: string) => readFileSync(new URL(ruta, contenido), 'utf8');

/** El núcleo con esa partida puesta y los retos de las primeras paradas, sin navegador. */
function motorCon(partida: string): Motor {
	const indice = textoDe('indice.json');
	const motor = new Motor(indice, partida, 1n);
	const { distritos } = JSON.parse(indice) as {
		distritos: { parada: number | 'banco'; archivos?: { ruta: string }[] }[];
	};
	const suyos = distritos.filter((d) => d.parada !== 'banco' && d.parada <= CAJA.parada);
	for (const { ruta } of suyos.flatMap((d) => d.archivos ?? [])) motor.cargar_distrito(textoDe(ruta));
	return motor;
}

function vistaDe(partida: string): VistaPartida {
	const motor = motorCon(partida);
	const vista = motor.vista();
	motor.free();
	return vista;
}

interface Ficha {
	partida: string;
	/** Cuándo se guardó. */
	guardada: number;
	copia?: { partida: string; guardada: number };
}

/** Lo que hay guardado de la partida activa; si aún no se ha abierto ninguna, de la única que haya. */
const guardada = (page: Page) =>
	page.evaluate(
		() =>
			new Promise<Ficha>((listo, falla) => {
				const abrir = indexedDB.open('revientacajas');
				abrir.onerror = () => falla(abrir.error);
				abrir.onsuccess = () => {
					const base = abrir.result;
					const { activa } = JSON.parse(localStorage.getItem('rc.ajustes.v1') ?? '{}') as { activa?: string };
					const cual = activa ? `partidas/${activa}` : IDBKeyRange.bound('partidas/', 'partidas/\uffff');
					const pedido = base.transaction('juego').objectStore('juego').get(cual);
					pedido.onerror = () => falla(pedido.error);
					pedido.onsuccess = () => {
						base.close();
						if (pedido.result) listo(pedido.result as Ficha);
						else falla(new Error('No hay ninguna partida guardada'));
					};
				};
			})
	);

/** Lo que importa de una caja a medias. */
interface Medias {
	/** Las cuentas se ven siempre, también con el resultado delante. */
	cuentas: { bolsa: number; monedas: number; alarmas: number; alineadas: number; enEspera: number };
	/** La rueda que toca. `razones`: las que ofrece el Escribano, si solo falta decir por qué. */
	rueda: { cual: number; reto: string; pistas: number; silenciador: boolean; razones: number };
}

function medias({ en_juego, monedas }: VistaPartida): Medias {
	const caja = en_juego?.cerradura;
	if (caja?.tipo !== 'Ruedas' || !caja.reto || !caja.rueda) throw new Error('No hay ninguna caja a medias');
	const cuantas = (estado: string) => caja.ruedas.filter((r) => r.estado === estado).length;
	return {
		cuentas: {
			bolsa: caja.bolsa,
			monedas,
			alarmas: caja.pilotos ?? 0,
			alineadas: cuantas('Alineada'),
			enEspera: cuantas('EnEspera')
		},
		rueda: {
			cual: caja.rueda,
			reto: caja.reto.titulo,
			pistas: caja.tuerto?.abiertas.length ?? 0,
			silenciador: caja.silenciador === 'puesto',
			razones: caja.turno.porque?.length ?? 0
		}
	};
}

/** Lo mismo, leído de la pantalla. */
const enPantalla = (page: Page) =>
	page.evaluate(() => {
		const todos = (cual: string) => [...document.querySelectorAll(cual)];
		const texto = (cual: string) => todos(cual)[0]?.textContent?.trim() ?? '';
		/** El primer número: «Alarmas: 1 de 3» es 1, y «Monedas 1.250», 1250. */
		const cifra = (cual: string) => Number(/\d[\d.]*/.exec(texto(cual))?.[0].replace('.', ''));
		const respuesta = document.querySelector('.respuesta')?.cloneNode(true) as Element | undefined;
		// Se ofrecen según lo que se lleve pensando desde que se entró: no son de la partida.
		for (const pasajero of respuesta?.querySelectorAll('.oferta, .atajo') ?? []) pasajero.remove();
		return {
			preguntando: todos('.respuesta .botones').length > 0,
			visto: {
				cuentas: {
					bolsa: cifra('[data-testid="bolsa"]'),
					monedas: cifra('[data-testid="monedas"]'),
					alarmas: cifra('[data-testid="alarmas"]'),
					alineadas: cifra('[data-testid="ruedas"] p'),
					enEspera: todos('[data-testid="ruedas"] .espera').length
				},
				rueda: {
					cual: Number(/Rueda (\d+) de/.exec(texto('header'))?.[1]),
					reto: texto('#titulo-reto'),
					pistas: todos('.respuesta .pista').length,
					silenciador: /Silenciador puesto:/.test(texto('.respuesta')),
					razones: todos('.razones button').length
				}
			},
			/** El enunciado, las opciones en su orden y las pistas, tal cual. */
			pregunta: respuesta?.textContent?.replace(/\s+/g, ' ').trim()
		};
	});

// ---------------------------------------------------------------------------------------------
// E2E-05. Recargar en puntos al azar
// ---------------------------------------------------------------------------------------------

test.describe('a mitad de una caja', () => {
	test.beforeEach(async ({ page }) => {
		await page.emulateMedia({ reducedMotion: 'reduce' });
		page.on('pageerror', (e) => {
			throw e;
		});
	});

	/** Entra en la hucha del Mercado, sin empezar: cuatro ruedas, tres alarmas y con el Tuerto delante. */
	async function entrar(page: Page): Promise<Jugador> {
		await sinEscenas(page);
		await entrarCon(page, partidaEnLaParada(CAJA.parada, 'Rosa'), `${CAJA.ruta}/rueda/1`);
		await expect(page.locator('#titulo-reto')).toBeVisible();
		return new Jugador(page, 2);
	}

	/** Números al azar que salen siempre igual con la misma semilla (mulberry32). */
	const deSemilla = (semilla: number) => () => {
		semilla = (semilla + 0x6d2b79f5) | 0;
		let t = Math.imul(semilla ^ (semilla >>> 15), 1 | semilla);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
	};

	/** Con una sola «bien» y cuatro ruedas, la caja no se abre nunca. */
	const ACCIONES = ['pista', 'pista', 'silenciador', 'bien', 'mal', 'noLoSe'] as const;
	type Accion = (typeof ACCIONES)[number];
	const PUNTOS = 4;

	const seguir = (jugador: Jugador) => jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/);

	/** Hace una cosa en la rueda que hay y dice cómo se sabe, en lo guardado, que ya está apuntada. */
	async function hacer(page: Page, jugador: Jugador, que: Accion, pasarDeRueda: boolean) {
		const { visto } = await enPantalla(page);
		if (que === 'pista') {
			await jugador.boton('Pedir pista al Tuerto').click();
			await page.locator('ol > li').getByRole('button', { name: /^(Usar|Ver) / }).click();
			await expect(page.locator('.respuesta .pista')).toHaveCount(visto.rueda.pistas + 1);
			return () => true;
		}
		if (que === 'silenciador') {
			await jugador.boton('Pedir pista al Tuerto').click();
			await jugador.boton('Comprar un silenciador por 30').click();
			await jugador.boton('Poner el silenciador').click();
			await expect(page.getByText('Silenciador puesto:')).toBeVisible();
			return () => true;
		}
		if (que === 'noLoSe') await jugador.boton('No lo sé todavía').click();
		else await jugador.contestar(que === 'bien');
		const porque = page.getByRole('heading', { name: 'Dígame por qué' });
		await expect(porque.or(page.locator('#titulo-resultado'))).toBeVisible();
		// Con la respuesta dada y sin decir por qué también se puede ir la luz.
		if (await porque.isVisible()) return ({ rueda }: Medias) => rueda.razones > 0;
		if (pasarDeRueda) await seguir(jugador).click();
		return ({ rueda }: Medias) => rueda.reto !== visto.rueda.reto && rueda.razones === 0;
	}

	for (const semilla of [5, 28, 36]) {
		test(`recargar en ${PUNTOS} puntos al azar no pierde nada (semilla ${semilla})`, async ({ page }) => {
			const jugador = await entrar(page);
			const azar = deSemilla(semilla);
			const quedan: Accion[] = [...ACCIONES];
			for (let punto = 1; punto <= PUNTOS; punto++) {
				const [que] = quedan.splice(Math.floor(azar() * quedan.length), 1) as [Accion];
				const pasarDeRueda = que !== 'pista' && que !== 'silenciador' && azar() < 0.5;
				const donde = `semilla ${semilla}, punto ${punto}: ${que}${pasarDeRueda ? ' y pasar de rueda' : ''}`;
				await test.step(donde, async () => {
					const { guardada: antesDe } = await guardada(page);
					const apuntada = await hacer(page, jugador, que, pasarDeRueda);

					// Se guarda solo, como mucho cada medio segundo. Lo guardado es lo que se ve.
					let dicho: Medias | undefined;
					await expect(async () => {
						const ficha = await guardada(page);
						expect(ficha.guardada).toBeGreaterThan(antesDe);
						dicho = medias(vistaDe(ficha.partida));
						expect(apuntada(dicho)).toBe(true);
						const { visto, preguntando } = await enPantalla(page);
						expect(visto.cuentas).toEqual(dicho.cuentas);
						if (preguntando) expect(visto.rueda).toEqual(dicho.rueda);
					}, donde).toPass({ timeout: 10_000 });
					const antes = await enPantalla(page);

					await page.reload();
					await expect(async () => {
						expect((await enPantalla(page)).visto).toEqual(dicho);
					}, `${donde}, al recargar`).toPass({ timeout: 10_000 });
					// La misma pregunta, con las opciones en el mismo orden.
					if (antes.preguntando) expect((await enPantalla(page)).pregunta, donde).toBe(antes.pregunta);
				});
				// Se puede seguir por donde se iba.
				const razones = page.locator('.razones button');
				if (await razones.first().isVisible()) {
					await razones.first().click();
					await seguir(jugador).click();
					await expect(jugador.boton('Probar combinación')).toBeVisible();
				}
			}
		});
	}

	test('recargar con todas las ruedas puestas y la manivela sin girar no pierde el botín', async ({ page }) => {
		const jugador = await entrar(page);
		const manivela = jugador.boton('Girar la manivela');
		for (let rueda = 1; rueda <= 4; rueda++) {
			await jugador.contestar(true);
			await seExplica(page);
			if (rueda < 4) await jugador.boton('Siguiente rueda').click();
		}
		await expect(manivela).toBeVisible();
		await expect
			.poll(async () => vistaDe((await guardada(page)).partida).en_juego?.abierta, { timeout: 10_000 })
			.toBe(true);
		const { monedas, en_juego } = vistaDe((await guardada(page)).partida);
		const resumen = en_juego?.cerradura.tipo === 'Ruedas' ? en_juego.cerradura.resumen : null;
		if (!resumen) throw new Error('La caja abierta no tiene resumen');

		await page.reload();
		await page.waitForURL(`**${CAJA.ruta}/resumen`);
		await expect(page.getByRole('heading', { level: 1, name: 'Caja abierta' })).toBeVisible();
		await expect(page.getByText(`Botín de la caja: ${resumen.cobro.bolsa + resumen.cobro.prima} monedas`)).toBeVisible();
		// Cobrado, y una sola vez.
		await page.reload();
		await expect(page.getByRole('heading', { level: 1, name: 'Caja abierta' })).toBeVisible();
		expect(vistaDe((await guardada(page)).partida).monedas).toBe(monedas);
	});

	// ---------------------------------------------------------------------------------------------
	// E2E-06. De Chromium a Firefox
	// ---------------------------------------------------------------------------------------------

	test('una caja a medias se exporta en Chromium y se sigue en Firefox', async ({ page, browserName, baseURL }) => {
		test.skip(browserName !== 'chromium', 'Ya usa los dos navegadores: basta con hacerlo una vez');
		test.setTimeout(40_000);
		const jugador = await entrar(page);
		await jugador.contestar(true);
		await seExplica(page);
		await seguir(jugador).click();
		await jugador.boton('Pedir pista al Tuerto').click();
		await jugador.boton('Usar el estetoscopio').click();
		await expect(page.locator('.respuesta .pista')).toHaveCount(1);
		await jugador.boton('Cerrar las pistas').click();
		const aqui = await enPantalla(page);
		await expect(async () => {
			expect(medias(vistaDe((await guardada(page)).partida))).toEqual(aqui.visto);
		}).toPass({ timeout: 10_000 });

		await page.goto('/ajustes/datos');
		const bajada = page.waitForEvent('download');
		await page.getByRole('button', { name: 'Exportar progreso' }).click();
		const archivo = await (await bajada).path();
		expect(medias(vistaDe(importar_partida(await readFile(archivo, 'utf8')).partida))).toEqual(aqui.visto);

		const otro = await firefox.launch();
		try {
			const contexto = await otro.newContext({ baseURL, locale: 'es-ES', reducedMotion: 'reduce' });
			const nueva = await contexto.newPage();
			await sinConsejos(nueva);
			await nueva.goto('/');
			await importar(nueva, archivo);
			await nueva.getByRole('link', { name: 'Seguir el golpe' }).click();
			await expect(nueva.locator('#titulo-reto')).toBeVisible();
			await expect(async () => expect(await enPantalla(nueva)).toEqual(aqui)).toPass({ timeout: 5000 });
			// Y no es una foto: allí se sigue jugando.
			await new Jugador(nueva, 2).contestar(true);
			await seExplica(nueva);
			await expect(nueva.getByText('Ruedas alineadas: 2 de 4')).toBeVisible();
		} finally {
			await otro.close();
		}
	});
});

/** Las escenas que toquen se saltan solas: aquí no se viene a leerlas. */
async function sinEscenas(page: Page) {
	const escena = page.getByRole('button', { name: 'Saltar la escena' });
	await page.addLocatorHandler(escena, () => escena.click(), { noWaitAfter: true });
}

/** «Importar progreso», con un archivo o con su texto, y hasta la portada. */
async function importar(page: Page, archivo: string | Buffer) {
	const elegir = page.waitForEvent('filechooser');
	await page.getByRole('button', { name: 'Importar progreso' }).click();
	await (await elegir).setFiles(
		typeof archivo === 'string'
			? archivo
			: { name: 'partida.json', mimeType: 'application/json', buffer: archivo }
	);
	const dialogo = page.getByRole('dialog', { name: 'Importar progreso' });
	await expect(dialogo).toContainText('Partida de Rosa');
	await dialogo.getByRole('button', { name: 'Importar progreso' }).click();
	await expect(dialogo).toBeHidden();
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible();
}

// ---------------------------------------------------------------------------------------------
// E2E-07. Una partida dañada
// ---------------------------------------------------------------------------------------------

test.describe('una partida dañada', () => {
	test.beforeEach(async ({ page }) => {
		await page.emulateMedia({ reducedMotion: 'reduce' });
		await sinEscenas(page);
	});

	/** Una partida con la hucha del Mercado ya empezada, para que «Seguir el golpe» lleve derecho a una rueda. */
	function conLaCajaEmpezada(): string {
		const motor = motorCon(importar_partida(partidaEnLaParada(CAJA.parada, 'Rosa')).partida);
		motor.despachar({ tipo: 'EmpezarCaja', parada: CAJA.parada, caja: CAJA.id }, 29_500_000);
		const texto = archivo_de_partida(motor.exportar());
		motor.free();
		return texto;
	}

	/**
	 * Deja a la mitad lo guardado, como si el equipo se hubiera apagado al escribirlo. Desde una pantalla que no abre la
	 * partida: si no, el juego la volvería a guardar entera al salir.
	 */
	async function danar(page: Page, partida: string, { conCopia }: { conCopia: boolean }) {
		await entrarCon(page, partida, '/dev/partidas');
		await expect(page.getByRole('button', { name: 'Abrir' })).toHaveCount(1);
		await page.evaluate(
			(conCopia) =>
				new Promise<void>((listo, falla) => {
					const abrir = indexedDB.open('revientacajas');
					abrir.onerror = () => falla(abrir.error);
					abrir.onsuccess = () => {
						const base = abrir.result;
						const trato = base.transaction('juego', 'readwrite');
						const cajon = trato.objectStore('juego');
						const todas = IDBKeyRange.bound('partidas/', 'partidas/\uffff');
						const claves = cajon.getAllKeys(todas);
						const fichas = cajon.getAll(todas);
						fichas.onsuccess = () => {
							const { partida, guardada } = fichas.result[0] as Ficha;
							const rota: Ficha = { partida: partida.slice(0, partida.length / 2), guardada };
							if (conCopia) rota.copia = { partida, guardada };
							cajon.put(rota, claves.result[0]!);
						};
						trato.onabort = () => falla(trato.error);
						trato.oncomplete = () => {
							base.close();
							listo();
						};
					};
				}),
			conCopia
		);
	}

	const problema = (page: Page) =>
		page.getByRole('alert').filter({ hasText: 'Esta partida guardada no se puede leer' });

	/** De la portada a la rueda que esperaba, y una respuesta. */
	async function seguirJugando(page: Page) {
		await page.getByRole('link', { name: 'Seguir el golpe' }).click();
		await expect(page.getByText('Ruedas alineadas: 0 de 4')).toBeVisible();
		await new Jugador(page, 2).contestar(true);
		await seExplica(page);
		await expect(page.getByText('Ruedas alineadas: 1 de 4')).toBeVisible();
	}

	test('sin ninguna copia, en «¿Quién juega?» se importa la exportada y se sigue', async ({ page }) => {
		const partida = conLaCajaEmpezada();
		await danar(page, partida, { conCopia: false });
		await page.goto('/partidas');
		await expect(page.getByText('Dañada', { exact: true })).toBeVisible();
		await expect(problema(page)).toContainText('Si tienes una copia exportada, impórtala.');
		await expect(page.getByRole('button', { name: 'Recuperar la última copia buena' })).toHaveCount(0);

		await importar(page, Buffer.from(partida));
		await seguirJugando(page);
		// La dañada no se ha tocado: se borra a mano, si se quiere.
		await page.goto('/partidas');
		await expect(page.getByRole('radio')).toHaveCount(2);
		await expect(page.getByText('Dañada', { exact: true })).toBeVisible();
	});

	test('con la copia automática, se recupera de un clic y se sigue', async ({ page }) => {
		await danar(page, conLaCajaEmpezada(), { conCopia: true });
		await page.goto('/partidas');
		await expect(problema(page)).toContainText('Hay una copia buena de');
		await page.getByRole('button', { name: 'Recuperar la última copia buena' }).click();
		await expect(problema(page)).toHaveCount(0);
		await page.getByRole('button', { name: 'Jugar como Rosa' }).click();
		await seguirJugando(page);
	});

	for (const [ruta, pantalla] of [
		['/', 'la portada'],
		['/plano', 'el plano']
	] as const) {
		test(`desde ${pantalla} se llega a «Importar progreso»`, async ({ page }) => {
			await danar(page, conLaCajaEmpezada(), { conCopia: false });
			await page.goto(ruta);
			await expect(page.getByRole('heading', { name: /^No se ha podido abrir (el juego|tu partida)$/ })).toBeVisible();

			// FALLO DEL JUEGO, sin arreglar: el plan (4.11.6, P28-4) pide aquí «Importar progreso» y «Empezar de cero», y solo
			// hay «Volver a intentarlo», que vuelve a fallar. La portada (`src/routes/+page.svelte`, el `{:else if error}`) no
			// pinta su menú con un error, y es el que lleva a `/partidas`; las demás pantallas (`src/routes/(juego)/+layout.svelte`)
			// solo mandan a la portada. A `/partidas`, donde sí se arregla, no se llega sin escribir la dirección.
			test.fail(true, 'Con la última partida dañada, la portada no deja salir');
			const salida = page
				.getByRole('button', { name: 'Importar progreso' })
				.or(page.locator('main a[href="/partidas"]'));
			await expect(salida.first()).toBeVisible({ timeout: 3000 });
		});
	}
});

// ---------------------------------------------------------------------------------------------
// E2E-08. El primer pintado ya es del modo elegido
// ---------------------------------------------------------------------------------------------

test.describe('sin destello', () => {
	/** El fondo (`--esmalte`) de cada modo, como lo devuelve `getComputedStyle`. */
	const FONDO = { noche: 'rgb(22, 51, 44)', dia: 'rgb(216, 228, 220)' } as const;

	for (const { elegido, sistema, tema } of [
		{ elegido: 'Noche', sistema: 'light', tema: 'noche' },
		{ elegido: 'Día', sistema: 'dark', tema: 'dia' },
		{ elegido: 'Como el sistema', sistema: 'dark', tema: 'noche' },
		{ elegido: 'Como el sistema', sistema: 'light', tema: 'dia' }
	] as const) {
		const comoEs = sistema === 'dark' ? 'oscuro' : 'claro';
		const sale = tema === 'dia' ? 'día' : 'noche';
		test(`con «${elegido}» y el sistema en ${comoEs}, lo primero que se pinta es de ${sale}`, async ({ page }) => {
			await page.emulateMedia({ colorScheme: sistema });
			await page.goto('/ajustes/aspecto');
			const modos = page.getByRole('radiogroup', { name: 'Modo de color' });
			// Antes se pone el contrario: así lo que se ve después es lo elegido, y no lo de serie.
			await modos.getByRole('radio', { name: tema === 'noche' ? 'Día' : 'Noche' }).check();
			await expect(page.locator('html')).toHaveAttribute('data-tema', tema === 'noche' ? 'dia' : 'noche');
			await modos.getByRole('radio', { name: elegido }).check();
			await expect(page.locator('html')).toHaveAttribute('data-tema', tema);

			// A partir de aquí la app no llega nunca: si el color está bien, no lo ha puesto ella.
			await page.route('**/_app/**/*.js', (ruta) => ruta.abort());
			await page.addInitScript(() => {
				document.addEventListener('DOMContentLoaded', () => {
					const raiz = document.documentElement;
					const alPintar = { tema: raiz.dataset.tema, fondo: getComputedStyle(raiz).backgroundColor };
					Object.assign(window, { alPintar });
				});
			});
			await page.goto('/');
			expect(await page.evaluate(() => Reflect.get(window, 'alPintar') as unknown)).toEqual({
				tema,
				fondo: FONDO[tema]
			});
			await expect(page.locator('main')).toHaveCount(0);
		});
	}
});
