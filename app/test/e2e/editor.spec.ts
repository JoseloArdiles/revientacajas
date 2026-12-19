// Pruebas del banco de pruebas del editor (`/dev/editor`) en Chromium, Firefox y WebKit (spike S4).
//
// QUÉ CUBREN Y QUÉ NO
//
// Playwright no puede pulsar un teclado físico español: sus teclas siguen la distribución de
// EE. UU. y, con Ctrl o Alt pulsados, no escribe texto. Por eso cada cosa que hace un teclado
// español se reproduce en dos mitades que sí se pueden comprobar:
//
// 1. AltGr. En Windows, AltGr llega como Ctrl + Alt. Se envía un `keydown` de verdad con Ctrl + Alt
//    y la tecla (`{`, `\`...) y se comprueba que CodeMirror **no lo detiene** (si un atajo lo
//    detuviera, el carácter no se escribiría). Después, el carácter llega con `insertText`, que es
//    como el sistema entrega el texto ya resuelto por la distribución del teclado.
// 2. Teclas muertas al estilo de Windows: un `keydown` con `key: "Dead"` que no escribe nada y,
//    después, el carácter compuesto (`é`, `^`...) con `insertText`.
// 3. Teclas muertas al estilo de macOS y Linux (composición, como un IME): solo en Chromium, que
//    deja simular una composición real con el protocolo de DevTools (`Input.imeSetComposition`).
//    En Firefox y WebKit se simula con eventos de composición sintéticos.
//
// Lo que queda para la prueba manual (docs/plan/spikes/s4-prueba-manual.md): el teclado físico de
// verdad (qué eventos manda cada navegador con AltGr y cada tecla muerta) y WebView2 en la app de
// escritorio, que Playwright no controla.

import { expect, test, type Locator, type Page } from '@playwright/test';

interface Entrada {
	evento: string;
	key: string;
	modificadores: string;
	detenido: boolean;
	dondeEditor: string;
}
interface Banco {
	registro: Entrada[];
	textoLibre: string;
	zonas: Record<string, string>;
}

function banco(page: Page): Promise<Banco> {
	return page.evaluate(() => (window as unknown as { bancoS4: Banco }).bancoS4);
}

async function abrir(page: Page, consulta = ''): Promise<{ zona: Locator; libre: Locator }> {
	await page.goto(`/dev/editor${consulta}`);
	const zona = page.locator('[data-editor="zona"] .cm-content');
	const libre = page.locator('[data-editor="libre"] .cm-content');
	await expect(zona).toBeVisible();
	await expect(libre).toBeVisible();
	return { zona, libre };
}

/** El texto del editor libre, esperando a que llegue a `esperado`. */
async function esperarTextoLibre(page: Page, esperado: string) {
	await expect.poll(async () => (await banco(page)).textoLibre).toBe(esperado);
}

/** AltGr + tecla en Windows: `keydown` con Ctrl + Alt (sin texto) y después el carácter. */
async function escribirConAltGr(page: Page, caracter: string) {
	await page.keyboard.down('Control');
	await page.keyboard.down('Alt');
	await page.keyboard.press(caracter);
	await page.keyboard.up('Alt');
	await page.keyboard.up('Control');
	await page.keyboard.insertText(caracter);
}

/** Tecla muerta al estilo de Windows: `keydown` «Dead» y después el carácter ya compuesto. */
async function teclaMuerta(page: Page, code: string, resultado: string) {
	await page.evaluate((code) => {
		const destino = document.activeElement;
		if (!destino) throw new Error('No hay nada enfocado');
		const opciones = { key: 'Dead', code, bubbles: true, cancelable: true };
		destino.dispatchEvent(new KeyboardEvent('keydown', opciones));
		destino.dispatchEvent(new KeyboardEvent('keyup', opciones));
	}, code);
	await page.keyboard.insertText(resultado);
}

