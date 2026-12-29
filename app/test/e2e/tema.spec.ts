// Pruebas del tema y la accesibilidad (spike S8) en Chromium, Firefox y WebKit.
//
// Los criterios de la tabla 6.13 del plan maestro, uno por bloque:
// 1. Sin destello: con «Día» guardado y el sistema en oscuro (y al revés), el primer fotograma
//    que pinta el navegador ya es del modo guardado.
// 2. Axe sin violaciones (WCAG 2.2 A y AA, y buenas prácticas) en noche y en día.
// 3. Texto al 200 % sin cortes: nada recortado ni desbordado a 1280 px y a 390 px de ancho.
// 4. Foco visible en todo: se recorre cada pantalla con Tab y cada pieza enfocada enseña el anillo.
// Y además, que los ajustes se aplican, se guardan y siguen al sistema.
//
// Los contrastes de tokens.toml no se prueban aquí: los comprueba `cargo xtask tokens` (en Rust)
// y axe los vuelve a medir sobre la página real.

import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';

const CLAVE = 'rc.ajustes.v1';

/** El fondo (`--esmalte`) de cada modo, como lo devuelve `getComputedStyle`. */
const FONDO = { noche: 'rgb(22, 51, 44)', dia: 'rgb(216, 228, 220)' } as const;

/** Las pantallas que se revisan. `/` y el reto necesitan el núcleo (WASM), y esperan a que se cargue. */
const PANTALLAS = [
	{ ruta: '/', lista: 'main[data-listo] a[href="/bienvenida"]' },
	{ ruta: '/ajustes/aspecto', lista: 'h2#titulo-seccion' },
	{ ruta: '/ajustes/lectura', lista: 'h2#titulo-seccion' },
	{ ruta: '/ajustes/movimiento', lista: 'h2#titulo-seccion' },
	{ ruta: '/ajustes/accesibilidad', lista: 'h2#titulo-seccion' },
	{ ruta: '/ajustes/datos', lista: 'h2#titulo-seccion' },
	{ ruta: '/partidas', lista: '.pared' },
	{ ruta: '/creditos', lista: 'h1' },
	{ ruta: '/privacidad', lista: 'h1' },
	{ ruta: '/dev/tema', lista: 'h1' },
	{ ruta: '/bienvenida', lista: 'form, main input' },
	{ ruta: '/dev/reto/R00.9', lista: '#titulo-reto' }
] as const;

type Bloque = Record<string, Record<string, unknown>>;

/**
 * Deja guardados unos ajustes antes de que la página ejecute nada, como si la persona los hubiera
 * elegido en otra visita. Solo la primera vez: si la prueba cambia algo y recarga, se respeta.
 */
async function guardarAntes(page: Page, equipo: Bloque) {
	await page.addInitScript(
		({ clave, valor }) => {
			if (localStorage.getItem(clave) === null) localStorage.setItem(clave, valor);
		},
		{ clave: CLAVE, valor: JSON.stringify({ version: 1, activa: null, equipo }) }
	);
}

async function abrir(page: Page, ruta: string, lista: string) {
	await page.goto(ruta);
	await expect(page.locator(lista).first()).toBeVisible();
}

// ---------------------------------------------------------------------------------------------
// 1. Sin destello
// ---------------------------------------------------------------------------------------------

/**
 * Apunta lo que hay en pantalla en cada fotograma, desde el primero. `requestAnimationFrame` se
 * ejecuta justo antes de pintar, y el navegador no pinta mientras falte una hoja de estilos del
 * <head>: el primer apunte es, por tanto, el primer fotograma que vería la persona. Además apunta
 * qué `data-tema` había cuando apareció el <body>.
 */
