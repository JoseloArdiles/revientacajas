// Todas las pantallas a la vez (plan 4.15.2 y 7.6.6): que quepan en 320 px, con el texto al doble y con más espacio
// entre letras; y axe, también con sus buenas prácticas. Lo de cada pantalla, con sus estados, está en su prueba.
import { readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, quieta, seExplica } from './recorrido.ts';

const DE_LA_PARTIDA = [
	'/',
	'/plano',
	'/distrito/2',
	'/distrito/2/plan',
	'/distrito/2/caja/especias/rueda/1',
	'/llavero',
	'/insignias',
	'/expediente',
	'/expediente/diario',
	'/cuaderno/apuntes',
	'/cuaderno/glosario',
	'/cuaderno/laminas',
	'/cuaderno/articulos',
	'/cuaderno/ideas',
	'/cuaderno/sellos',
	'/mercado',
	'/mercado?ver=panuelos',
	'/mercado?ver=placas',
	'/mercado?ver=interfaz',
	'/trastienda',
	'/trastienda?ver=cuaderno',
	'/trastienda?ver=ferro',
	'/trastienda?ver=trofeos',
	'/clasico',
	'/repaso',
	'/golpe-del-dia',
	'/practica',
	'/practica/C01.3',
	'/distrito/1/practica'
];
const DEL_JUEGO = [
	...['aspecto', 'lectura', 'movimiento', 'sonido', 'juego', 'perfil', 'accesibilidad', 'datos', 'taller'].map(
		(seccion) => `/ajustes/${seccion}`
	),
	'/ajustes/informacion',
	'/bienvenida',
	'/partidas',
	'/creditos',
	'/privacidad',
	'/taller',
	'/no-existe'
];

/** Va pasando por todas, con una partida en la parada 2, y junta lo que falla: así se ve todo de una vez. */
async function recorrer(page: Page, rutas: readonly string[], mirar: () => Promise<string[]>) {
	const fallos: string[] = [];
	for (const ruta of rutas) {
		await page.goto(ruta);
		const titulo = page.getByRole('heading', { level: 1 }).first();
		await expect(titulo, ruta).toBeAttached();
		// Al llegar a la parada hay una escena delante.
		const saltar = page.getByRole('button', { name: 'Saltar la escena' });
		if (await saltar.isVisible()) {
			await saltar.click();
			await expect(saltar).toBeHidden();
			await expect(titulo).toBeAttached();
		}
		await quieta(page);
		fallos.push(...(await mirar()).map((fallo) => `${ruta}: ${fallo}`));
	}
	expect(fallos).toEqual([]);
}

/** Lo que se sale por la derecha, si algo obliga a desplazar la página de lado. */
const seSale = (page: Page) =>
	page.evaluate(() => {
		const { clientWidth, scrollWidth } = document.documentElement;
		if (scrollWidth <= clientWidth + 1) return [];
		const culpable = [...document.querySelectorAll('body *')].find(
			(e) => !e.closest('svg') && e.getBoundingClientRect().right > clientWidth + 1
		);
		return [`mide ${scrollWidth} px, por ${culpable?.tagName}.${culpable?.className}`];
	});

/** Lo que ningún botón puede decir a secas, porque no cuenta qué pasa al pulsarlo (E2E-20). */
const SIN_DECIR_NADA = (() => {
	const archivo = new URL('../../../contenido/terminos-prohibidos.toml', import.meta.url);
	const patron = /id = "verbos-boton"\s+patron = '(.+)'/.exec(readFileSync(archivo, 'utf8'))?.[1];
	if (!patron) throw new Error('No está «verbos-boton» en contenido/terminos-prohibidos.toml');
	return new RegExp(patron, 'i');
})();

/** Los botones, y los enlaces que lo parecen, con un verbo de esos. */
async function botonesMudos(page: Page): Promise<string[]> {
	const nombres = await page
		.locator('button, a.boton, [role="button"], input[type="submit"]')
		.evaluateAll((todos) => todos.map((e) => e.getAttribute('aria-label') ?? (e as HTMLElement).innerText));
	return nombres.filter((n) => SIN_DECIR_NADA.test(n)).map((n) => `el botón «${n.trim()}» no dice qué hace`);
}

/** Lo que pide WCAG 1.4.12: que nada se corte aunque quien lee ponga más aire. */
const MAS_AIRE = `* { line-height: 1.5 !important; letter-spacing: 0.12em !important; word-spacing: 0.16em !important; }
p { margin-bottom: 2em !important; }`;

