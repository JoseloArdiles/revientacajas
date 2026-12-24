// Todas las pantallas a la vez (plan 4.15.2 y 7.6.6): que quepan en 320 px, con el texto al doble y con más espacio
// entre letras; y axe, también con sus buenas prácticas. Lo de cada pantalla, con sus estados, está en su prueba.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, quieta } from './recorrido.ts';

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
	'/trastienda',
	'/clasico',
	'/repaso',
	'/golpe-del-dia',
	'/practica/C01.3'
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

		test('pasan axe con sus buenas prácticas', async ({ page }) => {
			await page.setViewportSize({ width: 390, height: 844 });
			await recorrer(page, rutas, async () => {
				const { violations } = await new AxeBuilder({ page }).analyze();
				return violations.map((v) => `${v.id}, en ${v.nodes[0]?.target}`);
			});
		});
	});
}

test('la lectura fácil: una instrucción en cada paso, menos que decidir y los textos en voz alta', async ({ page }) => {
	// Los navegadores de prueba no traen voces: se pone una y se apunta lo que dice.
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
	const enunciado = (await page.locator('.enunciado').innerText()).replace(/\s+/g, ' ').trim();
	const dicho = () => page.evaluate(() => (window as unknown as { dicho: string[] }).dicho);
	expect(await dicho()).toEqual([enunciado]);
	await page.getByRole('button', { name: 'Dejar de leer: el enunciado' }).click();
	expect(await dicho()).toEqual([enunciado, '(calla)']);
	await quieta(page);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations).toEqual([]);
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