// Teclas muertas del teclado español: (código físico, lo que llega, lo que se espera).
// `^` y `` ` `` comparten tecla (BracketLeft, con y sin Mayús); `´` y `¨`, la de Quote.
const MUERTAS: [string, string][] = [
	['BracketLeft', 'â'],
	['BracketLeft', 'à'],
	['Quote', 'é'],
	['Quote', 'ü'],
	['BracketLeft', '^'], // ^ y después espacio
	['BracketLeft', '`'], // ` y después espacio
	['Quote', '´'], // ´ y después espacio (U+00B4, no es el apóstrofo)
	['Quote', '¨'] // ¨ y después espacio
];

test.describe('CodeMirror se carga en diferido', () => {
	test('la portada no descarga el editor y /dev/editor sí', async ({ page }) => {
		const cuerpos: Promise<string>[] = [];
		page.on('response', (r) => {
			if (r.url().endsWith('.js')) cuerpos.push(r.text().catch(() => ''));
		});
		await page.goto('/');
		await page.waitForLoadState('networkidle');
		// `cm-scroller` es una clase que solo aparece dentro del código de `@codemirror/view`.
		expect((await Promise.all(cuerpos)).some((c) => c.includes('cm-scroller'))).toBe(false);

		cuerpos.length = 0;
		await abrir(page);
		expect((await Promise.all(cuerpos)).some((c) => c.includes('cm-scroller'))).toBe(true);
	});
});

test.describe('diagnóstico en una línea con tildes', () => {
	test('el subrayado de rustc cae justo sobre `monedass`', async ({ page }) => {
		const { zona } = await abrir(page);
		const linea = zona.locator('.cm-line').nth(3);
		await expect(linea).toContainText('¿Cuántas monedas quedan en el año?');
		const subrayado = zona.locator('.cm-lintRange-error');
		await expect(subrayado.first()).toBeVisible();
		expect((await subrayado.allTextContents()).join('')).toBe('monedass');
		// La ✕ del margen, una sola, en la línea 4.
		await expect(page.locator('[data-editor="zona"] .cm-lint-marker-error')).toHaveCount(1);
	});
});

test.describe('zonas editables', () => {
	test('se escribe dentro de la zona y fuera no', async ({ page }) => {
		const { zona } = await abrir(page);
		await zona.focus();
		// El cursor empieza al final de la zona.
		await page.keyboard.press('Backspace');
		await expect.poll(async () => (await banco(page)).zonas['arreglo']).toBe('monedas');

		// Fuera de la zona (principio del documento) no entra nada y se avisa.
		await page.keyboard.press('ControlOrMeta+Home');
		await page.keyboard.insertText('x');
		await expect(zona.locator('.cm-line').first()).toHaveText(
			'// Arregla la línea marcada: solo se escribe dentro del recuadro.'
		);
		await expect(page.locator('[data-editor="zona"] [role="status"]')).toContainText(
			'Aquí no se puede escribir'
		);

		// Seleccionar todo y borrar tampoco borra nada.
		await page.keyboard.press('ControlOrMeta+a');
		await page.keyboard.press('Delete');
		await expect(zona.locator('.cm-line')).toHaveCount(6);
		expect((await banco(page)).zonas['arreglo']).toBe('monedas');

		// Dentro de la zona, la barra de teclas sí escribe.
		await zona.locator('.cm-zona-editable').click();
		await page
			.locator('[data-editor="zona"] [role="toolbar"]')
			.getByRole('button', { name: /^\?, / })
			.click();
		await expect.poll(async () => (await banco(page)).zonas['arreglo']).toContain('?');
	});
});

