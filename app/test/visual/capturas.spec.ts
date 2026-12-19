// Regresión visual (plan 7.6.5, spike S11): una lámina, dos pantallas y la tipografía, de noche y
// de día, comparadas píxel a píxel con las referencias de `referencias/`.
//
// Solo se ejecuta dentro de la imagen oficial de Playwright (ver `playwright.visual.config.ts` y
// `en-contenedor.mjs`). Para que la misma captura salga igual siempre (criterio de S11: 10 veces
// seguidas, 0 píxeles de diferencia):
// - fuentes propias del repositorio, y se espera a `document.fonts.ready` y a que cada fuente
//   que la página usa esté cargada (si no, la captura podría salir con la de respaldo);
// - fecha fija (`Date`) y `Math.random` con semilla fija;
// - animaciones y transiciones terminadas y cursor de texto oculto (`toHaveScreenshot`);
// - la ventana siempre de 1280 × 800 a 1x.
//
// Tolerancias del plan: 0,1 % de píxeles distintos en las láminas y en la tipografía, 1 % en las
// pantallas (sus imágenes pueden variar un poco al decodificarse). Con
// `REVIENTACAJAS_VISUAL_EXACTO=1` (lo que mide el criterio y lo que corre la CI) la tolerancia es
// 0: ni un píxel distinto, tampoco por debajo del umbral de color de Playwright.

import { expect, test, type Page } from '@playwright/test';

const FECHA = new Date('2027-02-01T10:00:00+01:00');
const SEMILLA = 20270201;
const EXACTO = !!process.env.REVIENTACAJAS_VISUAL_EXACTO;
const LAMINA = EXACTO ? 0 : 0.001;
const PANTALLA = EXACTO ? 0 : 0.01;

const modos = [
	{ modo: 'noche', nombre: 'noche', esquema: 'dark' },
	{ modo: 'dia', nombre: 'día', esquema: 'light' }
] as const;

test.beforeEach(async ({ page }) => {
	// Antes de cualquier guion de la página: la fecha fija y `Math.random` con semilla.
	//
	// La fecha se fija a mano y no con `page.clock.setFixedTime`: el reloj de Playwright también
	// para `performance.now()`, y entonces las transiciones de Svelte (que miden el tiempo con él)
	// no terminan nunca y la lámina se queda a medio dibujar.
	await page.addInitScript(
		([fecha, semilla]: [number, number]) => {
			const Real = Date;
			class Fija extends Real {
				constructor(...argumentos: unknown[]) {
					if (argumentos.length === 0) super(fecha);
					else super(...(argumentos as [string]));
				}
				static now() {
					return fecha;
				}
			}
			globalThis.Date = Fija as DateConstructor;
			// Un generador sencillo (mulberry32).
			let a = semilla >>> 0;
			Math.random = () => {
				a = (a + 0x6d2b79f5) >>> 0;
				let t = a;
				t = Math.imul(t ^ (t >>> 15), t | 1);
				t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
				return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
			};
		},
		[FECHA.getTime(), SEMILLA] as [number, number]
	);
});

/**
 * Espera a las fuentes: `document.fonts.ready` y, además, que cada una de las `familias` esté
 * cargada de verdad (no con la de respaldo). Devuelve el estado de todas, por si hay que mirarlo.
 */
