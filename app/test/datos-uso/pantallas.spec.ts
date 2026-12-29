// Las pantallas de los datos de uso (criterio A17, plan 4.11.8): la pregunta del plano, el ajuste, «Lo que se ha
// enviado» y borrarlo. Aquí el servidor lo hace la prueba.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { partidaEnLaParada } from '../e2e/jugador.ts';
import { entrarCon } from '../e2e/recorrido.ts';

interface Servidor {
	/** El número de sesión de cada lote que ha llegado. */
	lotes: string[];
	borrados: string[];
	caido: boolean;
}

async function conServidor(page: Page): Promise<Servidor> {
	const servidor: Servidor = { lotes: [], borrados: [], caido: false };
	await page.route('**/datos/v1/**', async (ruta) => {
		if (servidor.caido) return ruta.abort('internetdisconnected');
		const { sesion, hechos, sesiones } = JSON.parse(ruta.request().postData() ?? '{}') as {
			sesion?: string;
			hechos?: object[];
			sesiones?: string[];
		};
		if (hechos) {
			servidor.lotes.push(sesion!);
			return ruta.fulfill({ status: 202, json: { recibidos: hechos.length } });
		}
		servidor.borrados.push(...sesiones!);
		return ruta.fulfill({ status: 200, json: { borradas: sesiones!.length } });
	});
	return servidor;
}

/** La página se va, que es cuando se envía lo que queda, y vuelve. */
async function irseYVolver(page: Page) {
	await page.evaluate(() => {
		Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true });
		document.dispatchEvent(new Event('visibilitychange'));
		Object.defineProperty(document, 'visibilityState', { value: 'visible', configurable: true });
		document.dispatchEvent(new Event('visibilitychange'));
	});
}

