// Pruebas de la lámina (`/dev/lamina`, spike S3) en Chromium, Firefox y WebKit.
//
// Comprueban lo que se puede comprobar sin un lector de pantalla de verdad:
// - la narración de cada paso llega a la región `aria-live` (la que lee NVDA), con el texto del
//   guion, y el árbol de accesibilidad tiene el dibujo como imagen con su descripción;
// - la línea actual del código lleva `aria-current="step"` y, en el paso del error, se iluminan las
//   líneas relacionadas de rustc;
// - la animación es por diferencias: la misma llave (el mismo `id`) se desliza de un casillero a
//   otro con una transición de CSS;
// - con `prefers-reduced-motion: reduce` empieza en Reducidas: nada se desliza, solo hay fundidos, y
//   el halo sigue ahí (canon d.14 y K60); con Mínimas no hay ninguna animación;
// - avanzar deprisa no saca el dibujo de su sitio.
//
// Lo que NVDA dice de verdad se prueba a mano: docs/plan/spikes/s3-prueba-nvda.md.

import { globSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';

/** Las narraciones del guion, leídas del propio TOML: la prueba no copia los textos a mano. */
function narraciones(id: string): string[] {
	const contenido = fileURLToPath(new URL('../../../contenido', import.meta.url));
	const [ruta] = globSync(`distritos/*/guiones/${id}.toml`, { cwd: contenido });
	if (!ruta) throw new Error(`No está el guion ${id} en contenido/distritos/*/guiones/`);
	const texto = readFileSync(join(contenido, ruta), 'utf8');
	return [...texto.matchAll(/^narracion = "(.*)"$/gm)].map((m) => (m[1] ?? '').replaceAll('`', ''));
}

/** Solo las letras de un texto o de un árbol de accesibilidad de Playwright. */
function letras(texto: string): string {
	return texto.replaceAll(/- (paragraph|text|code):/g, '').replaceAll(/[\s"]/g, '');
}

const narracion = (page: Page) => page.locator('[data-narracion]');
const adelante = (page: Page) => page.getByRole('button', { name: 'Paso adelante' });

async function abrir(page: Page, guion: string) {
	await page.goto(`/dev/lamina?guion=${guion}`);
	await expect(page.getByRole('heading', { level: 2 })).toContainText('Lámina:');
}

test('NVDA: la región aria-live dice la narración de cada paso', async ({ page }) => {
	const textos = narraciones('G05-mover-string');
	expect(textos).toHaveLength(5);
	await abrir(page, 'G05-mover-string');

	const region = narracion(page);
	await expect(region).toHaveAttribute('aria-live', 'polite');
	await expect(region).toHaveAttribute('aria-atomic', 'true');

	for (const [i, texto] of textos.entries()) {
		if (i > 0) await adelante(page).click();
		const n = i + 1;
		// Lo que leería el lector de pantalla: el texto accesible de la región.
		await expect(region).toHaveText(new RegExp(`^Paso ${n} de 5\\.\\s+Línea ${n}:`));
		await expect(region).toContainText(texto);
		// El mismo texto en el árbol de accesibilidad (lo que recibe NVDA). El árbol parte la frase
		// en trozos (`text`, `code`): se comparan las letras sin los espacios ni los nombres de rol.
		const arbol = await region.ariaSnapshot();
		expect(arbol).toContain('paragraph');
		expect(letras(arbol)).toContain(letras(`Paso ${n} de 5. Línea ${n}: ${texto}`));
	}
});

test('el dibujo es una imagen con título y descripción exacta', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	await adelante(page).click();
	await adelante(page).click();
	const dibujo = page.getByRole('img', { name: /Lámina: Mover un String\. Paso 3, línea 3/ });
	await expect(dibujo).toBeVisible();
	await expect(dibujo).toHaveAccessibleName(/La llave de la taquilla 08 pasa de botin a maleta/);
});

test('la línea actual lleva aria-current y el error ilumina las líneas de rustc', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	const actual = page.locator('li[aria-current="step"]');
	await expect(actual).toHaveAttribute('data-linea', '1');
	await page.getByRole('button', { name: 'Hasta el final' }).click();
	await expect(actual).toHaveAttribute('data-linea', '5');
	// E0382: relacionadas 2 y 3, como dice rustc 1.100.
	const relacionadas = page.locator('li.relacionada');
	await expect(relacionadas).toHaveCount(2);
	await expect(relacionadas.nth(0)).toHaveAttribute('data-linea', '2');
	await expect(relacionadas.nth(1)).toHaveAttribute('data-linea', '3');
	await expect(page.getByRole('note', { name: 'Ficha del Escribano' })).toContainText('E0382');
	await expect(page.locator('svg.escenario .culpable')).toHaveCount(1);
});

test('E0499: el segundo pase de obra choca y lo de después se ve en gris', async ({ page }) => {
	await abrir(page, 'G06-dos-pases-de-obra');
	for (let i = 0; i < 3; i++) await adelante(page).click();
	await expect(narracion(page)).toContainText('Artículo E0499');
	await expect(page.locator('li.relacionada')).toHaveCount(2);
	await expect(page.locator('svg.escenario .pase.obra')).toHaveCount(2);
	await adelante(page).click();
	await expect(page.locator('svg.escenario')).toHaveClass(/gris/);
	await expect(page.getByText('Lo que vendría después', { exact: true })).toBeVisible();
});

test('teclado: flechas, Inicio y Fin', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	await adelante(page).focus();
	await page.keyboard.press('ArrowRight');
	await expect(narracion(page)).toContainText('Paso 2 de 5');
	await page.keyboard.press('End');
	await expect(narracion(page)).toContainText('Paso 5 de 5');
	await page.keyboard.press('ArrowLeft');
	await expect(narracion(page)).toContainText('Paso 4 de 5');
	await page.keyboard.press('Home');
	await expect(narracion(page)).toContainText('Paso 1 de 5');
	// En el primer paso, «Paso atrás» no hace nada pero lo explica.
	await page.getByRole('button', { name: 'Paso atrás' }).click({ force: true });
	await expect(page.getByRole('status').filter({ hasText: 'Ya estás en el primer paso.' })).toHaveCount(1);
});