async function esperarFuentes(page: Page, familias: string[]) {
	await page.evaluate(() => document.fonts.ready);
	const estado = await page.evaluate(() => {
		const caras: Record<string, string> = {};
		document.fonts.forEach((f) => (caras[f.family.replaceAll(/["']/g, '')] = f.status));
		return caras;
	});
	for (const familia of familias) expect(estado[familia], `fuente ${familia}`).toBe('loaded');
	return estado;
}

/** Espera a que no quede ninguna animación ni transición en marcha (CSS o Web Animations). */
async function esperarQuieta(page: Page) {
	await expect
		.poll(() =>
			page.evaluate(
				() => document.getAnimations().filter((a) => a.playState === 'running').length
			)
		)
		.toBe(0);
	// Y dos fotogramas más, para que lo último que cambió llegue a pintarse.
	await page.evaluate(
		() => new Promise((listo) => requestAnimationFrame(() => requestAnimationFrame(listo)))
	);
}

for (const { modo, nombre, esquema } of modos) {
	test.describe(`de ${nombre}`, () => {
		test.use({ colorScheme: esquema });

		test.describe('lámina', () => {
			// Más alta que las demás, para que la lámina entera quepa en la ventana.
			test.use({ viewport: { width: 1280, height: 1000 } });

			test(`G05 en el último paso`, async ({ page }) => {
				await page.goto(`/dev/lamina?guion=G05-mover-string&tema=${modo}&movimiento=ninguno`);
				await expect(page.getByRole('heading', { level: 2 })).toContainText('Lámina:');
				// El salto al final, cuando el paso 1 lleva más de 320 ms dibujado. Antes, `Escenario`
				// lo toma por un avance durante el deslizamiento (`saltar`, plan 6.9.7) y, en el
				// Chromium de la imagen, el dibujo sale ampliado y fuera de su recuadro, encima de la
				// página. Es un fallo de la lámina (S3), no de la prueba: ver el informe de S11.
				await expect(page.locator('svg.escenario[data-paso="1"]')).toBeVisible();
				await esperarFuentes(page, ['Archivo', 'Besley', 'Recursive']);
				await esperarQuieta(page);
				await page.waitForTimeout(400);
				await page.getByRole('button', { name: 'Hasta el final' }).click();
				await expect(page.locator('li[aria-current="step"]')).toHaveAttribute('data-linea', '5');
				await page.mouse.move(0, 0);
				await expect(page.locator('section.lamina')).toHaveScreenshot(`lamina-g05-${modo}.png`, {
					maxDiffPixelRatio: LAMINA
				});
			});
		});

		test(`portada`, async ({ page }) => {
			await page.goto('/');
			await expect(page.locator('#titulo-reto')).toBeVisible();
			await esperarFuentes(page, ['Archivo', 'Besley', 'Recursive']);
			await expect(page).toHaveScreenshot(`portada-${modo}.png`, {
				fullPage: true,
				maxDiffPixelRatio: PANTALLA
			});
		});

		test(`Ajustes, Aspecto`, async ({ page }) => {
			await page.goto('/ajustes/aspecto');
			await expect(page.locator('#titulo-seccion')).toHaveText('Aspecto');
			await esperarFuentes(page, ['Archivo', 'Besley']);
			await expect(page).toHaveScreenshot(`ajustes-aspecto-${modo}.png`, {
				fullPage: true,
				maxDiffPixelRatio: PANTALLA
			});
		});

		test(`tipografía: muestrario completo`, async ({ page }) => {
			await page.goto('/dev/tipografia');
			await expect(page.locator('[data-estado-fuentes]')).toContainText('Recursive: cargada');
			await esperarFuentes(page, ['Archivo', 'Besley', 'Recursive']);
			await expect(page).toHaveScreenshot(`tipografia-${modo}.png`, {
				fullPage: true,
				maxDiffPixelRatio: LAMINA
			});
		});

		test(`tipografía: 0 y O a 16 px en Recursive`, async ({ page }) => {
			await page.goto('/dev/tipografia');
			const cero = page.locator('[data-cero]');
			await expect(cero).toBeVisible();
			await esperarFuentes(page, ['Recursive']);
			// A 16 px de verdad y con Recursive (no con la de respaldo).
			const muestra = cero.locator('.cero--16').first();
			await expect(muestra).toHaveCSS('font-size', '16px');
			await expect(muestra).toHaveCSS('font-family', /^Recursive/);
			await expect(cero).toHaveScreenshot(`cero-16px-${modo}.png`, { maxDiffPixelRatio: LAMINA });
		});
	});
}
