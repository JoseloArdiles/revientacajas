// Los ajustes que cambian cómo se leen las escenas, los textos y la ficha del Escribano (plan 3.12.3 a 3.12.9): cada uno,
// encendido y apagado. Cómo se ve la pantalla de Ajustes, con axe y con el texto al 200 %, está en `tema.spec.ts`.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Escritorio } from './escritorio.ts';
import { partidaEnLaParada } from './jugador.ts';
import { entrarCon } from './recorrido.ts';

type Bloque = Record<string, Record<string, unknown>>;

/** Cambia lo guardado en el bloque que manda. Se ve al cargar la página siguiente. */
const ajustar = (page: Page, cambios: Bloque) =>
	page.evaluate((cambios) => {
		const documento = JSON.parse(localStorage.getItem('rc.ajustes.v1') ?? '{"version":1}');
		const suyo = documento.partidas?.[documento.activa] ?? (documento.equipo ??= {});
		for (const [seccion, valores] of Object.entries(cambios)) suyo[seccion] = { ...suyo[seccion], ...valores };
		localStorage.setItem('rc.ajustes.v1', JSON.stringify(documento));
	}, cambios);

const cuenta = (page: Page) => page.getByRole('dialog').getByText(/^\d+ de \d+$/);
/** Las letras de la frase que todavía no tienen tinta. */
const porDecir = (page: Page) =>
	page.evaluate(() => [...(CSS.highlights.get('por-decir') ?? [])].map(String).join('').length);

test.describe('las escenas', () => {
	const primera = /La consigna del muelle es una pared de taquillas que sube hasta perderse de vista\./;

	async function enElPuerto(page: Page, cambios: Bloque) {
		await entrarCon(page, partidaEnLaParada(5, 'Rosa'));
		await ajustar(page, cambios);
		await page.goto('/distrito/5');
		await expect(page.getByRole('dialog').getByText(primera)).toBeAttached();
	}

	test('letra a letra: la primera pulsación completa la frase, y un doble clic no se come ninguna', async ({ page }) => {
		await enElPuerto(page, { lectura: { velocidad_texto: 'pausado' } });
		const frase = page.getByRole('dialog').getByText(primera);
		const boton = page.getByRole('button', { name: 'Siguiente' });
		// Falta por salir, pero la frase entera ya está en la página: el lector de pantalla la dice de una vez.
		expect(await porDecir(page)).toBeGreaterThan(20);
		await frase.click();
		expect(await porDecir(page)).toBe(0);
		await expect(cuenta(page)).toHaveText(/^1 de/);
		// Tras un clic en la frase, Intro sigue siendo «Siguiente».
		await expect(boton).toBeFocused();
		await frase.click();
		await expect(cuenta(page)).toHaveText(/^2 de/);
		expect(await porDecir(page)).toBeGreaterThan(0);
		// Dos clics seguidos: uno completa y el otro no cuenta.
		await boton.dblclick();
		await expect(cuenta(page)).toHaveText(/^2 de/);
		expect(await porDecir(page)).toBe(0);
		await page.waitForTimeout(450);
		// Y con la frase entera, avanzan una sola.
		await boton.dblclick();
		await expect(cuenta(page)).toHaveText(/^3 de/);
		// En el fondo no se avanza.
		await page.mouse.click(300, 60);
		await expect(cuenta(page)).toHaveText(/^3 de/);
		await expect(boton).toBeFocused();
	});

	test('sale entera de serie, y también si se piden menos animaciones o Lectura fácil', async ({ page }) => {
		await enElPuerto(page, {});
		expect(await porDecir(page)).toBe(0);
		await ajustar(page, { lectura: { velocidad_texto: 'pausado' }, movimiento: { animaciones: 'reducido' } });
		await page.reload();
		await expect(page.getByText(primera)).toBeVisible();
		expect(await porDecir(page)).toBe(0);
		await ajustar(page, { lectura: { facil: true }, movimiento: { animaciones: 'completo' } });
		await page.reload();
		await expect(page.getByText(primera)).toBeVisible();
		expect(await porDecir(page)).toBe(0);
	});

	test('avanzan solas si se pide, se pueden pausar, y repasar lo dicho las detiene', async ({ page }) => {
		await page.clock.install();
		await enElPuerto(page, { lectura: { avance_dialogos: 'automatico' } });
		await expect(cuenta(page)).toHaveText(/^1 de/);
		await page.clock.fastForward(15_000);
		await expect(cuenta(page)).toHaveText(/^2 de/);
		await page.getByRole('button', { name: 'Pausar' }).click();
		await page.clock.fastForward(30_000);
		await expect(cuenta(page)).toHaveText(/^2 de/);
		await page.getByText('Ver lo que se ha dicho').click();
		await page.getByRole('button', { name: 'Reanudar' }).click();
		await page.clock.fastForward(30_000);
		await expect(cuenta(page)).toHaveText(/^2 de/);
		await page.getByText('Ver lo que se ha dicho').click();
		await page.clock.fastForward(15_000);
		await expect(cuenta(page)).toHaveText(/^3 de/);

		// De serie, ni el botón ni el avance.
		await ajustar(page, { lectura: { avance_dialogos: 'manual' } });
		await page.reload();
		await expect(cuenta(page)).toHaveText(/^1 de/);
		await expect(page.getByRole('button', { name: 'Pausar' })).toHaveCount(0);
		await page.clock.fastForward(30_000);
		await expect(cuenta(page)).toHaveText(/^1 de/);
	});

	test('las vistas, y solo esas, se vuelven a ver desde el Cuaderno', async ({ page }) => {
		await enElPuerto(page, {});
		const titulo = await page.getByRole('dialog').getByRole('heading', { level: 1 }).innerText();
		await page.goto('/cuaderno/apuntes');
		await expect(page.getByRole('link', { name: /println!/ }).first()).toBeVisible();
		await expect(page.getByRole('button', { name: 'Volver a ver escenas' })).toHaveCount(0);

		await page.goto('/distrito/5');
		await page.getByRole('button', { name: 'Saltar la escena' }).click();
		await expect(page.getByRole('dialog', { name: titulo })).toBeHidden();
		await page.waitForTimeout(700);
		await page.goto('/cuaderno/apuntes');
		await page.getByRole('button', { name: 'Volver a ver escenas' }).click();
		const lista = page.getByRole('dialog', { name: 'Volver a ver escenas' });
		await expect(lista.getByRole('listitem')).toHaveText([titulo]);
		const suya = lista.getByRole('button', { name: titulo });
		await suya.click();
		const escena = page.getByRole('dialog', { name: titulo });
		await expect(escena.getByText(primera)).toBeVisible();
		await escena.getByRole('button', { name: 'Dejar de verla' }).click();
		await expect(escena).toBeHidden();
		await expect(suya).toBeFocused();
		await page.keyboard.press('Escape');
		await expect(lista).toBeHidden();
	});
});