async function grabarFotogramas(page: Page) {
	await page.addInitScript(() => {
		const w = window as unknown as {
			fotogramas: { tema: string | null; fondo: string }[];
			temaAlCrearBody: string | null | undefined;
		};
		w.fotogramas = [];
		const vigia = new MutationObserver(() => {
			if (document.body && w.temaAlCrearBody === undefined) {
				w.temaAlCrearBody = document.documentElement.dataset.tema ?? null;
				vigia.disconnect();
			}
		});
		vigia.observe(document, { childList: true, subtree: true });
		const apuntar = () => {
			const raiz = document.documentElement;
			w.fotogramas.push({
				tema: raiz.dataset.tema ?? null,
				fondo: getComputedStyle(raiz).backgroundColor
			});
			if (w.fotogramas.length < 40) requestAnimationFrame(apuntar);
		};
		requestAnimationFrame(apuntar);
	});
}

for (const [sistema, guardado] of [
	['dark', 'dia'],
	['light', 'noche']
] as const) {
	test.describe(`sin destello: sistema ${sistema === 'dark' ? 'oscuro' : 'claro'} y «${guardado}» guardado`, () => {
		test.use({ colorScheme: sistema });

		for (const { ruta, lista } of [PANTALLAS[0], PANTALLAS[1]]) {
			test(`${ruta}: el primer fotograma ya es de ${guardado}, también al recargar`, async ({
				page
			}) => {
				await guardarAntes(page, { aspecto: { modo_color: guardado } });
				await grabarFotogramas(page);
				for (const vez of ['al abrir', 'al recargar']) {
					if (vez === 'al abrir') await abrir(page, ruta, lista);
					else {
						await page.reload();
						await expect(page.locator(lista).first()).toBeVisible();
					}
					// Dejar pasar unos fotogramas más, por si algo cambiara al arrancar Svelte.
					await page.waitForFunction(
						() => (window as unknown as { fotogramas: unknown[] }).fotogramas.length >= 20
					);
					const { fotogramas, temaAlCrearBody } = await page.evaluate(() => {
						const w = window as unknown as {
							fotogramas: { tema: string | null; fondo: string }[];
							temaAlCrearBody: string | null;
						};
						return { fotogramas: w.fotogramas, temaAlCrearBody: w.temaAlCrearBody };
					});
					expect(temaAlCrearBody, `data-tema al crear el <body> ${vez}`).toBe(guardado);
					expect(fotogramas[0], `primer fotograma ${vez}`).toEqual({
						tema: guardado,
						fondo: FONDO[guardado]
					});
					const distintos = fotogramas.filter((f) => f.fondo !== FONDO[guardado]);
					expect(distintos, `fotogramas de otro color ${vez}`).toEqual([]);
				}
			});
		}
	});
}

test('la clave dañada no rompe nada: se usan los valores por defecto', async ({ page }) => {
	await page.addInitScript((clave) => localStorage.setItem(clave, '{ esto no es JSON'), CLAVE);
	await page.emulateMedia({ colorScheme: 'light' });
	await abrir(page, '/ajustes/aspecto', 'h2#titulo-seccion');
	await expect(page.locator('html')).toHaveAttribute('data-tema', 'dia');
	await expect(page.getByRole('radio', { name: 'Como el sistema' }).first()).toBeChecked();
});

test('manda el bloque de la partida activa; sin partida, el del equipo', async ({ page }) => {
	await page.addInitScript((clave) => {
		localStorage.setItem(
			clave,
			JSON.stringify({
				version: 1,
				activa: 'p-1',
				equipo: { aspecto: { modo_color: 'noche' } },
				partidas: { 'p-1': { aspecto: { modo_color: 'dia' }, lectura: { tamano: 1.25 } } }
			})
		);
	}, CLAVE);
	await abrir(page, '/ajustes/aspecto', 'h2#titulo-seccion');
	await expect(page.locator('html')).toHaveAttribute('data-tema', 'dia');
	expect(
		await page.evaluate(() => document.documentElement.style.getPropertyValue('--escala-texto'))
	).toBe('1.25');
});

