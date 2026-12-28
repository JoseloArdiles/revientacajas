// Las piezas del juego, una a una (plan 7.6.3), y unas pocas pantallas con otros perfiles.
//
// 1. En la galería (`/dev/galeria`), en un reto suelto (`/dev/reto/ID`) y en el banco de la lámina: que cada pieza se
//    maneja con el teclado, dice con palabras lo mismo que dibuja y lleva el papel que le toca. Aquí va solo lo que no
//    miran ya `accesibilidad`, `ajustes`, `atajos`, `expediente`, `lamina` y `tema`, ni las pruebas de unidad.
// 2. `@perfiles`: la portada, una hucha, el plano, el estuche y Ajustes en dos móviles, con colores forzados, de día y con
//    el texto al 200 %. Los perfiles están en `playwright.config.ts`.
// 3. `@forzados`: con los colores forzados del sistema no hay sombras, ni degradados, ni fondos de color. Se comparan
//    fotos de cada pieza para saber si lo elegido, el foco y lo acertado se siguen distinguiendo.
//
//     npx playwright test componentes --project=chromium
//     npx playwright test componentes --project=movil-android --project=movil-iphone --project=colores-forzados \
//         --project=dia --project=texto-200
import { readdirSync, readFileSync } from 'node:fs';
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { angulos } from '../../src/lib/cerradura/dial.ts';
import { type GuionResuelto, initSync, MotorLaminas } from '../../src/lib/nucleo/generado/laminas.js';
import { Escritorio } from './escritorio.ts';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { abrirCaja, entrarCon, quieta, repetirCaja, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

const contenido = new URL('../../static/contenido/distritos/', import.meta.url);
/** Los textos de los distritos, como los descarga el juego. */
const distritos = () =>
	readdirSync(contenido)
		.filter((archivo) => archivo.endsWith('.json') && !archivo.includes('.facil.'))
		.map((archivo) => readFileSync(new URL(archivo, contenido), 'utf8'));

interface RetoDelContenido {
	id: string;
	codigo: { texto: string; marcas?: { desde: number }[] };
}

/** El código de un reto, tal como está en el contenido: contra él se mira lo que sale en pantalla. */
function codigoDe(id: string): RetoDelContenido['codigo'] {
	for (const texto of distritos()) {
		const { retos } = JSON.parse(texto) as { retos: RetoDelContenido[] };
		const suyo = retos.find((r) => r.id === id);
		if (suyo) return suyo.codigo;
	}
	throw new Error(`No hay ningún reto ${id}`);
}

/** Como si se hubieran elegido en otra visita. */
async function conAjustes(page: Page, equipo: Record<string, Record<string, unknown>>) {
	await page.addInitScript((valor) => {
		if (localStorage.getItem('rc.ajustes.v1') === null) localStorage.setItem('rc.ajustes.v1', valor);
	}, JSON.stringify({ version: 1, activa: null, equipo }));
}

async function abrirReto(page: Page, id: string) {
	await page.goto(`/dev/reto/${id}`);
	await expect(page.locator('#titulo-reto')).toBeVisible();
	await quieta(page);
}

/** Escribe en los huecos de un reto y lo prueba. */
async function rellenar(page: Page, id: string, ...valores: string[]) {
	await abrirReto(page, id);
	for (const [i, valor] of valores.entries()) await page.locator('.codigo .hueco').nth(i).fill(valor);
	await page.getByRole('button', { name: 'Probar combinación' }).click();
	await seExplica(page);
}

/** Las partidas de las pruebas no han visto ninguna escena: se saltan según salen. */
async function sinEscenas(page: Page) {
	const saltar = page.getByRole('button', { name: 'Saltar la escena' });
	await page.addLocatorHandler(saltar, () => saltar.click().catch(() => undefined), { noWaitAfter: true });
}

async function abrirGaleria(page: Page) {
	await page.goto('/dev/galeria');
	await expect(page.getByRole('heading', { name: 'Ruedas, pestillos y barras' })).toBeVisible();
	await quieta(page);
}

// ---------------------------------------------------------------------------------------------
// 1. Las piezas
// ---------------------------------------------------------------------------------------------

test.describe('el dial y las opciones', () => {
	const dial = (page: Page) => page.getByTestId('dial');

	/** Hacia dónde mira la aguja y dónde está la marca elegida, desde el centro del dial. En grados; 0 es arriba. */
	const rumbos = (page: Page) =>
		dial(page).evaluate((este) => {
			const centro = (cual: string) => {
				const { x, y, width, height } = este.querySelector(cual)!.getBoundingClientRect();
				return { x: x + width / 2, y: y + height / 2 };
			};
			const grados = (x: number, y: number) => (Math.atan2(x, -y) * 180) / Math.PI;
			const [pomo, marca] = [centro('.pomo'), centro('.marca.elegida .chapa')];
			const { a, b } = new DOMMatrix(getComputedStyle(este.querySelector('.aguja')!).transform);
			return { aguja: grados(b, -a), marca: grados(marca.x - pomo.x, marca.y - pomo.y) };
		});

	test('las opciones son botones de opción de verdad, y la aguja del dial va a la elegida', async ({ page, browserName }) => {
		await abrirReto(page, 'R00.8');
		const opciones = page.getByRole('radiogroup', { name: 'Tu respuesta' }).getByRole('radio');
		await expect(opciones).toHaveCount(4);
		const nombres = await opciones.evaluateAll((todas) => todas.map((o) => (o as HTMLInputElement).name));
		expect(new Set(nombres).size, 'un solo grupo').toBe(1);
		expect(nombres[0]).not.toBe('');
		await expect(dial(page)).not.toHaveAttribute('data-elegida');

		const elegida = async (cual: number) => {
			await expect(opciones.nth(cual)).toBeChecked();
			await expect(page.getByRole('radio', { checked: true })).toHaveCount(1);
			await expect(dial(page)).toHaveAttribute('data-elegida', String(cual));
			await quieta(page);
			const { aguja, marca } = await rumbos(page);
			expect(Math.abs(aguja - angulos(4)[cual]!), `la aguja mira a ${aguja}°`).toBeLessThan(1);
			expect(Math.abs(marca - angulos(4)[cual]!), `la marca está a ${marca}°`).toBeLessThan(1);
		};
		await opciones.first().focus();
		await page.keyboard.press('Space');
		await elegida(0);
		for (const [tecla, cual] of [
			['ArrowDown', 1],
			['ArrowRight', 2],
			['ArrowUp', 1],
			['ArrowLeft', 0]
		] as const) {
			await page.keyboard.press(tecla);
			await elegida(cual);
		}
		// De la primera a la última, por ser un grupo de verdad. WebKit no da nunca la vuelta: se para en el extremo.
		await page.keyboard.press('ArrowUp');
		await elegida(browserName === 'webkit' ? 0 : 3);
	});

	test('el dial no existe para el teclado ni para el lector, pero se puede tocar y girar', async ({ page }) => {
		await abrirReto(page, 'R00.8');
		const opciones = page.getByRole('radio');
		await expect(dial(page)).toHaveAttribute('aria-hidden', 'true');
		await expect(dial(page).locator('a, button, input, select, textarea, [tabindex]')).toHaveCount(0);
		await expect(dial(page).locator('svg')).toHaveAttribute('focusable', 'false');

		await dial(page).locator('.marca').nth(2).click();
		await expect(opciones.nth(2)).toBeChecked();
		await quieta(page);

		// Girar el mando: se agarra por el centro y se lleva hasta el 1.
		const sitio = async (cual: Locator) => {
			const { x, y, width, height } = (await cual.boundingBox())!;
			return [x + width / 2, y + height / 2] as const;
		};
		await page.mouse.move(...(await sitio(dial(page).locator('.mango'))));
		await page.mouse.down();
		await page.mouse.move(...(await sitio(dial(page).locator('.marca .chapa').first())), { steps: 5 });
		await page.mouse.up();
		await expect(opciones.first()).toBeChecked();
	});

	for (const [animaciones, gira] of [
		['completo', true],
		['ninguno', false]
	] as const) {
		test(gira ? 'con «Completas», la aguja gira' : 'con «Mínimas», la aguja salta sin transición', async ({ page }) => {
			await page.emulateMedia({ reducedMotion: 'no-preference' });
			await conAjustes(page, { movimiento: { animaciones } });
			await abrirReto(page, 'R00.8');
			await expect(page.locator('html')).toHaveAttribute('data-movimiento', animaciones);
			const enMarcha = await dial(page).evaluate(async (este) => {
				document.querySelector<HTMLInputElement>('.opciones input')!.click();
				await new Promise(requestAnimationFrame);
				return este.getAnimations({ subtree: true }).length;
			});
			if (gira) expect(enMarcha).toBeGreaterThan(0);
			else {
				expect(enMarcha).toBe(0);
				expect(Math.abs((await rumbos(page)).aguja - angulos(4)[0]!)).toBeLessThan(1);
			}
		});
	}

	test('en «¿Compila?», cada opción dice de qué lado es, y el dial marca el lado', async ({ page }) => {
		await abrirReto(page, 'R00.9');
		const opciones = page.getByRole('radiogroup', { name: 'Tu respuesta' }).getByRole('radio');
		await expect(opciones).toHaveCount(5);
		for (let i = 0; i < 5; i++) {
			await expect(opciones.nth(i)).toHaveAccessibleDescription(i < 2 ? /^Sí, compila/ : /^No compila/);
		}
		const lado = dial(page).locator('.elegido .sector');
		await expect(lado).toHaveCount(0);
		// Al pulsarla con el ratón, WebKit no le da el foco.
		await opciones.nth(1).focus();
		await page.keyboard.press('Space');
		await expect(lado).toHaveText('compila');
		// Los dos lados son el mismo grupo: con la flecha se pasa del uno al otro.
		await page.keyboard.press('ArrowDown');
		await expect(opciones.nth(2)).toBeChecked();
		await expect(opciones.nth(1)).not.toBeChecked();
		await expect(lado).toHaveText('no compila');
	});

	test('si puede haber varias buenas, son casillas y no hay aguja que mire a una', async ({ page }) => {
		await abrirReto(page, 'R02.19');
		const grupo = page.getByRole('group', { name: 'Tu respuesta' });
		const casillas = grupo.getByRole('checkbox');
		await expect(casillas).toHaveCount(4);
		await expect(page.getByRole('radio')).toHaveCount(0);
		for (const cual of [0, 2]) {
			await casillas.nth(cual).focus();
			await page.keyboard.press('Space');
		}
		await expect(grupo.getByRole('checkbox', { checked: true })).toHaveCount(2);
		await page.keyboard.press('Space');
		await expect(casillas.nth(2)).not.toBeChecked();
		await expect(casillas.first()).toBeChecked();
		await expect(page.locator('[data-testid="dial"][data-elegida]')).toHaveCount(0);
	});
});

test.describe('ruedas, pestillos, barras y alarmas', () => {
	test('las ruedas dicen lo mismo que su dibujo', async ({ page }) => {
		await abrirGaleria(page);
		const ruedas = page.getByTestId('ruedas');
		await expect(ruedas.getByText('Ruedas alineadas: 2 de 6', { exact: true })).toBeVisible();
		await expect(ruedas.getByText('La rueda 3 vuelve después de la rueda 4', { exact: true })).toBeVisible();
		await expect(ruedas.locator('.rueda')).toHaveCount(6);
		await expect(ruedas.locator('.rueda.Alineada')).toHaveCount(2);
		await expect(ruedas.locator('.rueda').nth(2)).toHaveClass(/EnEspera/);
		// Para el lector solo están las frases: ni el dibujo ni los números de debajo.
		const frases = (await ruedas.ariaSnapshot()).trim().split('\n');
		expect(frases).toHaveLength(2);
		expect(frases.every((f) => f.startsWith('- paragraph'))).toBe(true);
	});

	test('los pestillos y las alarmas dicen lo mismo que su dibujo', async ({ page }) => {
		await abrirGaleria(page);
		const pestillos = page.locator('.pestillos');
		await expect(pestillos).toContainText('0 de 15 pestillos retirados');
		// Hay dos tiras, la ancha y la estrecha, y se ve una.
		await expect(pestillos.locator('ol:visible')).toHaveCount(1);
		await expect(pestillos.locator('ol:visible li')).toHaveCount(15);
		await expect(pestillos.locator('ol:not([aria-hidden="true"])')).toHaveCount(0);

		const alarmas = page.getByRole('main').getByTestId('alarmas');
		const comprobar = async (cuantas: number[]) => {
			await expect(alarmas).toHaveText(cuantas.map((n) => `Alarmas: ${n} de 3`));
			for (const [i, n] of cuantas.entries()) {
				// La encendida es un octógono: no depende del rojo.
				await expect(alarmas.nth(i).locator('svg.rojo')).toHaveCount(n);
				await expect(alarmas.nth(i).locator('svg')).toHaveCount(3);
			}
		};
		await comprobar([0, 1, 3]);
		await page.getByRole('button', { name: 'Que salte la alarma' }).click();
		await comprobar([0, 2, 3]);
	});

	/** Cada barra: su nombre, lo que dice, su valor y cuánto está llena de verdad, de 0 a 100. */
	const barras = (page: Page) =>
		page.getByRole('progressbar').evaluateAll((todas) =>
			todas.map((barra) => {
				const { paddingLeft, paddingRight } = getComputedStyle(barra);
				const hueco = barra.clientWidth - parseFloat(paddingLeft) - parseFloat(paddingRight);
				return {
					nombre: barra.getAttribute('aria-label'),
					dice: barra.getAttribute('aria-valuetext'),
					topes: [barra.getAttribute('aria-valuemin'), barra.getAttribute('aria-valuemax')].join(),
					vale: Number(barra.getAttribute('aria-valuenow')),
					llena: (100 * barra.firstElementChild!.getBoundingClientRect().width) / hueco
				};
			})
		);

	test('las barras dicen su cifra, sin porcentaje si hay menos de 10 casos', async ({ page }) => {
		await abrirGaleria(page);
		const [pocas, bastantes] = await barras(page);
		expect(pocas).toMatchObject({ nombre: 'Ruedas a la primera', dice: '3 de 7', topes: '0,100', vale: 43 });
		expect(bastantes).toMatchObject({ nombre: 'Llaves pulidas', topes: '0,100', vale: 75 });
		expect(bastantes?.dice).toMatch(/^75\s%$/);
		// Y la cifra se lee al lado.
		await expect(page.locator('.con-cifra')).toHaveText([/3 de 7$/, /75\s%$/]);
	});

	test('en el expediente, cada barra tiene nombre, su cifra al lado y se llena lo que dice', async ({ page }) => {
		await entrarCon(page, partidaEnLaParada(2, 'Rosa', { haceDias: 5 }), '/expediente');
		await expect(page.getByRole('progressbar', { name: 'Pestillos' })).toBeVisible();
		await quieta(page);
		const todas = await barras(page);
		expect(todas.length).toBeGreaterThan(3);
		for (const { nombre, dice, topes, vale, llena } of todas) {
			expect(nombre).toMatch(/\S/);
			expect(topes, `${nombre}`).toBe('0,100');
			expect(Math.abs(llena - vale), `${nombre}: dice ${vale} y se llena ${llena}`).toBeLessThan(1.5);
			expect(dice, `${nombre}`).toMatch(/\d/);
		}
		const conCifra = await page
			.locator('dd:has([role="progressbar"])')
			.evaluateAll((filas) =>
				filas.map((fila) => [
					fila.querySelector('.cifra')?.textContent?.trim(),
					fila.querySelector('[role="progressbar"]')!.getAttribute('aria-valuetext')
				])
			);
		expect(conCifra.length).toBeGreaterThan(2);
		for (const [escrita, dicha] of conCifra) expect(dicha).toBe(escrita);
	});
});

test.describe('el interruptor y el regulador', () => {
	test('el interruptor se cambia con Espacio y con Intro, y se lee «Sí» o «No»', async ({ page }) => {
		await abrirGaleria(page);
		const calma = page.getByRole('switch', { name: 'Modo calma', exact: true });
		const palabra = (cual: Locator) => cual.locator('.estado span').filter({ visible: true });
		await expect(calma).toHaveAttribute('aria-checked', 'false');
		await expect(palabra(calma)).toHaveText('No');
		await calma.focus();
		await page.keyboard.press('Space');
		await expect(calma).toHaveAttribute('aria-checked', 'true');
		await expect(palabra(calma)).toHaveText('Sí');
		await page.keyboard.press('Enter');
		await expect(calma).toHaveAttribute('aria-checked', 'false');

		const mono = page.getByRole('switch', { name: 'Audio en mono' });
		await expect(mono).toBeDisabled();
		await mono.click({ force: true });
		await expect(mono).toHaveAttribute('aria-checked', 'false');
		await expect(page.getByRole('switch', { name: 'Subtítulos de sonido' })).toBeChecked();
	});

	test('el regulador se mueve con las flechas, Inicio y Fin, y dice su valor en palabras', async ({ page }) => {
		await abrirGaleria(page);
		const mandos = [
			{ nombre: 'Volumen general', id: 'volumen', escrito: (v: string) => `${v} %`, dicho: (v: string) => `${v} por ciento` },
			{ nombre: 'Velocidad', id: 'velocidad', escrito: (v: string) => v, dicho: (v: string) => v }
		] as const;
		const pasos = {
			volumen: {
				empieza: '80',
				teclas: { ArrowRight: '85', ArrowUp: '90', ArrowLeft: '85', ArrowDown: '80' },
				topes: ['0', '5', '100', '95']
			},
			velocidad: {
				empieza: '1×',
				teclas: { ArrowRight: '1,5×', ArrowUp: '2×', ArrowLeft: '1,5×', ArrowDown: '1×' },
				topes: ['0,5×', '0,75×', '2×', '1,5×']
			}
		};
		for (const { nombre, id, escrito, dicho } of mandos) {
			const mando = page.getByRole('slider', { name: nombre });
			const { empieza, teclas, topes } = pasos[id];
			const marca = async (valor: string) => {
				await expect(page.locator(`output[for="${id}"]`)).toHaveText(escrito(valor));
				await expect(mando).toHaveAttribute('aria-valuetext', dicho(valor));
			};
			await marca(empieza);
			await mando.focus();
			for (const [tecla, queda] of Object.entries(teclas)) {
				await page.keyboard.press(tecla);
				await marca(queda);
			}
			const [minimo, siguiente, maximo, anterior] = topes as [string, string, string, string];
			for (const [tecla, queda] of [
				['Home', minimo],
				['ArrowLeft', minimo], // de ahí no baja
				['ArrowRight', siguiente],
				['End', maximo],
				['ArrowRight', maximo], // ni de aquí sube
				['ArrowLeft', anterior]
			] as const) {
				await page.keyboard.press(tecla);
				await marca(queda);
			}
		}
	});
});

test.describe('la ficha del Escribano', () => {
	const mensaje = (page: Page) => page.getByRole('region', { name: /^Mensaje de rustc/ });

	test('dice cómo se arregla, trae el mensaje original y lleva al Libro', async ({ page }) => {
		const jugador = new Jugador(page, 5);
		const suya = page.getByRole('region', { name: 'Ficha del Escribano: artículo E0382' });
		// El Escribano es amable con quien ya había dicho que no compilaba.
		for (const [bien, dice] of [
			[true, 'Conforme: no compila, tal como usted dijo.'],
			[false, 'Con su permiso: no compila.']
		] as const) {
			await abrirReto(page, 'R05.1');
			await jugador.contestar(bien);
			await seExplica(page);
			await expect(suya).toContainText(dice);
		}
		await expect(suya.getByRole('heading', { name: 'Cómo se arregla' })).toBeVisible();
		await expect(suya.getByRole('listitem').first()).toContainText('Coste:');

		// El mensaje es el de `rustc`, en inglés, y sus notas están en español.
		await expect(mensaje(page)).toBeVisible();
		await expect(mensaje(page).locator('[lang="en"]').first()).toContainText('error[E0382]: borrow of moved value');
		await expect(mensaje(page).locator('[data-nota]').first()).toHaveText(/\S/);
		await expect(mensaje(page).locator('[lang="en"] [data-nota], [data-nota] [lang="en"]')).toHaveCount(0);

		const libro = suya.getByRole('link', { name: /^Leer en el Libro: \d+(\.\d+)*\. \S/ });
		await expect(libro).toHaveAttribute('href', /^https:\/\/book\.rustlang-es\.org\/\S+$/);
		const larga = suya.getByRole('link', { name: 'Explicación larga de E0382 (en inglés)' });
		await expect(larga).toHaveAttribute('href', 'https://doc.rust-lang.org/error_codes/E0382.html');
		await expect(larga).toHaveAttribute('hreflang', 'en');
	});

	for (const { leidas, ajuste, abierto } of [
		{ leidas: 0, ajuste: undefined, abierto: true },
		{ leidas: 10, ajuste: undefined, abierto: false },
		{ leidas: 10, ajuste: 'desplegado', abierto: true }
	]) {
		const como = ajuste ? ', pero con el ajuste «Desplegado»' : '';
		test(`con ${leidas} fichas leídas${como}, el mensaje original sale ${abierto ? 'abierto' : 'plegado'}`, async ({
			page,
			browserName
		}) => {
			test.skip(browserName !== 'chromium', 'Lo que cambia es la partida, no el navegador');
			if (ajuste) await conAjustes(page, { juego: { mensaje_rustc: ajuste } });
			await sinEscenas(page);
			// Lo que lleva leído no sale en la partida hasta que se lee la primera.
			const partida = partidaEnLaParada(2, 'Rosa').replace(
				'"numeros":{',
				`"numeros":{${leidas ? `"fichas_leidas":${leidas},` : ''}`
			);
			expect(partida.includes('"fichas_leidas"')).toBe(leidas > 0);
			await entrarCon(page, partida);
			// Su primera rueda no compila en ninguna de sus variantes.
			await repetirCaja(page, 1, 'sin-numero');
			await expect(page.locator('#titulo-reto')).toBeVisible();
			const idea = page.getByRole('button', { name: 'Ya tengo una idea' });
			if (await idea.isVisible()) await idea.click();
			await page.getByRole('button', { name: 'No lo sé todavía' }).click();

			const titulo = page.locator('#titulo-resultado');
			await expect(titulo).toBeFocused();
			await expect(page.getByRole('region', { name: /^Ficha del Escribano/ })).toBeVisible();
			await expect(mensaje(page).first()).toBeVisible({ visible: abierto });
			const resumen = page.getByText(/original(es)? de rustc, parte por parte/);
			await resumen.click();
			await expect(mensaje(page).first()).toBeVisible({ visible: !abierto });

			// El resultado se anuncia una vez, en su región educada: la ficha no es otra región que lo repita.
			await expect(page.locator('.solo-lector[aria-live="polite"]')).toContainText((await titulo.innerText()).trim());
			await expect(page.locator('section.resultado [aria-live], [aria-live] section.resultado')).toHaveCount(0);
		});
	}
});

test.describe('el código de un reto', () => {
	const lineas = (page: Page) => page.locator('.codigo li[data-linea]');

	test('es texto: se selecciona igual que está escrito y sin los números', async ({ page }) => {
		const { texto } = codigoDe('R07.47');
		const escrito = texto.trimEnd().split('\n');
		await abrirReto(page, 'R07.47');
		const region = page.getByRole('region', { name: `Código del reto, ${escrito.length} líneas` });
		await expect(region.getByRole('listitem')).toHaveCount(escrito.length);
		const enPantalla = await lineas(page).evaluateAll((todas) =>
			todas.map((li) =>
				[...li.childNodes]
					.filter((n) => !(n instanceof Element && n.matches('.solo-lector, input')))
					.map((n) => n.textContent)
					.join('')
					.trimEnd()
			)
		);
		expect(enPantalla.map((l) => l.trim())).toEqual(escrito.map((l) => l.trim()));
		// Cada navegador separa las líneas en blanco a su manera: se miran las que dicen algo.
		const conTexto = (t: string) => t.split('\n').flatMap((l) => (l.trim() ? [l.trimEnd()] : []));
		const seleccionado = await region.locator('ol').evaluate((lista) => {
			getSelection()!.selectAllChildren(lista);
			return getSelection()!.toString();
		});
		expect(conTexto(seleccionado)).toEqual(conTexto(texto));
	});

	for (const [id, que] of [
		['R07.47', 'Hueco'],
		['R00.19', 'Hueco'],
		['R00.26', 'Zona']
	] as const) {
		test(`${id}: cada ${que.toLowerCase()} dice cuál es y en qué línea está`, async ({ page }) => {
			const { texto, marcas = [] } = codigoDe(id);
			await abrirReto(page, id);
			const campos = page.locator('.codigo').getByRole('textbox');
			await expect(campos).toHaveCount(marcas.length);
			for (const [i, { desde }] of marcas.entries()) {
				const linea = texto.slice(0, desde).split('\n').length;
				await expect(campos.nth(i)).toHaveAccessibleName(`${que} ${i + 1} de ${marcas.length}, línea ${linea}`);
				await expect(lineas(page).nth(linea - 1).getByRole('textbox')).not.toHaveCount(0);
			}
		});
	}

	test('al probar, cada hueco dice si estaba bien, y ya no se puede cambiar', async ({ page }) => {
		for (const [segundo, dicen] of [
			['false', ['(bien)', '(bien)']],
			['"false"', ['(bien)', '(no es eso)']],
			// De una respuesta que nadie había previsto no se dice que esté mal.
			['nada', ['(bien)']]
		] as const) {
			await rellenar(page, 'R02.14', 'bool', segundo);
			await expect(page.locator('.codigo .veredicto')).toHaveText([...dicen]);
			await expect(page.locator('.codigo .veredicto svg')).toHaveCount(dicen.length);
			const huecos = page.locator('.codigo .hueco');
			await expect(huecos.nth(1)).toHaveValue(segundo);
			for (const hueco of await huecos.all()) await expect(hueco).toHaveJSProperty('readOnly', true);
		}
	});

	test('las líneas que se tocan son un grupo de botones de opción con su número', async ({ page }) => {
		await abrirReto(page, 'R00.12');
		const tocables = page.locator('.codigo').getByRole('radio');
		await expect(tocables).toHaveCount(5);
		for (let i = 0; i < 5; i++) await expect(tocables.nth(i)).toHaveAccessibleName(`Línea ${i + 1}`);
		await tocables.nth(1).focus();
		await page.keyboard.press('Space');
		await page.keyboard.press('ArrowDown');
		await expect(page.getByRole('radio', { name: 'Línea 3', exact: true })).toBeChecked();
		await expect(page.locator('.codigo li.elegida')).toHaveCount(1);
		await expect(page.locator('.codigo li.elegida')).toHaveAttribute('data-linea', '3');
		await expect(page.getByText('1 línea elegida: 3')).toBeVisible();
	});
});

test.describe('el escenario de la lámina', () => {
	/** El mismo guion que calcula el juego, aquí sin navegador. A 1280 px, la lámina se dibuja a 480 unidades. */
	function guion(id: string): GuionResuelto {
		const wasm = new URL('../../src/lib/nucleo/generado/laminas_bg.wasm', import.meta.url);
		initSync({ module: readFileSync(wasm) });
		const motor = new MotorLaminas();
		for (const texto of distritos()) motor.cargar_distrito(texto);
		return motor.guion(id, 480);
	}

	// Una de cada clase de dibujo: cintas, taquillas y llaves, dos pases, rampas, un edificio y los hilos de una firma.
	for (const id of [
		'G02-el-estuche',
		'G05-mover-string',
		'G06-dos-pases-de-obra',
		'G09-la-primera-que-encaja',
		'G10-subir-al-departamento-padre',
		'G14-el-hilo-de-laton'
	]) {
		test(`${id}: cada pieza está una sola vez en cada paso, y se dice la narración`, async ({ page }) => {
			const { pasos } = guion(id);
			await page.goto(`/dev/lamina?guion=${id}&movimiento=ninguno`);
			const escenario = page.locator('svg.escenario');
			// El banco descarga antes los distritos de todo el juego: con el equipo ocupado pasa de 5 s.
			await expect(escenario).toBeVisible({ timeout: 20_000 });
			const comprobar = async (cual: number) => {
				const { numero, linea, disposicion, narracion, despues_del_error } = pasos[cual]!;
				await expect(escenario).toHaveAttribute('data-paso', String(numero));
				const piezas = [...disposicion.nodos, ...disposicion.conectores].map((p) => p.id).sort();
				// Con dos nodos de la misma pieza, la lista de la pantalla tendría uno más.
				await expect
					.poll(() => escenario.locator('[data-id]').evaluateAll((g) => g.map((e) => e.getAttribute('data-id')).sort()))
					.toEqual(piezas);
				await expect(page.locator('[data-narracion]')).toHaveText(
					`Paso ${numero} de ${pasos.length}${despues_del_error ? ', lo que vendría después' : ''}. ` +
						`Línea ${linea}: ${narracion.replaceAll('`', '')}`
				);
			};
			await comprobar(0);
			for (let i = 1; i < pasos.length; i++) {
				await page.getByRole('button', { name: 'Paso adelante' }).click();
				await comprobar(i);
			}
			// Y hacia atrás de golpe: no queda nada de los pasos de después.
			await page.getByRole('button', { name: 'Al principio' }).click();
			await comprobar(0);
		});
	}
});

// ---------------------------------------------------------------------------------------------
// 2. Con otros perfiles
// ---------------------------------------------------------------------------------------------

/** Cómo se tiene que ver cada perfil de `playwright.config.ts`: si no llega puesto, la prueba no dice nada. */
const COMO: Record<string, { forzados: boolean; tema: string; letra: number; ancho: number }> = {
	'movil-android': { forzados: false, tema: 'noche', letra: 16, ancho: 412 },
	'movil-iphone': { forzados: false, tema: 'dia', letra: 16, ancho: 393 },
	'colores-forzados': { forzados: true, tema: 'noche', letra: 16, ancho: 1280 },
	dia: { forzados: false, tema: 'dia', letra: 16, ancho: 1280 },
	'texto-200': { forzados: false, tema: 'dia', letra: 32, ancho: 1280 }
};

/** Los textos que tapa algo que no se puede desplazar, y lo que ensancha la página. */
const cortes = (page: Page) =>
	page.evaluate(() => {
		const { clientWidth, scrollWidth } = document.documentElement;
		const fallos = new Set<string>();
		if (scrollWidth > clientWidth + 1) fallos.add(`la página mide ${scrollWidth} px, y caben ${clientWidth}`);
		const textos = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
		const tramo = document.createRange();
		while (textos.nextNode()) {
			const texto = textos.currentNode as Text;
			const suyo = texto.parentElement!;
			if (!texto.data.trim() || suyo.closest('.solo-lector, .saltar, #svelte-announcer, svg, script, style, [aria-hidden="true"]')) continue;
			if (!suyo.checkVisibility({ visibilityProperty: true, opacityProperty: true })) continue;
			tramo.selectNodeContents(texto);
			const t = tramo.getBoundingClientRect();
			for (let caja: Element | null = suyo; caja && t.width > 0; caja = caja.parentElement) {
				const { overflowX, overflowY } = getComputedStyle(caja);
				if (/auto|scroll/.test(overflowX + overflowY)) break;
				const c = caja.getBoundingClientRect();
				const tapa = (como: string) => /hidden|clip/.test(como);
				if (
					(tapa(overflowX) && (t.right > c.right + 1 || t.left < c.left - 1)) ||
					(tapa(overflowY) && (t.bottom > c.bottom + 4 || t.top < c.top - 4))
				) {
					fallos.add(`«${texto.data.trim().slice(0, 40)}» no cabe en ${caja.tagName}.${caja.className}`);
				}
			}
		}
		return [...fallos];
	});

/** Lo que se toca con el dedo y mide menos de 44 px (canon d.16). Lo que va dentro de un renglón, sea texto o código, no cuenta. */
const pequenas = (page: Page) =>
	page.evaluate(() => {
		const fallos = new Set<string>();
		for (const mando of document.querySelectorAll<HTMLElement>('a[href], button, input, select, textarea, summary')) {
			// De una tecla o de una opción se toca la etiqueta entera.
			const zona = mando.closest('label') ?? mando;
			if (!zona.checkVisibility({ visibilityProperty: true }) || mando.closest('.saltar')) continue;
			const { display } = getComputedStyle(mando);
			if (display === 'inline' || (display === 'inline-block' && mando.closest('p, li'))) continue;
			const { width, height } = zona.getBoundingClientRect();
			if (Math.round(width) >= 44 && Math.round(height) >= 44) continue;
			const nombre = mando.getAttribute('aria-label') ?? zona.innerText.trim().slice(0, 40);
			fallos.add(`«${nombre}» mide ${Math.round(width)} × ${Math.round(height)}`);
		}
		return [...fallos];
	});

/** Lo que tiene que cumplir cualquier pantalla, se mire como se mire. */
async function revisar(page: Page, pantalla: string, tactil: boolean) {
	await quieta(page);
	const perfil = test.info().project.name;
	const como = await page.evaluate(() => ({
		forzados: matchMedia('(forced-colors: active)').matches,
		tema: document.documentElement.dataset.tema,
		letra: parseFloat(getComputedStyle(document.documentElement).fontSize),
		ancho: innerWidth
	}));
	expect.soft(como, `${pantalla}: el perfil está puesto`).toEqual(COMO[perfil]);
	expect.soft(await cortes(page), `${pantalla}: nada se corta`).toEqual([]);
	if (tactil) expect.soft(await pequenas(page), `${pantalla}: todo se acierta con el dedo`).toEqual([]);
	const axe = new AxeBuilder({ page });
	// Los colores los pone el sistema: el contraste no es del juego.
	if (perfil === 'colores-forzados') axe.disableRules('color-contrast');
	const { violations } = await axe.analyze();
	expect.soft(violations.map((v) => `${v.id}: ${v.nodes[0]?.html}`), `${pantalla}: axe`).toEqual([]);
}

test.describe('con otro perfil', { tag: '@perfiles' }, () => {
	/** Con el dedo donde hay pantalla táctil; si no, con el ratón. */
	const pulsar = (que: Locator, tactil: boolean) => (tactil ? que.tap() : que.click());

	test('la portada: se empieza una partida y se vuelve a ella', async ({ page, hasTouch }) => {
		await page.goto('/');
		await expect(page.locator('main[data-listo]')).toBeVisible();
		const empezar = page.getByRole('link', { name: 'Empezar el golpe' });
		await expect(empezar).toBeVisible();
		await revisar(page, 'la portada', hasTouch);
		await pulsar(empezar, hasTouch);
		await page.getByLabel('¿Cómo te llaman').fill('Rosa');
		await revisar(page, 'la bienvenida', hasTouch);
		await pulsar(page.getByRole('button', { name: 'Subir al tren' }), hasTouch);
		await pulsar(page.getByRole('button', { name: 'Saltar la escena' }), hasTouch);
		await expect(page.getByRole('heading', { level: 1, name: 'El plan del Jefe' })).toBeVisible();
		await page.goto('/');
		await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toContainText('Estación del Norte');
		await revisar(page, 'la portada con una partida', hasTouch);
	});

	test('una hucha entera, con un fallo al empezar', async ({ page, hasTouch }) => {
		await sinEscenas(page);
		await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/distrito/2/caja/especias/rueda/1');
		const jugador = new Jugador(page, 2);
		await expect(page.locator('#titulo-reto')).toBeVisible();
		await revisar(page, 'la rueda', hasTouch);
		await jugador.contestar(false);
		expect(await seExplica(page)).not.toMatch(/^La rueda encaja/);
		await expect(page.getByText('Ruedas alineadas: 0 de 4').first()).toBeAttached();
		await revisar(page, 'el resultado', hasTouch);
		await pulsar(jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/), hasTouch);
		await abrirCaja(jugador, 'especias', 'bien');
		await revisar(page, 'el resumen', hasTouch);
	});

	test('el plano: se ve por dónde se va y se entra en la parada', async ({ page, hasTouch }) => {
		await entrarCon(page, partidaEnLaParada(2, 'Rosa'));
		const paradas = page.getByRole('list', { name: 'Paradas de la Línea 1' }).getByRole('link');
		const actual = page.locator('ol a[aria-current="location"]');
		await expect(actual).toBeVisible();
		await expect(actual).toContainText('Empieza aquí');
		await expect(actual).toHaveAccessibleName(/Mercado de Pesos y Medidas/);
		await expect(paradas).toHaveCount(17);
		await expect(page.locator('.pestillos')).toContainText('1 de 15 pestillos retirados');
		await expect(page.locator('.pestillos ol:visible')).toHaveCount(1);
		await revisar(page, 'el plano', hasTouch);
		await pulsar(actual, hasTouch);
		await expect(page).toHaveURL(/\/distrito\/2/);
	});

	test('el estuche: se elige una insignia y se lee qué es', async ({ page, hasTouch }) => {
		await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/insignias');
		const banda = page.getByRole('button', { name: /^Ya eres de la banda/ });
		await expect(banda).toBeVisible();
		await revisar(page, 'el estuche', hasTouch);
		await pulsar(banda, hasTouch);
		await expect(page.getByText(/^Conseguida .*el \d+ de \w+ de 20\d\d\.$/)).toBeVisible();
		await revisar(page, 'una insignia', hasTouch);
		// En estrecho, el detalle tapa la lista.
		const volver = page.getByRole('button', { name: 'Volver a la lista' });
		if (await volver.isVisible()) await pulsar(volver, hasTouch);
		await page.getByRole('radio', { name: 'Por conseguir' }).check();
		await expect(banda).toHaveCount(0);
	});

	test('Ajustes: se cambia una opción y un interruptor, y se guardan', async ({ page, hasTouch }) => {
		await page.goto('/ajustes');
		const movimiento = page.getByRole('link', { name: /^Movimiento/ });
		await expect(movimiento).toBeVisible();
		await revisar(page, 'el índice de Ajustes', hasTouch);
		await pulsar(movimiento, hasTouch);
		const minimas = page.getByRole('radio', { name: 'Mínimas' });
		await minimas.check();
		await expect(page.getByText('Cambio guardado.')).toBeVisible();
		await expect(page.locator('html')).toHaveAttribute('data-movimiento', 'ninguno');
		await revisar(page, 'Movimiento', hasTouch);

		await page.goto('/ajustes/accesibilidad');
		const interruptor = page.getByRole('switch', { name: 'Subtítulos de sonido' });
		const estaba = await interruptor.getAttribute('aria-checked');
		await pulsar(interruptor, hasTouch);
		await expect(interruptor).not.toHaveAttribute('aria-checked', estaba!);
		await revisar(page, 'Accesibilidad', hasTouch);
		await page.reload();
		await expect(interruptor).not.toHaveAttribute('aria-checked', estaba!);
		await expect(minimas).toBeChecked();
	});
});