test.describe('teclado español', () => {
	test('AltGr: { } [ ] | \\ # ~ @ llegan al editor', async ({ page }) => {
		const { libre } = await abrir(page);
		await libre.focus();
		const caracteres = ['{', '}', '[', ']', '|', '\\', '#', '~', '@'];
		for (const [i, c] of caracteres.entries()) {
			if (i > 0) await page.keyboard.insertText(' ');
			await escribirConAltGr(page, c);
		}
		// `{` y `[` se cierran solas (closeBrackets) y al escribir `}` y `]` se salta el cierre:
		// el resultado es exactamente lo tecleado.
		await esperarTextoLibre(page, '{ } [ ] | \\ # ~ @');

		// Ningún keydown con Ctrl + Alt fue detenido por CodeMirror.
		await expect
			.poll(async () => {
				const { registro } = await banco(page);
				return registro.filter(
					(r) => r.evento === 'keydown' && r.modificadores.startsWith('Ctrl+Alt') && caracteres.includes(r.key)
				).length;
			})
			.toBe(caracteres.length);
		const detenidos = (await banco(page)).registro.filter(
			(r) => r.evento === 'keydown' && caracteres.includes(r.key) && r.detenido
		);
		expect(detenidos).toEqual([]);
	});

	test('con los atajos originales de CodeMirror, AltGr + º (\\) se pierde', async ({ page }) => {
		const { libre } = await abrir(page, '?atajos=originales');
		await libre.focus();
		await page.keyboard.down('Control');
		await page.keyboard.down('Alt');
		await page.keyboard.press('\\');
		await page.keyboard.up('Alt');
		await page.keyboard.up('Control');
		// El atajo `Mod-Alt-\` (reindentar) se come la tecla: el keydown queda detenido.
		await expect
			.poll(async () =>
				(await banco(page)).registro.some((r) => r.evento === 'keydown' && r.key === '\\' && r.detenido)
			)
			.toBe(true);
	});

	test('teclas muertas al estilo de Windows: â à é ü ^ ` ´ ¨', async ({ page }) => {
		const { libre } = await abrir(page);
		await libre.focus();
		for (const [code, resultado] of MUERTAS) await teclaMuerta(page, code, resultado);
		await esperarTextoLibre(page, 'âàéü^`´¨');
		const muertasDetenidas = (await banco(page)).registro.filter(
			(r) => r.evento === 'keydown' && r.key === 'Dead' && r.detenido
		);
		expect(muertasDetenidas).toEqual([]);
	});

	test('teclas muertas con composición (macOS, Linux e IME)', async ({ page, browserName }) => {
		const { libre } = await abrir(page);
		await libre.focus();
		const pares: [string, string][] = [
			['´', 'é'],
			['¨', 'ü'],
			['^', '^'],
			['~', 'ñ']
		];
		if (browserName === 'chromium') {
			// Composición real: el navegador crea el texto provisional y lo confirma, como un IME.
			const cdp = await page.context().newCDPSession(page);
			for (const [provisional, final] of pares) {
				await cdp.send('Input.imeSetComposition', {
					text: provisional,
					selectionStart: 1,
					selectionEnd: 1
				});
				await cdp.send('Input.insertText', { text: final });
			}
		} else {
			// Firefox y WebKit: eventos de composición sintéticos alrededor del texto final.
			for (const [provisional, final] of pares) {
				await page.evaluate((datos) => {
					document.activeElement?.dispatchEvent(
						new CompositionEvent('compositionstart', { data: '', bubbles: true })
					);
					document.activeElement?.dispatchEvent(
						new CompositionEvent('compositionupdate', { data: datos, bubbles: true })
					);
				}, provisional);
				await page.keyboard.insertText(final);
				await page.evaluate((datos) => {
					document.activeElement?.dispatchEvent(
						new CompositionEvent('compositionend', { data: datos, bubbles: true })
					);
				}, final);
			}
		}
		await esperarTextoLibre(page, 'éü^ñ');
		const tipos = (await banco(page)).registro.map((r) => r.evento);
		expect(tipos).toContain('compositionstart');
		expect(tipos).toContain('compositionend');
	});

	test('tildes, eñe y signos de apertura escritos directamente', async ({ page }) => {
		const { libre } = await abrir(page);
		await libre.focus();
		await page.keyboard.insertText('¿Qué pasó, señor? ¡Año nuevo! á é í ó ú ü Ñ');
		await esperarTextoLibre(page, '¿Qué pasó, señor? ¡Año nuevo! á é í ó ú ü Ñ');
	});
});