test('«Según la hora» y los demás valores se resuelven como dice el canon', async ({ page }) => {
	await abrir(page, '/ajustes/aspecto', 'h2#titulo-seccion');
	const casos = await page.evaluate(() => {
		const { resolver } = (
			window as unknown as {
				rcTema: { resolver: (b: object, s: object, m: number) => Record<string, unknown> };
			}
		).rcTema;
		const sis = { oscuro: true, quieto: false, contraste: false };
		const hora = (h: number, m = 0, extra = {}) =>
			resolver({ aspecto: { modo_color: 'hora', ...extra } }, sis, h * 60 + m).tema;
		return {
			a759: hora(7, 59),
			a800: hora(8),
			a1959: hora(19, 59),
			a2000: hora(20),
			propia: hora(6, 30, { dia_desde: '06:00', noche_desde: '18:00' }),
			sistema: resolver({}, sis, 600),
			quieto: resolver({}, { ...sis, quieto: true, contraste: true }, 600),
			forzado: resolver(
				{ movimiento: { animaciones: 'completo' }, acceso: { contraste: 'no' } },
				{ ...sis, quieto: true, contraste: true },
				600
			),
			escala: resolver({ lectura: { tamano: 1.6 } }, sis, 600).escala,
			aMano: resolver({ movimiento: { paralaje: false, pilotos: false } }, sis, 600),
			azul: resolver({ acceso: { daltonismo: 'azul-amarillo' } }, sis, 600).daltonismo,
			otro: resolver({ acceso: { daltonismo: 'violeta' } }, sis, 600).daltonismo,
			facil: resolver({ lectura: { facil: true, medida: 80 }, aspecto: { texturas: true } }, sis, 600),
			cambiado: resolver(
				{
					aspecto: { fondos: 'sencillos', texturas: false },
					lectura: { tamano_codigo: 'mas', medida: 80, interlineado: 'amplio', subrayar_enlaces: false }
				},
				sis,
				600
			)
		};
	});
	expect(casos.a759).toBe('noche');
	expect(casos.a800).toBe('dia');
	expect(casos.a1959).toBe('dia');
	expect(casos.a2000).toBe('noche');
	expect(casos.propia).toBe('dia');
	expect(casos.sistema).toEqual({
		tema: 'noche',
		esmalte: 'serie',
		movimiento: 'completo',
		contraste: 'normal',
		daltonismo: 'no',
		escala: 1,
		escalaCodigo: 1,
		foco: 'normal',
		zonas: 44,
		medida: 64,
		interlineado: 'normal',
		enlaces: 'subrayados',
		fondos: 'completos',
		texturas: 'si',
		lectura: 'normal',
		paralaje: 'si',
		pilotos: 'laten'
	});
	expect(casos.cambiado).toMatchObject({
		escalaCodigo: 1.15,
		medida: 80,
		interlineado: 'amplio',
		enlaces: 'lisos',
		fondos: 'sencillos',
		texturas: 'no'
	});
	expect(casos.facil).toMatchObject({
		lectura: 'facil',
		medida: 56,
		interlineado: 'amplio',
		fondos: 'sencillos',
		texturas: 'no',
		// Lectura fácil no quita las animaciones, pero sí lo que se mueve detrás de lo que se lee.
		paralaje: 'no',
		pilotos: 'laten'
	});
	// Con las animaciones reducidas, ni los fondos se corren ni los pilotos laten, aunque sus ajustes digan que sí.
	expect(casos.quieto).toMatchObject({ movimiento: 'reducido', contraste: 'alto', paralaje: 'no', pilotos: 'fijos' });
	expect(casos.aMano).toMatchObject({ movimiento: 'completo', paralaje: 'no', pilotos: 'fijos' });
	expect(casos.azul).toBe('azul-amarillo');
	expect(casos.otro).toBe('no');
	expect(casos.forzado).toMatchObject({ movimiento: 'completo', contraste: 'normal' });
	expect(casos.escala).toBe(1.5);
});