// ---------------------------------------------------------------------------------------------
// 3. Con colores forzados
// ---------------------------------------------------------------------------------------------

/** Los píxeles que tienen que cambiar para que se vea: el borde fino de una pieza pequeña ya pasa de aquí. */
const SE_NOTA = 100;

/** Una foto de la pieza con un poco de margen, para que entre el anillo del foco. */
async function foto(pieza: Locator, margen = 8): Promise<string> {
	const page = pieza.page();
	await pieza.scrollIntoViewIfNeeded();
	await quieta(page);
	const caja = await pieza.boundingBox();
	if (!caja) throw new Error('Esa pieza no se ve');
	const clip = {
		x: Math.max(0, Math.floor(caja.x) - margen),
		y: Math.max(0, Math.floor(caja.y) - margen),
		width: Math.ceil(caja.width) + 2 * margen,
		height: Math.ceil(caja.height) + 2 * margen
	};
	return (await page.screenshot({ clip })).toString('base64');
}

/**
 * Los píxeles que cambian de verdad entre dos fotos, desde su esquina de arriba a la izquierda y hasta donde llega la más
 * pequeña. Con una sola, los que no son del color de esa esquina.
 */
const cambian = (page: Page, ...fotos: [una: string, otra?: string]): Promise<number> =>
	page.evaluate(async (fotos) => {
		const leer = async (foto: string) => {
			const bytes = Uint8Array.from(atob(foto), (c) => c.charCodeAt(0));
			const imagen = await createImageBitmap(new Blob([bytes], { type: 'image/png' }));
			const lienzo = new OffscreenCanvas(imagen.width, imagen.height).getContext('2d')!;
			lienzo.drawImage(imagen, 0, 0);
			return lienzo.getImageData(0, 0, imagen.width, imagen.height);
		};
		const una = await leer(fotos[0]!);
		const otra = fotos[1] ? await leer(fotos[1]) : undefined;
		const punto = ({ data, width }: ImageData, x: number, y: number) => data.slice(4 * (y * width + x), 4 * (y * width + x) + 3);
		let distintos = 0;
		for (let y = 0; y < Math.min(una.height, otra?.height ?? Infinity); y++) {
			for (let x = 0; x < Math.min(una.width, otra?.width ?? Infinity); x++) {
				const con = otra ? punto(otra, x, y) : punto(una, 0, 0);
				if (punto(una, x, y).some((canal, i) => Math.abs(canal - con[i]!) > 60)) distintos++;
			}
		}
		return distintos;
	}, fotos.filter((f) => f !== undefined));