test('animación por diferencias: la misma llave se desliza a otro casillero', async ({
	page
}) => {
	await abrir(page, 'G05-mover-string');
	await adelante(page).click();
	const llave = page.locator('svg.escenario g.nodo.llave');
	await expect(llave).toHaveCount(1);
	const id = await llave.getAttribute('data-id');
	const antes = await llave.getAttribute('style');
	await page.waitForTimeout(400);

	await adelante(page).click();
	// Justo después del clic, la transición de `transform` está en marcha sobre la MISMA pieza.
	const transiciones = await page.evaluate((id) => {
		const g = document.querySelector(`svg.escenario g.nodo[data-id="${id}"]`);
		return (g?.getAnimations() ?? []).map((a) =>
			a instanceof CSSTransition ? a.transitionProperty : a.constructor.name
		);
	}, id);
	expect(transiciones).toContain('transform');
	await expect(llave).toHaveAttribute('data-id', id ?? '');
	expect(await llave.getAttribute('style')).not.toBe(antes);
});

/** Qué propiedades del dibujo se están animando ahora mismo (`opacity`, `transform`, `d`...). */
const animadas = (page: Page) =>
	page.evaluate(() => {
		const propias = ['offset', 'computedOffset', 'easing', 'composite'];
		return document.getAnimations().flatMap((a) => {
			const efecto = a.effect as KeyframeEffect | null;
			// El botón de la manivela también tiene fundidos: solo cuenta lo de dentro del dibujo.
			if (a.playState !== 'running' || !efecto?.target?.closest('svg.escenario')) return [];
			return efecto.getKeyframes().flatMap((k) => Object.keys(k).filter((p) => !propias.includes(p)));
		});
	});