test('los fondos se corren con el puntero, y los pilotos laten, solo si se pide y con las animaciones completas', async ({
	page,
	isMobile
}) => {
	test.skip(isMobile, 'Sin ratón no hay puntero que seguir');
	await entrarCon(page, partidaEnLaParada(5, 'Rosa'));
	const fondo = page.locator('dialog .fondo');
	const corrido = async () => {
		await page.goto('/distrito/5');
		await expect(fondo.locator('svg')).toBeAttached();
		await page.mouse.move(20, 200);
		await page.mouse.move(30, 210);
		return fondo.evaluate((f) => f.style.translate);
	};
	const latido = async () => {
		await page.goto('/dev/galeria');
		const boton = page.locator('.boton[aria-busy="true"]').first();
		return boton.evaluate((b) => getComputedStyle(b, '::before').animationName);
	};
	expect(parseFloat(await corrido())).toBeGreaterThan(6);
	expect(await latido()).toBe('ocupado');
	await ajustar(page, { movimiento: { paralaje: false, pilotos: false } });
	expect(await corrido()).toBe('');
	expect(await latido()).toBe('none');
	await ajustar(page, { movimiento: { paralaje: true, pilotos: true, animaciones: 'reducido' } });
	expect(await corrido()).toBe('');
	expect(await latido()).toBe('none');
});

test('los términos llevan detrás su original en inglés, si se quiere', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(5, 'Rosa'));
	const parrafo = page.getByText(/El mostrador es la/);
	// Lo que se lee: la definición de cada término también está en la página, pero cerrada.
	const seLee = (texto: string) => expect(parrafo).toContainText(texto, { useInnerText: true });
	const alPlan = async () => {
		await page.goto('/distrito/5/plan');
		await expect(page.getByRole('button', { name: 'pila', exact: true })).toBeVisible();
	};
	await alPlan();
	await seLee('pila (stack): cada función');
	await expect(parrafo.locator('i[lang="en"]').first()).toHaveText('stack');
	await ajustar(page, { lectura: { facil: true } });
	await alPlan();
	// Lectura fácil no lleva cursivas, y lo dice con palabras.
	await seLee('pila (en inglés, stack). Cada función');
	await ajustar(page, { lectura: { facil: false, terminos_ingles: false } });
	await alPlan();
	await seLee('pila: cada función');

	const enIngles = page.getByText('En inglés:');
	await page.goto('/cuaderno/glosario/pila');
	await expect(page.getByRole('heading', { name: 'Un ejemplo' })).toBeVisible();
	await expect(enIngles).toHaveCount(0);
	await ajustar(page, { lectura: { terminos_ingles: true } });
	await page.reload();
	await expect(enIngles).toHaveText('En inglés: stack.');
});