// ---------------------------------------------------------------------------------------------
// 2. Axe en noche y en día
// ---------------------------------------------------------------------------------------------

for (const modo of ['noche', 'dia'] as const) {
	for (const { ruta, lista } of PANTALLAS) {
		test(`axe sin violaciones: ${ruta} de ${modo}`, async ({ page }) => {
			await guardarAntes(page, { aspecto: { modo_color: modo } });
			await abrir(page, ruta, lista);
			await expect(page.locator('html')).toHaveAttribute('data-tema', modo);
			const resultado = await new AxeBuilder({ page })
				.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa', 'best-practice'])
				.analyze();
			const resumen = resultado.violations.map(
				(v) => `${v.id} (${v.impact}): ${v.help}\n  ${v.nodes.map((n) => n.target.join(' ')).join('\n  ')}`
			);
			expect(resumen).toEqual([]);
		});
	}
}

test('axe sin violaciones con contraste alto, de noche y de día', async ({ page }) => {
	await guardarAntes(page, { aspecto: { modo_color: 'noche' }, acceso: { contraste: 'si' } });
	for (const modo of ['noche', 'dia'] as const) {
		await abrir(page, '/dev/tema', 'h1');
		if (modo === 'dia') await page.getByRole('radio', { name: 'Día' }).check();
		await expect(page.locator('html')).toHaveAttribute('data-tema', modo);
		await expect(page.locator('html')).toHaveAttribute('data-contraste', 'alto');
		// Esperar a que acabe el fundido de 400 ms: axe mediría colores a medio camino.
		await expect(page.locator('html')).not.toHaveClass(/cambiando-tema/);
		const resultado = await new AxeBuilder({ page }).withTags(['wcag2aa', 'wcag21aa']).analyze();
		expect(resultado.violations.map((v) => `${v.id}: ${v.nodes.length}`)).toEqual([]);
	}
});

// ---------------------------------------------------------------------------------------------
// 3. Texto al 200 % sin cortes
// ---------------------------------------------------------------------------------------------

/**
 * Busca texto cortado en la página: que la página entera desborde de lado, que un elemento con
 * `overflow: hidden` o `clip` tenga más contenido del que enseña, puntos suspensivos, o algo que
 * se salga por la derecha. Lo que está dentro de algo que se desplaza (la ventanilla de código) no
 * cuenta: se puede leer desplazándolo, y las WCAG lo permiten para el código (1.4.10).
 */