/** Sin el ratón encima y sin foco: lo que cambie será solo por el estado de la pieza. */
async function soltar(page: Page) {
	await page.mouse.move(0, 0);
	await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
}

test.describe('con colores forzados', { tag: '@forzados' }, () => {
	interface SeElige {
		/** La dirección, o cómo se llega. */
		llegar: string | ((page: Page) => Promise<unknown>);
		pieza: (page: Page) => Locator;
		/** La que se elige antes, si al elegir la primera cambia el sitio de las demás. */
		otra?: (page: Page) => Locator;
		/** Lo que se pulsa, si no es la pieza entera. */
		mando?: string;
	}
	const conPartida = (parada: number, ruta: string) => (page: Page) => entrarCon(page, partidaEnLaParada(parada, 'Rosa'), ruta);
	const deLaLista = (page: Page) => page.getByRole('region', { name: 'Encargos', exact: true }).getByRole('listitem').getByRole('button');

	const SE_ELIGE: Record<string, SeElige> = {
		'qué opción de la cerradura está elegida': {
			llegar: '/dev/reto/R00.8',
			pieza: (page) => page.locator('.opciones label').first()
		},
		'qué casillas de la cerradura están marcadas': {
			llegar: '/dev/reto/R02.19',
			pieza: (page) => page.locator('.opciones label').first()
		},
		'qué línea del código se ha tocado': {
			llegar: '/dev/reto/R00.12',
			pieza: (page) => page.locator('.codigo li').nth(1)
		},
		'qué tecla está elegida': {
			llegar: '/dev/galeria',
			pieza: (page) => page.locator('.teclas label', { hasText: 'Lo dudo' })
		},
		'si un interruptor está puesto': {
			llegar: '/dev/galeria',
			pieza: (page) => page.getByRole('switch', { name: 'Modo calma' })
		},
		'qué rueda de la taquilla se gira': {
			llegar: async (page) => {
				await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/clasico');
				await page.getByRole('button', { name: 'Ir a la caja 1: hucha' }).click();
			},
			pieza: (page) => page.getByRole('spinbutton', { name: 'Rueda 2 de 3' }),
			otra: (page) => page.getByRole('spinbutton', { name: 'Rueda 1 de 3' })
		},
		'qué llave del llavero está elegida': {
			llegar: conPartida(2, '/llavero'),
			pieza: (page) => page.locator('details[open] li button').nth(1),
			otra: (page) => page.locator('details[open] li button').first()
		},
		'qué llave se va a practicar': {
			llegar: conPartida(2, '/practica'),
			pieza: (page) => page.locator('details[open] label').nth(1),
			otra: (page) => page.locator('details[open] label').first()
		},
		'qué letrero de la ciudad tiene su ficha al lado': {
			llegar: conPartida(3, '/plano?vista=ciudad'),
			pieza: (page) => page.locator('.ciudad .letrero').nth(1),
			otra: (page) => page.locator('.ciudad .letrero').first()
		},
		'en qué paso está la lámina como tabla': {
			llegar: async (page) => {
				await page.goto('/dev/lamina?guion=G05-mover-string&movimiento=ninguno');
				await expect(page.locator('svg.escenario')).toBeVisible({ timeout: 20_000 });
				await page.getByRole('button', { name: 'Ver como tabla' }).click();
			},
			pieza: (page) => page.locator('tbody tr').nth(3),
			mando: 'button'
		},
		'qué pieza de un minijuego se ha cogido': {
			llegar: '/dev/minijuego?cual=M1-carga-del-furgon',
			pieza: (page) => page.locator('[data-pieza="0"]')
		},
		'qué se contesta en una escena': {
			llegar: async (page) => {
				await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/distrito/1');
				const respuestas = page.getByRole('group', { name: '¿Qué contestas?' });
				const siguiente = page.getByRole('dialog').getByRole('button', { name: 'Siguiente' });
				await expect(async () => {
					if (!(await respuestas.isVisible())) await siguiente.click({ timeout: 1000 });
					await expect(respuestas).toBeVisible({ timeout: 200 });
				}).toPass({ timeout: 15_000 });
			},
			pieza: (page) => page.getByRole('group', { name: '¿Qué contestas?' }).locator('label').first()
		},
		'qué silueta se lleva': {
			llegar: '/bienvenida',
			pieza: (page) => page.locator('.silueta').last(),
			otra: (page) => page.locator('.silueta').first()
		},
		'qué encargo está en la mesa': {
			llegar: async (page) => {
				const etapa = { id: 'etapa01_hola', numero: 1, titulo: 'Hola', con_azar: false, con_pruebas: false };
				const comandos = { etapas_del_taller: () => [etapa], copia_de_etapa: () => 'fn main() {}\n' };
				await Escritorio.en(page, comandos, partidaEnLaParada(1, 'Rosa'));
				await page.goto('/taller/etapa/1');
			},
			pieza: (page) => deLaLista(page).nth(1),
			otra: (page) => deLaLista(page).first()
		},
		'qué archivo del taller se está viendo': {
			llegar: async (page) => {
				const app = await Escritorio.en(page, { etapas_del_taller: () => [], cuantas_propuestas: () => 0 });
				app.trabajos.set('libre', [
					{ ruta: 'src/main.rs', codigo: 'mod caja;\nfn main() {}\n' },
					{ ruta: 'src/caja.rs', codigo: 'pub fn abrir() {}\n' }
				]);
				await page.goto('/taller');
			},
			pieza: (page) => page.getByRole('group', { name: 'Archivos' }).getByRole('button').nth(1)
		}
	};
	for (const [que, { llegar, pieza, otra, mando }] of Object.entries(SE_ELIGE)) {
		test(`se ve ${que}`, async ({ page }) => {
			await (typeof llegar === 'string' ? page.goto(llegar) : llegar(page));
			const suya = pieza(page);
			await expect(suya).toBeVisible();
			if (otra) await otra(page).click();
			await soltar(page);
			const antes = await foto(suya);
			await (mando ? suya.locator(mando) : suya).click();
			await soltar(page);
			expect(await cambian(page, antes, await foto(suya))).toBeGreaterThan(SE_NOTA);
		});
	}

	test('con el foco encima también se ve si una casilla se marca', async ({ page }) => {
		await abrirReto(page, 'R02.19');
		const opcion = page.locator('.opciones label').first();
		await soltar(page);
		await page.keyboard.press('Shift');
		await opcion.getByRole('checkbox').focus();
		const antes = await foto(opcion);
		await page.keyboard.press('Space');
		await expect(opcion.getByRole('checkbox')).toBeChecked();
		expect(await cambian(page, antes, await foto(opcion))).toBeGreaterThan(SE_NOTA);
	});

	test('se ve de qué línea habla una nota del mensaje', async ({ page }) => {
		await abrirReto(page, 'R05.1');
		await new Jugador(page, 5).contestar(false);
		await seExplica(page);
		const nota = page.locator('button[data-nota]').first();
		await nota.focus();
		const cual = await page.locator('.codigo li.senalada').first().getAttribute('data-linea');
		const linea = page.locator(`.codigo li[data-linea="${cual}"]`).first();
		await soltar(page);
		const antes = await foto(linea);
		await nota.focus();
		await expect(linea).toHaveClass(/senalada/);
		expect(await cambian(page, antes, await foto(linea))).toBeGreaterThan(SE_NOTA);
	});

	// Estos además cambian de letra o de forma: una foto no diría si llevan el borde.
	test('llevan borde el separador, la hoja del Cuaderno y la partida elegida', async ({ page }) => {
		await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/cuaderno/glosario/mutable');
		await expect(page.locator('nav a[aria-current="page"]', { hasText: 'Glosario' })).toHaveCSS('border-top-width', '3px');
		await expect(page.locator('ul a[aria-current="true"]')).toHaveCSS('border-top-width', '3px');
		await page.goto('/partidas');
		await expect(page.locator('.casillero:has(input:checked) .puerta')).toHaveCSS('border-top-width', '3px');
	});

	test('se ve qué insignia está elegida', async ({ page }) => {
		await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/insignias');
		const banda = page.getByRole('button', { name: /^Ya eres de la banda/ });
		const otra = page.getByRole('button', { name: /^Secreta/ }).first();
		// La primera vez también pierde el rótulo de «Nueva».
		await banda.click();
		await otra.click();
		await soltar(page);
		const antes = await foto(banda);
		await banda.click();
		await soltar(page);
		await expect(banda).toHaveAttribute('aria-pressed', 'true');
		expect(await cambian(page, antes, await foto(banda))).toBeGreaterThan(SE_NOTA);
	});

	test('se ve cuánto se lleva de una insignia, y dónde está el tope', async ({ page }) => {
		await entrarCon(page, partidaEnLaParada(2, 'Rosa'), '/insignias');
		const barra = page.locator('.estuche .barra').first();
		await expect(barra).toBeVisible();
		await soltar(page);
		const conCuanto = async (ancho: string) => {
			await barra.locator('span').evaluate((lleno, ancho) => (lleno as HTMLElement).style.setProperty('width', ancho), ancho);
			return foto(barra);
		};
		const vacia = await conCuanto('0');
		expect(await cambian(page, vacia, await conCuanto('100%'))).toBeGreaterThan(SE_NOTA);
		await barra.evaluate((ella) => (ella as HTMLElement).style.setProperty('visibility', 'hidden'));
		expect(await cambian(page, vacia, await conCuanto('0'))).toBeGreaterThan(SE_NOTA);
	});

	test('se ve en qué sección de Ajustes se está', async ({ page }) => {
		await page.goto('/ajustes/lectura');
		const enlace = page.getByRole('navigation').getByRole('link', { name: 'Aspecto' });
		await expect(enlace).toBeVisible();
		const antes = await foto(enlace);
		await enlace.click();
		await expect(enlace).toHaveAttribute('aria-current', 'page');
		await soltar(page);
		expect(await cambian(page, antes, await foto(enlace))).toBeGreaterThan(SE_NOTA);
	});

	/** Lo que no enseña el foco: de cada mando, qué se enfoca y, si no es lo mismo, qué se enciende. */
	async function sinFoco(page: Page, mandos: Record<string, [mando: Locator, pieza?: Locator]>) {
		const fallos: string[] = [];
		for (const [nombre, [mando, pieza = mando]] of Object.entries(mandos)) {
			await expect(mando).toBeVisible();
			await soltar(page);
			const antes = await foto(pieza);
			// Con una tecla pulsada, el navegador sabe que se va con el teclado y enseña el anillo.
			await page.keyboard.press('Shift');
			await mando.focus();
			const cuantos = await cambian(page, antes, await foto(pieza));
			if (cuantos <= SE_NOTA) fallos.push(`${nombre}: cambian ${cuantos} píxeles`);
		}
		return fallos;
	}

	test('el foco se ve en cada mando de la galería', async ({ page }) => {
		await abrirGaleria(page);
		const boton = (name: string) => page.getByRole('button', { name, exact: true });
		const mandos: Record<string, [Locator, Locator?]> = {};
		for (const cual of ['Probar combinación', 'Pedir pista al Tuerto', 'Borrar mi progreso', 'Saltar el plan', 'Copiar código', 'movido']) {
			mandos[cual] = [boton(cual)];
		}
		const tecla = page.locator('.teclas label', { hasText: 'Creo que sí' });
		mandos['la tecla de opción'] = [tecla.getByRole('radio'), tecla];
		mandos['el campo'] = [page.getByLabel('Tu alias')];
		mandos['la lista'] = [page.getByLabel('La rueda')];
		mandos['el interruptor'] = [page.getByRole('switch', { name: 'Modo calma' })];
		mandos['el regulador'] = [page.getByRole('slider', { name: 'Volumen general' })];
		expect(await sinFoco(page, mandos)).toEqual([]);
	});

	test('el foco se ve en las opciones, en las líneas y en los huecos', async ({ page }) => {
		const fallos: string[] = [];
		await abrirReto(page, 'R00.8');
		const opcion = page.locator('.opciones label').nth(1);
		fallos.push(...(await sinFoco(page, { 'la opción': [opcion.getByRole('radio'), opcion] })));
		await abrirReto(page, 'R00.12');
		const linea = page.locator('.codigo li').nth(1);
		fallos.push(...(await sinFoco(page, { 'la línea': [linea.getByRole('radio'), linea] })));
		await abrirReto(page, 'R00.19');
		fallos.push(...(await sinFoco(page, { 'el hueco': [page.locator('.codigo .hueco').first()] })));
		expect(fallos).toEqual([]);
	});

	test('el foco se ve en el plano y en el estuche', async ({ page }) => {
		await entrarCon(page, partidaEnLaParada(2, 'Rosa'));
		const parada = page.getByRole('link', { name: /^Parada 1: / });
		const fallos = await sinFoco(page, {
			'una parada': [parada],
			'la parada actual': [page.locator('ol a[aria-current="location"]')],
			'el botón de seguir': [page.getByRole('link', { name: 'Seguir el golpe' })]
		});
		await page.goto('/insignias');
		fallos.push(...(await sinFoco(page, { 'una insignia': [page.getByRole('button', { name: /^Ya eres de la banda/ })] })));
		expect(fallos).toEqual([]);
	});

	test('lo acertado y lo fallado se distinguen por su dibujo y por su palabra', async ({ page }) => {
		const jugador = new Jugador(page, 0);
		const deSuDibujo = async (...piezas: string[]) => {
			await soltar(page);
			const fotos: string[] = [];
			for (const pieza of piezas) fotos.push(await foto(page.locator(pieza).first(), 0));
			return fotos;
		};
		await abrirReto(page, 'R00.8');
		await jugador.contestar(false);
		await seExplica(page);
		await expect(page.locator('.opciones label')).toHaveCount(2);
		await expect(page.locator('.opciones .mala')).toContainText('Tu respuesta');
		await expect(page.locator('.opciones .buena')).toContainText('La respuesta');
		const [pilotoMal, opcionMal] = await deSuDibujo('.dial .piloto', '.opciones .mala .veredicto svg');
		await abrirReto(page, 'R00.8');
		await jugador.contestar(true);
		await seExplica(page);
		await expect(page.locator('.opciones .buena')).toContainText('Tu respuesta, y es la buena');
		const [pilotoBien, opcionBien] = await deSuDibujo('.dial .piloto', '.opciones .buena .veredicto svg');
		await rellenar(page, 'R02.14', 'bool', '"false"');
		const [huecoMal, huecoBien] = await deSuDibujo('.codigo .veredicto.mal svg', '.codigo .veredicto.bien svg');
		// Son iconos de 18 a 34 px: con menos ya se ve que son otro dibujo.
		for (const [que, mal, bien] of [
			['el piloto del dial', pilotoMal, pilotoBien],
			['el icono de la opción', opcionMal, opcionBien],
			['el icono del hueco', huecoMal, huecoBien]
		] as const) {
			expect.soft(await cambian(page, mal!, bien!), `${que}: bien y mal se distinguen`).toBeGreaterThan(30);
			expect.soft(await cambian(page, mal!), `${que}: el de mal se ve`).toBeGreaterThan(30);
			expect.soft(await cambian(page, bien!), `${que}: el de bien se ve`).toBeGreaterThan(30);
		}
	});

	test('el regulador se ve, y se ve por dónde va', async ({ page }) => {
		await abrirGaleria(page);
		const mando = page.getByRole('slider', { name: 'Volumen general' });
		const fotos: string[] = [];
		for (const tecla of ['Home', 'End']) {
			await mando.press(tecla);
			await soltar(page);
			fotos.push(await foto(mando, 0));
		}
		expect(await cambian(page, fotos[0]!, fotos[1]!)).toBeGreaterThan(SE_NOTA);
	});

	test('las barras se ven, y se ve cuánto están llenas', async ({ page }) => {
		await abrirGaleria(page);
		const barras = page.locator('main').getByRole('progressbar');
		const [pocas, bastantes] = [await foto(barras.first(), 0), await foto(barras.nth(1), 0)];
		expect(await cambian(page, pocas, bastantes)).toBeGreaterThan(SE_NOTA);
	});

	test('los botones y los campos conservan su borde', async ({ page }) => {
		await abrirGaleria(page);
		const sinBorde = await page
			.locator('main :is(.boton:not(.boton--texto), .campo)')
			.evaluateAll((todos) =>
				todos
					.filter((e) => {
						const { borderTopStyle, borderTopWidth } = getComputedStyle(e);
						return borderTopStyle === 'none' || parseFloat(borderTopWidth) < 1;
					})
					.map((e) => `${e.className} «${(e.textContent ?? '').trim()}»`)
			);
		expect(sinBorde).toEqual([]);
	});

	test('no desaparece ningún dibujo de los que dicen algo', async ({ page }) => {
		const seVen = async (dibujos: Record<string, Locator>) => {
			for (const [que, dibujo] of Object.entries(dibujos)) {
				// Hay dibujos de 24 px: con menos ya se ven.
				expect.soft(await cambian(page, await foto(dibujo, 2)), que).toBeGreaterThan(30);
			}
		};
		await abrirGaleria(page);
		const pilotos = page.locator('[data-pieza="pilotos"] svg');
		await seVen({
			'el interruptor': page.getByRole('switch', { name: 'Modo calma' }).locator('svg'),
			'las ruedas': page.getByTestId('ruedas').locator('svg'),
			'los pestillos': page.locator('.pestillos ol:visible'),
			'un disco del plano': page.locator('.iconos svg').last(),
			'el piloto apagado': pilotos.nth(0),
			'el piloto verde': pilotos.nth(1),
			'el piloto ámbar': pilotos.nth(2),
			'el piloto ocupado': pilotos.nth(3),
			'el piloto rojo': pilotos.nth(4)
		});
		await abrirReto(page, 'R00.8');
		await seVen({
			'el dial': page.getByTestId('dial'),
			'una marca del dial': page.getByTestId('dial').locator('.marca .chapa').first()
		});
	});
});