async function sinFaltas(page: Page) {
	const { violations } = await new AxeBuilder({ page })
		.withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
		.analyze();
	expect(violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target).join(' ')}`)).toEqual([]);
	const sobra = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
	expect(sobra).toBeLessThanOrEqual(0);
}

const pregunta = (page: Page) => page.getByRole('region', { name: '¿Quieres compartir datos de uso?' });
const casilla = { name: 'Tengo 16 años o más' };

test('la pregunta del plano: pide la edad, comparte solo si se quiere y no vuelve a salir', async ({ page }) => {
	const servidor = await conServidor(page);
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'));
	await expect(pregunta(page)).toBeVisible();
	// No se lleva el foco, y los dos botones miden lo mismo.
	await expect(pregunta(page).locator(':focus')).toHaveCount(0);
	const si = pregunta(page).getByRole('button', { name: 'Compartir datos de uso' });
	const no = pregunta(page).getByRole('button', { name: 'Ahora no' });
	const [a, b] = [await si.boundingBox(), await no.boundingBox()];
	expect(Math.abs(a!.width - b!.width)).toBeLessThan(1);
	expect(a!.height).toBe(b!.height);
	await sinFaltas(page);

	await si.click();
	await expect(pregunta(page).getByRole('alert')).toHaveText(
		'Para compartir, marca antes «Tengo 16 años o más».'
	);
	await expect(pregunta(page).getByRole('checkbox', casilla)).toBeFocused();
	expect(servidor.lotes).toEqual([]);

	await pregunta(page).getByRole('checkbox', casilla).check();
	await si.click();
	await expect(pregunta(page)).toHaveCount(0);
	await expect(page.getByText('Datos de uso: compartiendo')).toBeVisible();
	await irseYVolver(page);
	await expect.poll(() => servidor.lotes.length).toBe(1);

	await page.reload();
	await expect(page.getByRole('heading', { name: 'Paradas de la Línea 1' })).toBeVisible();
	await expect(pregunta(page)).toHaveCount(0);
});

test('jugar sin contestar cuenta como «Ahora no»', async ({ page }) => {
	const servidor = await conServidor(page);
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'));
	await expect(pregunta(page)).toBeVisible();
	await page.goto('/distrito/1/caja/mostrador/rueda/1');
	await page.getByRole('button', { name: 'Saltar la escena' }).click();
	await expect(page.getByRole('button', { name: 'No lo sé todavía' })).toBeVisible();
	await page.goto('/plano');
	await expect(page.getByRole('heading', { name: 'Paradas de la Línea 1' })).toBeVisible();
	await expect(pregunta(page)).toHaveCount(0);
	await irseYVolver(page);
	expect(servidor.lotes).toEqual([]);
});

test('el ajuste se enciende con la misma pregunta, y lo enviado se ve, se descarga y se borra', async ({
	page
}) => {
	const servidor = await conServidor(page);
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'));
	await page.goto('/ajustes/datos');
	const interruptor = page.getByRole('switch', { name: 'Compartir datos de uso' });
	await expect(interruptor).not.toBeChecked();
	await interruptor.click();
	const dialogo = page.getByRole('dialog', { name: '¿Quieres compartir datos de uso?' });
	await expect(dialogo).toBeVisible();
	await sinFaltas(page);
	// Cerrar la pregunta sin contestar no enciende nada.
	await page.keyboard.press('Escape');
	await expect(interruptor).not.toBeChecked();
	await interruptor.click();
	await dialogo.getByRole('checkbox', casilla).check();
	await dialogo.getByRole('button', { name: 'Compartir datos de uso' }).click();
	await expect(interruptor).toBeChecked();
	await irseYVolver(page);
	await expect.poll(() => servidor.lotes.length).toBe(1);

	await page.getByRole('link', { name: 'Ver lo que se ha enviado' }).click();
	await expect(page.getByRole('heading', { name: 'Lo que se ha enviado' })).toBeVisible();
	const fila = page.getByRole('row', { name: /^Hoy, / });
	await expect(fila).toContainText('Enviada');
	await fila.getByRole('button', { name: 'Ver los hechos' }).click();
	await expect(page.getByText('Empieza la sesión. Pantalla')).toBeVisible();
	await page.getByText('Ver el texto tal cual (como salió)').click();
	await expect(page.getByRole('region', { name: /^Texto enviado/ })).toContainText('"tipo":"inicio"');
	// Cada nombre que sale en ese texto está explicado un poco más abajo.
	const enviado = await page.getByRole('region', { name: /^Texto enviado/ }).innerText();
	const nombres = new Set([...enviado.matchAll(/"([a-z_]+)":/g)].map(([, nombre]) => nombre!));
	expect(nombres).toContain('preguntar_seguridad');
	await page.getByText('Qué significa cada dato').click();
	await expect(page.getByRole('heading', { name: 'En cada envío' })).toBeVisible();
	const explicados = await page.locator('.significado dt').allInnerTexts();
	expect([...nombres].filter((nombre) => !explicados.includes(nombre))).toEqual([]);
	await sinFaltas(page);
	await page.setViewportSize({ width: 360, height: 740 });
	await sinFaltas(page);

	const bajada = page.waitForEvent('download');
	await page.getByRole('button', { name: 'Descargar lo enviado' }).click();
	expect((await bajada).suggestedFilename()).toMatch(/^revientacajas-datos-enviados-.*\.json$/);

	// Sin conexión lo dice y lo deja para luego; con ella, lo borra.
	servidor.caido = true;
	await page.getByRole('button', { name: 'Borrar lo enviado' }).click();
	const borrar = page.getByRole('dialog', { name: '¿Borrar lo enviado desde esta partida?' });
	await expect(borrar.getByRole('button', { name: 'Mantener lo enviado' })).toBeFocused();
	await borrar.getByRole('button', { name: 'Borrar lo enviado' }).click();
	await expect(borrar.getByRole('alert')).toContainText('No se ha podido borrar lo enviado.');
	servidor.caido = false;
	await borrar.getByRole('button', { name: 'Volver a intentarlo' }).click();
	await expect(borrar).toHaveCount(0);
	await expect(page.getByText('Borrada 1 sesión del servidor')).toBeVisible();
	await expect(fila).toContainText('Borrada');
	// Pide borrar también las que se quedaron sin salir: puede que alguna llegara y se perdiera la respuesta.
	expect(servidor.borrados).toContain(servidor.lotes[0]);

	await page.getByRole('link', { name: 'Volver a Ajustes' }).click();
	await interruptor.click();
	await expect(interruptor).not.toBeChecked();
	await expect(page.getByText('Ya no se comparte nada')).toBeVisible();
});

test('al borrar la partida se puede borrar también lo enviado', async ({ page }) => {
	const servidor = await conServidor(page);
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'));
	await pregunta(page).getByRole('checkbox', casilla).check();
	await pregunta(page).getByRole('button', { name: 'Compartir datos de uso' }).click();
	await expect(pregunta(page)).toHaveCount(0);
	await irseYVolver(page);
	await expect.poll(() => servidor.lotes.length).toBe(1);

	await page.goto('/ajustes/datos');
	await page.getByRole('button', { name: 'Borrar mi progreso' }).click();
	const dialogo = page.getByRole('dialog', { name: '¿Borrar la partida de Rosa?' });
	await expect(dialogo.getByRole('checkbox', { name: /Borrar también lo enviado/ })).toBeChecked();
	await sinFaltas(page);
	await dialogo.getByRole('button', { name: 'Borrar la partida de Rosa' }).click();
	await expect(page).toHaveURL(/\/partidas$/);
	// Pide borrar también las que se quedaron sin salir: puede que alguna llegara y se perdiera la respuesta.
	expect(servidor.borrados).toContain(servidor.lotes[0]);
});