function buscarCortes(): string[] {
	const problemas: string[] = [];
	const ancho = document.documentElement.clientWidth;
	const describir = (el: Element) =>
		`<${el.tagName.toLowerCase()}${el.id ? `#${el.id}` : ''}${
			el.classList.length ? '.' + [...el.classList].join('.') : ''
		}> «${(el.textContent ?? '').trim().slice(0, 40)}»`;
	const desplazable = (el: Element) => {
		for (let p = el.parentElement; p; p = p.parentElement) {
			const o = getComputedStyle(p).overflowX;
			if (o === 'auto' || o === 'scroll') return true;
		}
		return false;
	};
	if (document.documentElement.scrollWidth > ancho + 1) {
		problemas.push(
			`la página mide ${document.documentElement.scrollWidth} px de ancho en una ventana de ${ancho} px`
		);
	}
	for (const el of document.body.querySelectorAll('*')) {
		if (el.closest('.solo-lector, .saltar, script, style')) continue;
		const cs = getComputedStyle(el);
		if (cs.display === 'none' || cs.visibility === 'hidden') continue;
		const conTexto = (el.textContent ?? '').trim().length > 0;
		const oculto = (o: string) => o === 'hidden' || o === 'clip';
		if (conTexto && oculto(cs.overflowX) && el.scrollWidth > el.clientWidth + 1) {
			problemas.push(`${describir(el)} corta el texto de lado`);
		}
		if (conTexto && oculto(cs.overflowY) && el.scrollHeight > el.clientHeight + 1) {
			problemas.push(`${describir(el)} corta el texto por abajo`);
		}
		if (conTexto && cs.textOverflow === 'ellipsis' && el.scrollWidth > el.clientWidth + 1) {
			problemas.push(`${describir(el)} corta el texto con puntos suspensivos`);
		}
		const caja = el.getBoundingClientRect();
		if (caja.width > 0 && caja.right > ancho + 1 && !desplazable(el)) {
			problemas.push(`${describir(el)} se sale por la derecha (${Math.round(caja.right)} px)`);
		}
	}
	return problemas;
}

for (const ancho of [1280, 390]) {
	test.describe(`texto al 200 % a ${ancho} px`, () => {
		test.use({ viewport: { width: ancho, height: 900 } });
		for (const { ruta, lista } of PANTALLAS) {
			test(`${ruta}: sin cortes ni desbordes`, async ({ page }) => {
				await guardarAntes(page, { lectura: { tamano: 2 } });
				await abrir(page, ruta, lista);
				const tamanos = await page.evaluate(() => ({
					raiz: parseFloat(getComputedStyle(document.documentElement).fontSize),
					cuerpo: parseFloat(getComputedStyle(document.body).fontSize)
				}));
				// El navegador parte de 16 px: al 200 %, la raíz mide 32 y el texto base 36 (18 × 2).
				expect(tamanos).toEqual({ raiz: 32, cuerpo: 36 });
				expect(await page.evaluate(buscarCortes)).toEqual([]);
			});
		}
	});
}

// ---------------------------------------------------------------------------------------------
// 4. Foco visible en todo
// ---------------------------------------------------------------------------------------------

/** Cómo es el anillo de la pieza que tiene el foco, o `null` si el foco está en el <body>. */
function leerFoco() {
	const el = document.activeElement;
	if (!el || el === document.body) return null;
	// Las teclas de opción tapan el círculo nativo del <input>: el anillo va en la tecla (<label>).
	const conAnillo = getComputedStyle(el).opacity === '0' ? (el.closest('label') ?? el) : el;
	const cs = getComputedStyle(conAnillo);
	const nombre =
		el.textContent || el.getAttribute('aria-label') || (el as HTMLInputElement).value || '';
	return {
		id: `${el.tagName.toLowerCase()} «${nombre.trim().slice(0, 30)}»`,
		estilo: cs.outlineStyle,
		grosor: parseFloat(cs.outlineWidth)
	};
}

const ENFOCABLES =
	'a[href], button:not([disabled]), input:not([disabled]), select, textarea, [tabindex]:not([tabindex="-1"])';

for (const modo of ['noche', 'dia'] as const) {
	for (const { ruta, lista } of [PANTALLAS[0], PANTALLAS[1], PANTALLAS[3], PANTALLAS[4]]) {
		test(`foco visible: ${ruta} de ${modo}`, async ({ page, browserName }) => {
			await guardarAntes(page, { aspecto: { modo_color: modo } });
			await abrir(page, ruta, lista);
			const vistos: string[] = [];
			const fallos: string[] = [];
			const anotar = (foco: ReturnType<typeof leerFoco>) => {
				if (!foco) return;
				vistos.push(foco.id);
				if (foco.estilo === 'none' || foco.grosor < 3) {
					fallos.push(`${foco.id}: outline ${foco.estilo} ${foco.grosor}px`);
				}
			};

			if (browserName === 'webkit') {
				// WebKit, como Safari con su ajuste de serie, solo pasa con Tab por los campos de
				// formulario y se salta enlaces y botones. Aquí se enfoca cada pieza desde el script
				// justo después de pulsar una tecla: así el navegador sabe que se navega con el teclado
				// y aplica `:focus-visible` igual que con Tab.
				const total = await page.locator(ENFOCABLES).count();
				for (let i = 0; i < total; i++) {
					await page.keyboard.press('Shift');
					await page.evaluate(
						([selector, n]) => (document.querySelectorAll(selector)[n] as HTMLElement).focus(),
						[ENFOCABLES, i] as const
					);
					anotar(await page.evaluate(leerFoco));
				}
			} else {
				for (let i = 0; i < 80; i++) {
					await page.keyboard.press('Tab');
					const foco = await page.evaluate(leerFoco);
					if (foco && vistos.includes(foco.id)) break; // ha dado la vuelta
					anotar(foco);
				}
			}
			// La portada del esqueleto solo tiene 3 paradas de Tab: el enlace, el grupo de opciones y
			// el botón que no está desactivado.
			expect(vistos.length, `piezas enfocadas: ${vistos.join(', ')}`).toBeGreaterThanOrEqual(3);
			expect(fallos).toEqual([]);
		});
	}
}

test('foco visible: al pasar con las flechas de una opción a otra', async ({ page }) => {
	await abrir(page, '/ajustes/aspecto', 'h2#titulo-seccion');
	const modos = page.getByRole('radiogroup', { name: 'Modo de color' }).getByRole('radio');
	await page.keyboard.press('Shift');
	await modos.first().focus();
	// Hasta la última y una atrás: dar la vuelta, Safari no la da.
	for (const [flecha, cual] of [
		['ArrowRight', 1],
		['ArrowRight', 2],
		['ArrowRight', 3],
		['ArrowLeft', 2]
	] as const) {
		await page.keyboard.press(flecha);
		await expect(modos.nth(cual)).toBeFocused();
		await expect(modos.nth(cual)).toBeChecked();
		// Safari se quedaba sin anillo desde la primera.
		await expect.poll(async () => (await page.evaluate(leerFoco))?.estilo).not.toBe('none');
		expect((await page.evaluate(leerFoco))?.grosor).toBeGreaterThanOrEqual(3);
	}
});

// ---------------------------------------------------------------------------------------------
// Los ajustes se aplican, se guardan y siguen al sistema
// ---------------------------------------------------------------------------------------------

test('Ajustes, Aspecto: el modo se aplica, se guarda y sigue al sistema', async ({ page }) => {
	await page.emulateMedia({ colorScheme: 'dark' });
	await abrir(page, '/ajustes/aspecto', 'h2#titulo-seccion');
	const html = page.locator('html');
	const grupo = page.getByRole('radiogroup', { name: 'Modo de color' });
	await expect(html).toHaveAttribute('data-tema', 'noche');

	await grupo.getByRole('radio', { name: 'Día' }).check();
	await expect(html).toHaveAttribute('data-tema', 'dia');
	const guardado = await page.evaluate((c) => JSON.parse(localStorage.getItem(c) ?? '{}'), CLAVE);
	expect(guardado).toMatchObject({ version: 1, equipo: { aspecto: { modo_color: 'dia' } } });
	await page.reload();
	await expect(html).toHaveAttribute('data-tema', 'dia');
	await expect(grupo.getByRole('radio', { name: 'Día' })).toBeChecked();

	// «Como el sistema» sigue al sistema en vivo, sin recargar.
	await grupo.getByRole('radio', { name: 'Como el sistema' }).check();
	await expect(html).toHaveAttribute('data-tema', 'noche');
	await page.emulateMedia({ colorScheme: 'light' });
	await expect(html).toHaveAttribute('data-tema', 'dia');
	await expect(page.getByText('Ahora mismo te pide día')).toBeVisible();

	// Los esmaltes de la interfaz se compran: sin tener ninguno no hay qué elegir, y el que ya lo estuviera se queda.
	const esmaltes = page.getByRole('radiogroup', { name: 'Esmalte de la interfaz' });
	await expect(esmaltes).toHaveCount(0);
	await page.evaluate((clave) => {
		const guardado = JSON.parse(localStorage.getItem(clave)!);
		guardado.equipo.aspecto.esmalte = 'gris-acero';
		localStorage.setItem(clave, JSON.stringify(guardado));
	}, CLAVE);
	await page.reload();
	await esmaltes.getByRole('radio', { name: 'De serie' }).check();
	await expect(html).toHaveAttribute('data-esmalte', 'serie');
	await esmaltes.getByRole('radio', { name: 'Gris acero (día)' }).check();
	await expect(html).toHaveAttribute('data-esmalte', 'gris-acero');
	await expect
		.poll(() => page.evaluate(() => getComputedStyle(document.documentElement).backgroundColor))
		.toBe('rgb(220, 226, 228)');
	await page
		.getByRole('radiogroup', { name: 'Contraste alto' })
		.getByRole('radio', { name: 'Sí' })
		.check();
	await expect(html).toHaveAttribute('data-contraste', 'alto');
	await expect
		.poll(() => page.evaluate(() => getComputedStyle(document.documentElement).backgroundColor))
		.toBe('rgb(255, 255, 255)');

	// Restablecer esta sección, y deshacerlo.
	await page.getByRole('button', { name: 'Restablecer esta sección' }).click();
	await expect(html).toHaveAttribute('data-contraste', 'normal');
	await expect(html).toHaveAttribute('data-esmalte', 'serie');
	await page.getByRole('button', { name: 'Deshacer' }).click();
	await expect(html).toHaveAttribute('data-contraste', 'alto');
	await expect(html).toHaveAttribute('data-esmalte', 'gris-acero');
});

test('Ajustes, Lectura: el tamaño del texto va del 90 % al 200 % en 7 pasos', async ({ page }) => {
	await abrir(page, '/ajustes/lectura', 'h2#titulo-seccion');
	const regulador = page.getByRole('slider', { name: 'Tamaño del texto' });
	await expect(regulador).toHaveAttribute('aria-valuetext', '100 %');
	const tamanoRaiz = () =>
		page.evaluate(() => parseFloat(getComputedStyle(document.documentElement).fontSize));
	expect(await tamanoRaiz()).toBe(16);
	await regulador.focus();
	await page.keyboard.press('End');
	await expect(regulador).toHaveAttribute('aria-valuetext', '200 %');
	await expect.poll(tamanoRaiz).toBe(32);
	await page.keyboard.press('Home');
	await expect(regulador).toHaveAttribute('aria-valuetext', '90 %');
	await expect.poll(tamanoRaiz).toBeCloseTo(14.4, 1);
	const pasos: string[] = [];
	for (let i = 0; i < 6; i++) {
		await page.keyboard.press('ArrowRight');
		pasos.push((await regulador.getAttribute('aria-valuetext')) ?? '');
	}
	expect(pasos).toEqual(['100 %', '110 %', '125 %', '150 %', '175 %', '200 %']);
});

test('Ajustes, Movimiento: las animaciones siguen al sistema o se fuerzan', async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await abrir(page, '/ajustes/movimiento', 'h2#titulo-seccion');
	const html = page.locator('html');
	await expect(html).toHaveAttribute('data-movimiento', 'reducido');
	await expect(page.getByText('Ahora: Reducidas (como pide tu sistema)')).toBeVisible();
	await page.getByRole('radio', { name: 'Completas' }).check();
	await expect(html).toHaveAttribute('data-movimiento', 'completo');
	await page.getByRole('radio', { name: 'Mínimas' }).check();
	await expect(html).toHaveAttribute('data-movimiento', 'ninguno');
	// Sin fundido al cambiar de modo. Algunos navegadores escriben «0ms» y otros «0s».
	expect(
		await page.evaluate(() =>
			parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--dur-tema'))
		)
	).toBe(0);
});