test.describe('barra de teclas de Rust', () => {
	test('escribe en el cursor y se recorre con las flechas', async ({ page }) => {
		const { libre } = await abrir(page);
		await libre.focus();
		const barra = page.locator('[data-editor="libre"] [role="toolbar"]');
		await barra.getByRole('button', { name: /^\{, / }).click();
		await barra.getByRole('button', { name: /^->, / }).click();
		await barra.getByRole('button', { name: /^&mut, / }).click();
		await esperarTextoLibre(page, '{->&mut ');
		// El foco vuelve al editor para seguir escribiendo.
		await expect(libre).toBeFocused();

		// Una sola parada de Tab; dentro, flechas, Inicio y Fin.
		const botones = barra.getByRole('button');
		await expect(barra.locator('button[tabindex="0"]')).toHaveCount(1);
		await botones.first().focus();
		await page.keyboard.press('ArrowRight');
		await expect(botones.nth(1)).toBeFocused();
		await page.keyboard.press('End');
		await expect(botones.last()).toBeFocused();
		await page.keyboard.press('ArrowRight');
		await expect(botones.first()).toBeFocused();
	});
});

test.describe('teclado y foco', () => {
	test('Tab sangra con 4 espacios; Escape y Tab salen aunque pasen más de 2 s', async ({
		page
	}) => {
		const { libre } = await abrir(page);
		await libre.focus();
		await page.keyboard.press('Tab');
		await esperarTextoLibre(page, '    ');
		await expect(libre).toBeFocused();

		await page.keyboard.press('Escape');
		// CodeMirror, de serie, solo deja salir durante 2 segundos: esperamos más.
		await page.waitForTimeout(2500);
		await page.keyboard.press('Tab');
		await expect(libre).not.toBeFocused();
		await expect(
			page.locator('[data-editor="libre"] [role="toolbar"] button[tabindex="0"]')
		).toBeFocused();
		// Y no se ha escrito otro tabulador.
		expect((await banco(page)).textoLibre).toBe('    ');
	});
});

test.describe('código sobrio (K87)', () => {
	test('la sintaxis usa el color del texto; solo los comentarios llevan otro', async ({ page }) => {
		const { zona } = await abrir(page);
		const color = (l: Locator) => l.evaluate((e) => getComputedStyle(e).color);
		const base = await color(zona);
		const clave = zona.locator('.cr-clave').first();
		await expect(clave).toHaveText('fn');
		expect(await color(clave)).toBe(base);
		expect(await clave.evaluate((e) => getComputedStyle(e).fontWeight)).toBe('600');
		expect(await color(zona.locator('.cr-macro').first())).toBe(base);
		expect(await color(zona.locator('.cr-cadena').first())).toBe(base);
		expect(await color(zona.locator('.cr-comentario').first())).not.toBe(base);
	});
});

test.describe('código leíble con huecos', () => {
	test('cada hueco es un campo etiquetado y rellena el programa', async ({ page }) => {
		await page.goto('/dev/editor');
		const region = page.getByRole('region', { name: 'Código del reto, 9 líneas' });
		await expect(region.getByRole('listitem')).toHaveCount(9);
		await region.getByRole('textbox', { name: 'Hueco 1 de 2, línea 1' }).fill('String');
		await region.getByRole('textbox', { name: 'Hueco 2 de 2, línea 8' }).fill('carta');
		const programa = page.getByTestId('programa-relleno');
		await expect(programa).toContainText('fn sellar(sobre: String) {');
		await expect(programa).toContainText('sellar(carta);');
		// La misma gramática y las mismas clases que el editor.
		await expect(region.locator('.cr-clave').first()).toHaveText('fn');
		await expect(region.locator('.cr-comentario')).toContainText('¿quién es su dueño ahora?');
	});
});