/** Nada se desliza y el halo marca lo que cambió (botin, maleta y la llave), sin parpadear. */
async function sinDeslizarYConHalo(page: Page) {
	const transicion = await page
		.locator('svg.escenario g.nodo.llave')
		.evaluate((g) => getComputedStyle(g).transitionDuration);
	expect(transicion.split(',').every((d) => parseFloat(d) === 0)).toBe(true);
	const halos = page.locator('svg.escenario rect.halo');
	await expect(halos).toHaveCount(3);
	const opacidad = await halos.first().evaluate((r) => getComputedStyle(r).opacity);
	expect(Number(opacidad)).toBeGreaterThan(0.5);
}

test('el sistema pide menos movimiento: empieza en Reducidas, con fundidos y sin deslizar', async ({
	page
}) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await abrir(page, 'G05-mover-string');
	await expect(page.locator('html')).toHaveAttribute('data-movimiento', 'reducido');
	// Se avanza y se mira en la misma tarea de la página: el fundido dura 120 ms.
	const fundidos = await page.evaluate(async () => {
		const boton = [...document.querySelectorAll('button')].find((b) =>
			b.textContent?.includes('Paso adelante')
		);
		boton?.click();
		await new Promise((listo) => requestAnimationFrame(listo));
		return document
			.getAnimations()
			.filter((a) => (a.effect as KeyframeEffect | null)?.target?.closest('svg.escenario')).length;
	});
	expect(fundidos).toBeGreaterThan(0);
	expect((await animadas(page)).filter((p) => p !== 'opacity')).toEqual([]);
	await page.waitForTimeout(400);
	await adelante(page).click();
	expect((await animadas(page)).filter((p) => p !== 'opacity')).toEqual([]);
	await sinDeslizarYConHalo(page);
});

test('Mínimas: ninguna animación y halo fijo', async ({ page }) => {
	await page.goto('/dev/lamina?guion=G05-mover-string&movimiento=ninguno');
	await expect(page.getByRole('heading', { level: 2 })).toContainText('Lámina:');
	await adelante(page).click();
	await adelante(page).click();
	expect(await animadas(page)).toEqual([]);
	await sinDeslizarYConHalo(page);
});

test('avanzar deprisa no saca el dibujo de su sitio', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	const dibujo = page.locator('svg.escenario');
	const antes = await dibujo.boundingBox();
	// Un paso y, a media animación, otro: el dibujo va directo al estado final. El reloj de la página
	// se para mientras tanto, para que en un equipo lento también sea «a media animación». Una clase
	// con el mismo nombre que otra de base.css mandaba el dibujo a la esquina de la página (S11).
	await page.locator('section.lamina').evaluate(async (lamina) => {
		const pulsar = async (key: string) => {
			lamina.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true }));
			await new Promise((listo) => requestAnimationFrame(listo));
		};
		const ahora = performance.now();
		performance.now = () => ahora;
		await pulsar('ArrowRight');
		await pulsar('End');
		delete (performance as { now?: unknown }).now;
	});
	await expect(dibujo).toHaveAttribute('data-paso', '5');
	expect(await dibujo.boundingBox()).toEqual(antes);
	await expect(dibujo).toHaveClass(/al-final/);
});

test('como tabla: una fila por paso, la del paso marcada, y se puede ir a otro', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	await adelante(page).click();
	await page.keyboard.press('t');

	const tabla = page.getByRole('region', { name: 'La lámina como tabla' });
	await expect(tabla.getByRole('row')).toHaveCount(6);
	await expect(page.locator('svg.escenario')).toHaveCount(0);
	await expect(tabla.locator('tr[aria-current="step"]')).toContainText('dueño de la taquilla 08');
	// No hay ningún pase en esta lámina: su columna no sale.
	await expect(tabla.getByRole('columnheader')).toHaveText([
		'Paso',
		'Línea',
		'botin',
		'maleta',
		'Consigna',
		'Qué pasa'
	]);

	await tabla.getByRole('button', { name: 'Ir al paso 4' }).click();
	await expect(narracion(page)).toContainText('Paso 4 de 5');
	await page.getByRole('button', { name: 'Ver el dibujo' }).click();
	await expect(page.locator('svg.escenario')).toHaveAttribute('data-paso', '4');
});

