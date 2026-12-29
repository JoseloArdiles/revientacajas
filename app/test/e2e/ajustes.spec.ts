// Ajustes (P22), ¿Quién juega? (P02), los créditos (P24) y los paneles que se abren desde cualquier sitio.
// Cómo se ven, con axe y con el texto al 200 %, está en `tema.spec.ts`.
import { readFile } from 'node:fs/promises';
import { expect, test, type Page } from '@playwright/test';
import type * as Partida from '../../src/lib/partidas/partida.ts';

declare const partidas: typeof Partida;

/** Deja guardada una partida por alias, en ese orden: la última es la que se juega. */
async function conPartidas(page: Page, ...alias: string[]) {
	await page.goto('/dev/partidas');
	await page.waitForFunction(() => 'partidas' in window);
	for (const cual of alias) {
		await page.evaluate(async (alias) => {
			const abierta = await partidas.nuevaPartida();
			const { perfil } = abierta.motor.vista();
			await abierta.jugar({ tipo: 'CambiarPerfil', perfil: { ...perfil, alias } });
			await abierta.cerrar();
		}, cual);
	}
}

const interruptor = (page: Page, name: string) => page.getByRole('switch', { name });

test('cada ajuste se guarda al momento, y una sección se puede restablecer y deshacer', async ({
	page
}) => {
	await page.goto('/ajustes/aspecto');
	const modo = page.getByRole('radiogroup', { name: 'Modo de color' });
	const noche = modo.getByRole('radio', { name: 'Noche' });
	await noche.check();
	await expect(page.getByText('Cambio guardado.')).toBeVisible();
	await page.reload();
	await expect(noche).toBeChecked();

	await page.getByRole('button', { name: 'Restablecer esta sección' }).click();
	await expect(modo.getByRole('radio', { name: 'Como el sistema' })).toBeChecked();
	await page.getByRole('button', { name: 'Deshacer' }).click();
	await expect(noche).toBeChecked();
	await expect(page.locator('html')).toHaveAttribute('data-tema', 'noche');
});

test('los ajustes de juego van dentro de la partida', async ({ page }) => {
	await page.goto('/ajustes/juego');
	await expect(page.getByText('todavía no has empezado ninguna')).toBeVisible();

	await conPartidas(page, 'Rosa');
	await page.goto('/ajustes/juego');
	const seguridad = interruptor(page, 'Preguntar mi seguridad');
	const antes = await seguridad.isChecked();
	await seguridad.click();
	await page.getByRole('radio', { name: 'Tras 1 fallo o 90 segundos' }).check();
	await expect(page.getByText('Cambio guardado.')).toBeVisible();

	await page.getByRole('link', { name: 'Tu perfil' }).click();
	await page.getByLabel('Alias').fill('Rosa la Zurda');
	await page.getByLabel('Alias').press('Tab');
	await expect(page.getByText('Cambio guardado.')).toBeVisible();

	// El guardado espera medio segundo por si viene otro cambio.
	await page.waitForTimeout(700);
	await page.goto('/ajustes/juego');
	await expect(seguridad).toBeChecked({ checked: !antes });
	await expect(page.getByRole('radio', { name: 'Tras 1 fallo o 90 segundos' })).toBeChecked();
	await page.goto('/partidas');
	await expect(page.getByRole('button', { name: 'Jugar como Rosa la Zurda' })).toBeVisible();
});

test('se cambia de partida, se le pone otro alias, se borra y se recupera', async ({ page }) => {
	await conPartidas(page, 'Lince', 'Rosa');
	await page.goto('/partidas');
	const pared = page.getByRole('radiogroup', { name: 'Partidas guardadas' });
	await expect(pared.getByRole('radio')).toHaveCount(2);

	await pared.getByRole('radio', { name: 'Lince' }).check();
	await page.getByRole('button', { name: 'Cambiar el alias' }).click();
	const nombrar = page.getByRole('dialog');
	await nombrar.getByRole('textbox').fill('Gato');
	await nombrar.getByRole('button', { name: 'Cambiar el alias' }).click();
	await expect(nombrar).toBeHidden();

	await page.getByRole('button', { name: 'Jugar como Gato' }).click();
	await expect(page).toHaveURL('/');
	await expect(page.getByText('Gato')).toBeVisible();

	await page.goto('/partidas');
	await pared.getByRole('radio', { name: 'Rosa' }).check();
	await page.getByRole('button', { name: 'Borrar esta partida' }).click();
	const borrar = page.getByRole('dialog', { name: '¿Borrar la partida de Rosa?' });
	// Darle a Intro sin leer no borra nada.
	await expect(borrar.getByRole('button', { name: 'Mantener la partida' })).toBeFocused();
	await borrar.getByRole('button', { name: 'Borrar la partida de Rosa' }).click();
	await expect(pared.getByRole('radio')).toHaveCount(1);
	await page.getByRole('link', { name: 'Nueva partida' }).click();
	await page.getByRole('link', { name: 'Volver a las partidas' }).click();
	await expect(page).toHaveURL('/partidas');

	await page.goto('/ajustes/datos');
	await page.getByRole('button', { name: /Recuperar.*Rosa/ }).click();
	await expect(page.getByText('La partida de Rosa vuelve a estar entre las tuyas.')).toBeVisible();
	await page.goto('/partidas');
	await expect(pared.getByRole('radio')).toHaveCount(2);
});