for (const [grupo, rutas] of Object.entries({ 'de la partida': DE_LA_PARTIDA, 'del juego': DEL_JUEGO })) {
	test.describe(`las pantallas ${grupo}`, () => {
		test.beforeEach(async ({ page, browserName }) => {
			test.skip(browserName !== 'chromium', 'Son muchas: lo que cambia entre navegadores se mira en cada pantalla');
			test.setTimeout(180_000);
			await page.emulateMedia({ reducedMotion: 'reduce' });
			page.on('pageerror', (e) => {
				throw e;
			});
			await entrarCon(page, partidaEnLaParada(2, 'Rosa', { haceDias: 5 }));
		});

		test('caben en 320 px, también con más aire entre las letras', async ({ page }) => {
			await page.setViewportSize({ width: 320, height: 640 });
			await recorrer(page, rutas, async () => {
				const tal = await seSale(page);
				await page.addStyleTag({ content: MAS_AIRE });
				return [...tal, ...(await seSale(page)).map((fallo) => `con más aire, ${fallo}`)];
			});
		});

		test('caben con el texto al 200 %', async ({ page }) => {
			await page.setViewportSize({ width: 1280, height: 800 });
			await page.goto('/ajustes/lectura');
			await page.getByRole('slider', { name: 'Tamaño del texto' }).press('End');
			await expect(page.locator('html')).toHaveCSS('font-size', '32px');
			await recorrer(page, rutas, () => seSale(page));
		});

		test('pasan axe con sus buenas prácticas, y cada botón dice qué hace', async ({ page }) => {
			await page.setViewportSize({ width: 390, height: 844 });
			await recorrer(page, rutas, async () => {
				const { violations } = await new AxeBuilder({ page }).analyze();
				return [
					...violations.map((v) => `${v.id}, en ${v.nodes[0]?.target}`),
					...(await botonesMudos(page))
				];
			});
		});
	});
}

/** Los navegadores de prueba no traen voces: se pone una y se apunta lo que dice. Devuelve cómo leer lo apuntado. */
async function conVoz(page: Page): Promise<() => Promise<string[]>> {
	await page.addInitScript(() => {
		const dicho: string[] = [];
		const voz = { lang: 'es-ES', localService: true };
		const sintesis = Object.assign(new EventTarget(), {
			getVoices: () => [voz],
			speak: (frase: { text: string }) => dicho.push(frase.text),
			cancel: () => dicho.push('(calla)')
		});
		Object.defineProperty(window, 'speechSynthesis', { value: sintesis });
		Object.assign(window, {
			dicho,
			SpeechSynthesisUtterance: class {
				constructor(public text: string) {}
			}
		});
	});
	return () => page.evaluate(() => (window as unknown as { dicho: string[] }).dicho);
}

/** Un texto como lo dice la voz: sin saltos de línea. */
const deCorrido = (texto: string) => texto.replace(/\s+/g, ' ').trim();

test('la lectura fácil: una instrucción en cada paso, menos que decidir y los textos en voz alta', async ({ page }) => {
	const dicho = await conVoz(page);
	await entrarCon(page, partidaEnLaParada(2, 'Rosa', { haceDias: 5 }), '/distrito/2/caja/especias/rueda/1');
	await page.getByRole('button', { name: 'Saltar la escena' }).click();
	await expect(page.locator('#titulo-reto')).toBeVisible();
	const seguridad = page.getByRole('group', { name: /^Tu seguridad/ });
	const leer = page.getByRole('button', { name: 'Leer en voz alta: el enunciado' });
	await expect(leer).toBeHidden();
	const habia = await seguridad.isVisible();
	// Que dé tiempo a guardar que la escena ya se ha visto.
	await descansar(page);

	await page.goto('/ajustes/accesibilidad');
	await page.getByRole('switch', { name: 'Lectura fácil' }).click();
	await expect(page.locator('html')).toHaveAttribute('data-lectura', 'facil');
	await page.goto('/distrito/2/caja/especias/rueda/1');
	await expect(page.getByText(/Después pulsa «Probar combinación»\.$/)).toBeVisible();
	if (habia) await expect(seguridad).toBeHidden();
	await leer.click();
	const enunciado = deCorrido(await page.locator('.enunciado').innerText());
	expect(await dicho()).toEqual([enunciado]);
	await page.getByRole('button', { name: 'Dejar de leer: el enunciado' }).click();
	expect(await dicho()).toEqual([enunciado, '(calla)']);
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations).toEqual([]);
});

/** En esa pestaña, pone o quita «Lectura fácil». Se guarda para las dos. */
async function cambiarLaLecturaFacil(pestana: Page) {
	await pestana.goto('/ajustes/accesibilidad');
	const ajuste = pestana.getByRole('switch', { name: 'Lectura fácil' });
	await expect(ajuste).toHaveAccessibleDescription(/ Hay textos fáciles en (\d+ de )?las 17 paradas\.$/);
	await ajuste.click();
	// Ajustes abre la partida, y solo puede estar abierta en una pestaña: se suelta.
	await pestana.goto('about:blank');
}

/** El enunciado de `R01.12`, que tiene las dos versiones. */
const SALDO = { normal: /^\s*Tres líneas nombran saldo/, facil: /^\s*Las líneas 3, 4 y 5 nombran saldo\. Solo una lo cambia:\s*$/ };