test('reproducir avanza sola, se para en el error y se puede pausar', async ({ page }) => {
	await page.clock.install();
	await abrir(page, 'G06-dos-pases-de-obra');
	const reproducir = page.getByRole('button', { name: 'Reproducir' });
	await reproducir.click();
	await page.clock.runFor(2000);
	await expect(narracion(page)).toContainText('Paso 1 de');
	await page.clock.runFor(5000);
	await expect(narracion(page)).not.toContainText('Paso 1 de');

	// Dar un paso a mano la para: ahora manda quien juega.
	await page.getByRole('button', { name: 'Al principio' }).click();
	await expect(reproducir).toBeVisible();
	await page.clock.runFor(20_000);
	await expect(narracion(page)).toContainText('Paso 1 de');

	// En la lámina, y no en un botón, Espacio hace lo mismo.
	await page.locator('section.lamina').focus();
	await page.keyboard.press('Space');
	await expect(page.getByRole('button', { name: 'Pausar' })).toBeVisible();
	for (let i = 0; i < 6; i++) await page.clock.runFor(10_000);
	await expect(narracion(page)).toContainText('Artículo E0499');
	await expect(reproducir).toBeVisible();
});

test('qué significa cada forma: solo las que salen', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	const formas = page.locator('details', { hasText: 'Qué significa cada forma' });
	await formas.locator('summary').click();
	await expect(formas.getByRole('listitem')).toHaveCount(3);
	await expect(formas).toContainText('Movido');
	await expect(formas).not.toContainText('Pase de obra');
});

test('señalar un nombre en el código ilumina su casillero, y al revés', async ({ page }) => {
	await abrir(page, 'G05-mover-string');
	await adelante(page).click();
	const nombre = page.locator('li[data-linea="3"] .nombre', { hasText: 'botin' });
	await nombre.hover();
	await expect(page.locator('svg.escenario .casillero .senalado')).toHaveCount(1);
	await expect(page.locator('.nombre.senalado')).toHaveText(['botin', 'botin', 'botin']);
	await page.locator('svg.escenario g.nodo.casillero').first().hover();
	await expect(page.locator('.nombre.senalado')).toHaveCount(3);
	await page.getByRole('heading', { level: 2 }).hover();
	await expect(page.locator('.senalado')).toHaveCount(0);
});

test('las cintas de tiempo: una por dueño y otra por pase, con su texto', async ({ page }) => {
	await abrir(page, 'G06-dos-pases-de-obra');
	const linea = (n: number) => page.locator(`li[data-linea="${n}"] .cinta`);
	await expect(linea(2)).toHaveCount(1);
	// Las dos de obra se pisan en las líneas 4 y 5: ese es el problema.
	await expect(linea(4)).toHaveCount(3);
	await expect(linea(5)).toHaveCount(3);
	await expect(linea(6)).toHaveCount(2);
	await expect(page.getByText('pase_a: pase de obra, de la línea 3 a la 5.')).toBeVisible();
	await expect(page.getByText('plano: dueño, de la línea 2 a la 8.')).toBeVisible();
});