test('exportar descarga la partida y lo dice con un telegrama', async ({ page }) => {
	await conPartidas(page, 'Rosa');
	await page.goto('/ajustes/datos');
	const bajada = page.waitForEvent('download');
	await page.getByRole('button', { name: 'Exportar progreso' }).click();
	expect(await readFile(await (await bajada).path(), 'utf8')).toMatch(/"alias":\s*"Rosa"/);
	await expect(page.getByText(/Progreso exportado: .*rosa/i)).toBeVisible();
});

test('el diario se puede guardar: recargar ya no lo pierde, y al apagarlo se borra', async ({ page }) => {
	await conPartidas(page, 'Rosa');
	const guardar = interruptor(page, 'Guardar el diario');
	const sesiones = async () => {
		const descarga = page.waitForEvent('download');
		await page.getByRole('button', { name: 'Exportar diario de sesión' }).click();
		return JSON.parse(await readFile(await (await descarga).path(), 'utf8')).sesiones.length as number;
	};
	await page.goto('/ajustes/datos');
	await expect(guardar).not.toBeChecked();
	await guardar.click();
	await expect(page.getByText('El diario se guarda desde ahora.')).toBeVisible();
	expect(await sesiones()).toBe(1);
	await page.reload();
	await expect(guardar).toBeChecked();
	expect(await sesiones()).toBe(2);
	await guardar.click();
	await expect(page.getByText('lo que había se ha borrado')).toBeVisible();
	expect(await sesiones()).toBe(1);
});

test('«?» y F1 abren los atajos, y los de una tecla se pueden apagar', async ({ page }) => {
	await page.goto('/ajustes/accesibilidad');
	await expect(page.getByRole('heading', { level: 2, name: 'Accesibilidad' })).toBeVisible();
	const atajos = page.getByRole('dialog', { name: 'Atajos de teclado' });
	await page.keyboard.press('?');
	await expect(atajos).toBeVisible();
	await atajos.getByRole('switch', { name: 'Atajos de una tecla' }).click();
	await page.keyboard.press('Escape');
	await expect(atajos).toBeHidden();
	// WebKit suelta el foco del diálogo unas centésimas después de cerrarlo: menos de lo que tarda una persona.
	await expect(page.locator('dialog:focus-within')).toHaveCount(0);

	await page.keyboard.press('?');
	await expect(atajos).toBeHidden();
	await page.keyboard.press('F1');
	await expect(atajos).toBeVisible();
});

test('en el móvil, Ajustes empieza por el índice', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await page.goto('/ajustes');
	await page.getByRole('link', { name: /Movimiento/ }).click();
	await expect(page.getByRole('heading', { level: 2, name: 'Movimiento' })).toBeVisible();
	await page.getByRole('link', { name: 'Todas las secciones' }).click();
	await expect(page).toHaveURL('/ajustes');

	await page.setViewportSize({ width: 1280, height: 900 });
	await page.goto('/ajustes');
	await expect(page).toHaveURL('/ajustes/aspecto');
});

test('los créditos dicen qué se ha usado, y una dirección mal copiada tiene salida', async ({ page }) => {
	await page.goto('/creditos');
	await expect(page.getByRole('heading', { level: 1, name: 'Créditos' })).toBeVisible();
	await expect(page.getByRole('link', { name: /CC BY/ }).first()).toBeVisible();

	await page.goto('/una-calle-que-no-existe');
	await expect(page.getByText('Esta página no existe en Herrumbre')).toBeVisible();
	await page.getByRole('link', { name: 'Ir a la portada' }).click();
	await expect(page).toHaveURL('/');
});

test('las líneas largas de código se parten en el móvil, y se puede pedir que no', async ({ page }) => {
	await page.setViewportSize({ width: 390, height: 844 });
	await page.goto('/dev/lamina?guion=G05-mover-string');
	const codigo = page.getByRole('region', { name: 'Código de la lámina' });
	await expect(codigo).toBeVisible();
	const sobra = () => codigo.evaluate((e) => e.scrollWidth - e.clientWidth);
	expect(await sobra()).toBe(0);
	// Lo que baja empieza más adentro que la línea.
	const larga = codigo.locator('li[data-linea="2"]');
	expect((await larga.boundingBox())!.height).toBeGreaterThan(
		1.5 * (await codigo.locator('li[data-linea="1"]').boundingBox())!.height
	);

	await page.goto('/ajustes/lectura');
	await page.getByRole('radio', { name: 'Nunca' }).check();
	await page.goto('/dev/lamina?guion=G05-mover-string');
	await expect(codigo).toBeVisible();
	expect(await sobra()).toBeGreaterThan(0);
});

test('las láminas como tabla y los fondos sencillos se eligen en Ajustes', async ({ page }) => {
	await page.goto('/ajustes/accesibilidad');
	await interruptor(page, 'Verlas como tabla').click();
	await page.goto('/ajustes/aspecto');
	await page.getByRole('radio', { name: 'Sencillos' }).check();
	await expect(page.locator('html')).toHaveAttribute('data-fondos', 'sencillos');
	await page.goto('/dev/lamina?guion=G05-mover-string');
	await expect(page.getByRole('region', { name: 'La lámina como tabla' })).toBeVisible();
});