test('con la lectura fácil salen los textos fáciles donde los hay, y nunca los dos', async ({ page, context }) => {
	const dicho = await conVoz(page);
	const jugador = new Jugador(page, 1);
	const otra = await context.newPage();
	/** Los textos fáciles van en su propio archivo: sin el ajuste no se pide ninguno. */
	const pedidos: string[] = [];
	page.on('request', (r) => {
		if (r.url().includes('.facil.') && r.url().endsWith('.json')) pedidos.push(new URL(r.url()).pathname);
	});
	const enElPlan = {
		normal: page.getByText(/un nombre que guarda un valor/),
		// Desde la coma: «variable» es un término, y lleva dentro su definición.
		facil: page.getByText(/, y la etiqueta es su nombre\./)
	};
	const enunciado = page.locator('.enunciado');
	const porque = page.locator('section.resultado h3', { hasText: /^Por qué$/ }).locator('+ *');

	await entrarCon(page, partidaEnLaParada(1, 'Rosa', { haceDias: 5 }), '/distrito/1/plan');
	await expect(enElPlan.normal).toBeVisible();
	await expect(enElPlan.facil).toHaveCount(0);
	await page.goto('/dev/reto/R01.12');
	await expect(enunciado).toHaveText(SALDO.normal);
	expect(pedidos).toEqual([]);

	// A mitad del reto y sin recargar: se cambia en otra pestaña.
	await cambiarLaLecturaFacil(otra);
	await expect(enunciado).toHaveText(SALDO.facil);
	expect(pedidos).toEqual([expect.stringContaining('/01-barrio-de-los-casilleros.facil.')]);
	await page.getByRole('button', { name: 'Leer en voz alta: el enunciado' }).click();
	expect(await dicho()).toEqual([deCorrido(await enunciado.innerText())]);
	await jugador.contestar(true);
	await seExplica(page);
	await expect(porque).toContainText('En la línea 3, saldo está a la derecha.');
	await expect(porque).not.toContainText('se fotocopia');
	await quieta(page);
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

	await page.goto('/distrito/1/plan');
	await expect(enElPlan.facil).toBeVisible();
	await expect(enElPlan.normal).toHaveCount(0);
	// Lo demás de la página se queda, como el programa.
	await expect(page.getByRole('region', { name: 'Ejemplo, 4 líneas' })).toContainText('Llevo {botin} monedas');
	await quieta(page);
	expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([]);

	await cambiarLaLecturaFacil(otra);
	await expect(enElPlan.normal).toBeVisible();
	await expect(enElPlan.facil).toHaveCount(0);
});

test('si los textos fáciles no llegan se ven los de siempre, y se vuelven a pedir', async ({ page }) => {
	await cambiarLaLecturaFacil(page);
	await page.route('**/*.facil.*.json', (ruta) => ruta.abort());
	const falla = page.waitForEvent('requestfailed', (r) => r.url().includes('.facil.'));
	await page.goto('/dev/reto/R01.12');
	await falla;
	await expect(page.locator('.enunciado')).toHaveText(SALDO.normal);
	await expect(page.getByRole('alert').filter({ hasText: /\S/ })).toHaveCount(0);

	await page.unroute('**/*.facil.*.json');
	await page.reload();
	await expect(page.locator('.enunciado')).toHaveText(SALDO.facil);
});

test('lo primero con el tabulador es saltar al contenido', async ({ page, browserName }) => {
	test.skip(
		browserName === 'webkit' && process.platform === 'win32',
		'Como Safari, WebKit para Windows no se para en los enlaces hasta que se activa en sus preferencias'
	);
	await page.goto('/creditos');
	await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
	await page.keyboard.press('Tab');
	const saltar = page.getByRole('link', { name: 'Saltar al contenido' });
	await expect(saltar).toBeFocused();
	await expect(saltar).toBeInViewport();
	await page.keyboard.press('Enter');
	await expect(page.getByRole('main')).toBeFocused();
});

test('un aviso que llega con el foco en la página entera se queda quieto', async ({ page }) => {
	const errores: string[] = [];
	page.on('pageerror', (e) => errores.push(e.message));
	await page.goto('/dev/galeria');
	const poner = page.getByRole('button', { name: 'Uno que se va solo' });
	await expect(poner).toBeVisible();
	// Lo que hace «Saltar al contenido». El aviso tapa la página en cualquiera de sus dos puntas.
	await page.getByRole('main').evaluate((main) => {
		main.tabIndex = -1;
		main.focus();
	});
	await poner.evaluate((boton: HTMLElement) => boton.click());
	await expect(page.getByRole('status').getByText('Progreso exportado', { exact: true })).toBeVisible();
	await expect(page.getByRole('main')).toBeFocused();
	expect(errores).toEqual([]);
});