test.describe('la ficha del Escribano', () => {
	const mensaje = (page: Page) => page.getByRole('region', { name: /^Mensaje de rustc/ });

	async function fallar(page: Page, cambios: Bloque) {
		await page.goto('/dev/reto/R04.4');
		await ajustar(page, cambios);
		await page.reload();
		await page.getByRole('radio').first().check({ force: true });
		await page.getByRole('button', { name: 'Probar combinación' }).click();
		await expect(page.locator('#titulo-resultado')).toBeVisible();
	}

	test('el mensaje original, al lado de la traducción: en la ficha si cabe, y si no, en grande', async ({ page }) => {
		await page.setViewportSize({ width: 1024, height: 800 });
		await fallar(page, { juego: { mensaje_rustc: 'al-lado' } });
		const nota = page.locator('[data-nota="0"]');
		/** La primera nota, a la derecha del mensaje y a la altura de su primera línea. */
		const enfrente = (raiz = page.locator('main')) =>
			expect(async () => {
				const suya = (await raiz.locator('[data-nota="0"]').boundingBox())!;
				const original = (await raiz.getByRole('region', { name: /^Mensaje de rustc/ }).boundingBox())!;
				expect(suya.x).toBeGreaterThanOrEqual(original.x + original.width);
				expect(Math.abs(suya.y - original.y)).toBeLessThan(12);
			}).toPass({ timeout: 5000 });
		await expect(nota).toBeVisible();
		await enfrente();

		const grande = page.getByRole('button', { name: 'Ver al lado de la traducción' });
		await expect(grande).toHaveCount(0);
		await page.setViewportSize({ width: 1280, height: 800 });
		// Con el teclado: Safari no da el foco a un botón al pulsarlo con el ratón, y no habría a dónde devolverlo.
		await grande.press('Enter');
		await enfrente(page.getByRole('dialog'));
		await page.keyboard.press('Escape');
		await expect(grande).toBeFocused();

		// En un móvil no caben de ninguna manera: las notas van debajo, como siempre.
		await page.setViewportSize({ width: 390, height: 844 });
		await expect(grande).toHaveCount(0);
		await expect(nota).toBeVisible();
	});

	test('las notas se quitan en la propia ficha, y se recuerda', async ({ page }) => {
		await fallar(page, { juego: { mensaje_rustc: 'desplegado' } });
		const notas = page.getByRole('switch', { name: 'Notas en español' });
		await expect(page.locator('[data-nota]')).not.toHaveCount(0);
		await notas.click();
		await expect(page.locator('[data-nota]')).toHaveCount(0);
		await expect(mensaje(page)).toContainText('have incompatible types');
		await page.goto('/ajustes/lectura');
		expect(await page.evaluate(() => localStorage.getItem('rc.ajustes.v1'))).toContain('"notas_rustc":false');
	});

	test('sin el código de error dice lo mismo, y el mensaje original no se toca', async ({ page }) => {
		await fallar(page, { juego: { mensaje_rustc: 'desplegado', codigo_error: false } });
		const ficha = page.locator('.papel.escribano').first();
		await expect(ficha).toContainText('no compila. El molde del valor no es el que se pide.');
		await expect(ficha).toContainText('Explicación larga del error');
		await expect(ficha).not.toContainText('Artículo');
		await expect(mensaje(page)).toContainText('error[E0308]');
		await fallar(page, { juego: { codigo_error: true } });
		await expect(ficha).toContainText('Artículo E0308: el molde del valor');
	});

	test('los consejos para lector de pantalla salen solo si se piden', async ({ page }) => {
		await fallar(page, { juego: { mensaje_rustc: 'desplegado' } });
		const consejo = page.getByText('Consejo para lector de pantalla');
		await expect(consejo).toHaveCount(0);
		await fallar(page, { acceso: { consejos_lector: true } });
		// Uno con el código, y otro con el mensaje original.
		await expect(consejo).toHaveCount(2);
		await consejo.first().click();
		await expect(page.getByText(/sube el nivel de puntuación de tu lector/)).toBeVisible();
	});
});