test('casino: la ficha baja por la primera rampa en la que encaja, y la aguja del selector la sigue', async ({ page }) => {
	await abrir(page, 'G09-la-primera-que-encaja');
	const ficha = page.locator('.nodo.ficha');
	const rampa = (patron: string) => page.locator('.nodo.rampa').filter({ hasText: patron });
	for (let i = 1; i < 4; i++) await adelante(page).click();
	await expect(page.locator('.nodo.rampa')).toHaveCount(4);
	await expect(ficha).toHaveCount(0);

	await adelante(page).click();
	await expect(rampa("Usar('e')")).toContainText('no encaja');
	await expect(rampa('Usar(otra)')).toContainText("sale otra = 's'");
	// La ficha está en su bandeja, no en otra.
	const altura = async (cual: Locator) => {
		const caja = await cual.boundingBox();
		return caja ? caja.y + caja.height / 2 : 0;
	};
	const lejos = async () => Math.abs((await altura(ficha)) - (await altura(rampa('Usar(otra)'))));
	await expect.poll(lejos).toBeLessThan(20);
	await expect(page.locator('.nodo.selector .actual + text')).toHaveText('Usar(char)');

	for (let i = 5; i < 7; i++) await adelante(page).click();
	await expect(rampa('Probar(codigo)')).toContainText('sale codigo = 1234');
	await expect(page.locator('.nodo.selector .actual + text')).toHaveText('Probar(u32)');

	const formas = page.locator('details', { hasText: 'Qué significa cada forma' });
	await formas.locator('summary').click();
	for (const forma of ['Selector', 'Ficha', 'No encaja']) await expect(formas).toContainText(forma);
	await expect(formas).not.toContainText('Portero');
});

test('ayuntamiento: el camino va de puerta en puerta y se corta en la que está cerrada', async ({ page }) => {
	/** ¿Está `cual` delante de esa puerta, y no delante de otra? */
	const enLaPuerta = async (cual: Locator, puerta: Locator) => {
		const [a, b] = [await cual.boundingBox(), await puerta.boundingBox()];
		if (!a || !b) return false;
		const [x, y] = [a.x + a.width / 2, a.y + a.height / 2];
		return x > b.x && x < b.x + b.width / 3 && y > b.y && y < b.y + b.height;
	};
	const despacho = (nombre: string) => page.locator('.nodo.despacho').filter({ hasText: nombre }).last();
	const camino = page.locator('.nodo.camino');

	await abrir(page, 'G10-la-puerta-cerrada');
	for (let i = 1; i < 3; i++) await adelante(page).click();
	await expect(page.locator('.nodo.despacho')).toHaveCount(3);
	await expect(camino).toHaveCount(0);
	await adelante(page).click();
	await expect(camino.locator('.tope')).toHaveCount(1);
	await expect.poll(() => enLaPuerta(camino.locator('.tope'), despacho('precio_estetoscopio'))).toBe(true);

	const formas = page.locator('details', { hasText: 'Qué significa cada forma' });
	await formas.locator('summary').click();
	for (const forma of ['Puerta cerrada', 'Camino cortado']) await expect(formas).toContainText(forma);
	await expect(formas).not.toContainText('Sobre lacrado');

	// El de dentro sí entra en el despacho de su departamento padre.
	await abrir(page, 'G10-subir-al-departamento-padre');
	for (let i = 1; i < 8; i++) await adelante(page).click();
	await expect(camino.locator('.tope')).toHaveCount(0);
	await expect.poll(() => enLaPuerta(camino.locator('.punta'), despacho('PRECIO_BASE'))).toBe(true);
});

test('cocheras: el tranvía va de parada en parada y la tabla de traza se rellena', async ({ page }) => {
	await abrir(page, 'G04-las-paradas-del-for');
	const donde = async () => (await page.locator('[data-id="tranvia"]').boundingBox())?.x ?? 0;
	const traza = page.getByRole('region', { name: 'Tabla de traza' });
	// Las filas que faltan guardan el sitio, pero no se leen.
	const filas = traza.getByRole('row');

	await adelante(page).click();
	await expect(filas.last()).toHaveText(/^2\s*1/);
	await expect.poll(donde).toBeGreaterThan(0);
	const primera = await donde();
	await adelante(page).click();
	await expect(filas.last()).toContainText('Intento 1');
	await adelante(page).click();
	await expect(filas.last()).toHaveText(/^2\s*2/);
	await expect.poll(donde).toBeGreaterThan(primera + 20);
	// Lo que se imprime sale en la tabla, así que no hay terminal aparte.
	await expect(page.getByRole('region', { name: 'Salida del programa' })).toHaveCount(0);
});