test('los colores para daltonismo cambian lo que está bien y lo que falla, y las láminas se quedan sin ellos', async ({
	page
}) => {
	const colores = async (cual: string) => {
		await page.goto('/ajustes/accesibilidad');
		const grupo = page.getByRole('radiogroup', { name: 'Colores para daltonismo' });
		await grupo.getByRole('radio', { name: cual, exact: true }).check({ force: true });
		return page.evaluate(() => {
			const de = (donde: Element) => {
				const muestra = donde.appendChild(document.createElement('i'));
				const todos = ['exito', 'error', 'aviso', 'info'].map((n) => {
					muestra.style.color = `var(--${n})`;
					return getComputedStyle(muestra).color;
				});
				muestra.remove();
				return todos;
			};
			const lamina = document.body.appendChild(Object.assign(document.createElement('div'), { className: 'lamina' }));
			const suyos = { fuera: de(document.body), dentro: de(lamina) };
			lamina.remove();
			return suyos;
		});
	};
	const deSerie = await colores('No');
	const rojoVerde = await colores('Rojo y verde');
	const azulAmarillo = await colores('Azul y amarillo');
	await expect(page.locator('html')).toHaveAttribute('data-daltonismo', 'azul-amarillo');
	for (let i = 0; i < 4; i++) {
		expect(azulAmarillo.fuera[i], `color ${i}`).not.toBe(deSerie.fuera[i]);
	}
	expect(azulAmarillo.fuera).not.toEqual(rojoVerde.fuera);
	// Dentro de una lámina, los colores son los de la memoria: ahí mandan el icono y la palabra.
	expect(deSerie.dentro).toEqual(deSerie.fuera);
	expect(new Set(azulAmarillo.dentro).size).toBe(1);
	expect(new Set(rojoVerde.dentro).size).toBe(1);
});

test('en el escritorio, Ctrl agranda la ventana, se recuerda, y se puede apagar', async ({ page }) => {
	const escritorio = await Escritorio.en(page);
	const pedidos = () => escritorio.de('plugin:webview|set_webview_zoom');
	const zoom = () => pedidos().at(-1)?.value;
	await page.goto('/ajustes/accesibilidad');
	await expect.poll(zoom).toBe(1);
	await page.keyboard.press('Control++');
	await expect.poll(zoom).toBe(1.1);
	await page.keyboard.down('Control');
	await page.mouse.wheel(0, -100);
	await expect.poll(zoom).toBe(1.25);
	await page.mouse.wheel(0, 100);
	await page.keyboard.up('Control');
	await expect.poll(zoom).toBe(1.1);
	const antes = pedidos().length;
	await page.reload();
	await expect.poll(() => pedidos().length).toBeGreaterThan(antes);
	expect(zoom()).toBe(1.1);
	await page.keyboard.press('Control+0');
	await expect.poll(zoom).toBe(1);
	await page.keyboard.press('Control+-');
	await expect.poll(zoom).toBe(0.9);
	// Apagado, vuelve a su tamaño y las teclas no hacen nada.
	await page.getByRole('switch', { name: 'Zoom de la ventana con Ctrl' }).click();
	await expect.poll(zoom).toBe(1);
	const cuantos = pedidos().length;
	await page.keyboard.press('Control++');
	await page.waitForTimeout(200);
	expect(pedidos()).toHaveLength(cuantos);
});

test('la política de privacidad tiene su versión fácil, y el texto completo sigue a mano', async ({ page }) => {
	await page.goto('/privacidad');
	const facil = page.getByText('La IP es el número de tu conexión a internet.');
	const tabla = page.getByText('Los totales de cada mes', { exact: true });
	await expect(tabla).toBeVisible();
	await expect(facil).toHaveCount(0);

	await ajustar(page, { lectura: { facil: true } });
	await page.reload();
	await expect(facil).toBeVisible();
	await expect(page.getByRole('heading', { name: 'Lo que puedes hacer' })).toHaveCount(1);
	await expect(tabla).toBeHidden();
	await page.getByText('Ver el texto completo, con las tablas').click();
	await expect(tabla).toBeVisible();
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations.map((v) => v.id)).toEqual([]);
	await page.screenshot({ path: 'test-results/privacidad-facil.png', fullPage: true });
});
