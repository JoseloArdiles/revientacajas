// El mercado del Tuerto (P34) y la trastienda (P35): se prueba, se compra, se pone, se devuelve, y lo que se lleva
// puesto se ve en su sitio.
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, quieta, repetirCaja, seExplica } from './recorrido.ts';

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
	page.on('pageerror', (e) => {
		throw e;
	});
});

/** Con las dos primeras paradas hechas hay de sobra para un esmalte. */
const conBotin = () => partidaEnLaParada(2, 'Rosa');
/** Con monedas de sobra y, si se dice, con cosas ya ganadas. */
const conMonedas = (ganadas: string[] = [], alias = 'Rosa') => {
	const partida = JSON.parse(partidaEnLaParada(2, alias));
	partida.economia.monedas = 5000;
	partida.coleccion.poseidos.push(...ganadas);
	return JSON.stringify(partida);
};
/** `#2340a8`, el del catálogo. */
const COBALTO = 'rgb(35, 64, 168)';
const PRECIO = 450;

const titulo = (page: Page, nombre: string) => page.getByRole('heading', { level: 1, name: nombre });
const boton = (page: Page, nombre: string | RegExp) => page.getByRole('button', { name: nombre });
const cosa = (page: Page, nombre: string | RegExp) => page.getByRole('radio', { name: nombre });
const aviso = (page: Page, texto: string) => page.getByRole('status').getByText(texto);

/** Las monedas que dice la barra. */
async function monedas(page: Page): Promise<number> {
	const texto = await page.getByTestId('monedas').innerText();
	return Number(texto.replace(/\D/g, ''));
}
/** La primera caja fuerte del Barrio, otra vez. Las escenas que queden por ver se saltan. */
async function entrarEnUnaCaja(page: Page) {
	await descansar(page);
	await repetirCaja(page, 1, 'mostrador');
	const reto = page.locator('#titulo-reto');
	await expect(async () => {
		if (!(await reto.isVisible())) await boton(page, 'Saltar la escena').click({ timeout: 500 });
		await expect(reto).toBeVisible({ timeout: 500 });
	}).toPass({ timeout: 15_000 });
}
/** Resuelve las ruedas que no lo llevan, hasta una que se conteste con el dial. */
async function hastaUnDial(page: Page) {
	const jugador = new Jugador(page, 1);
	const dial = page.getByTestId('dial');
	const siguiente = boton(page, 'Siguiente rueda');
	while (!(await dial.isVisible())) {
		await jugador.contestar(true);
		await seExplica(page);
		await siguiente.click();
		await expect(siguiente).toBeHidden();
	}
}

const tener = (page: Page, cuantas: number) => expect.poll(() => monedas(page)).toBe(cuantas);

test('un esmalte: se prueba, se compra, se pone y se ve en el dial de una caja', async ({ page }) => {
	await page.emulateMedia({ colorScheme: 'dark' });
	await entrarCon(page, conBotin());
	await page.getByRole('link', { name: 'El mercado del Tuerto' }).click();
	await expect(titulo(page, 'El mercado del Tuerto')).toBeFocused();
	const antes = await monedas(page);

	// Elegir es probar: no se gasta nada.
	await cosa(page, /^Cobalto 450 monedas$/).check();
	await expect(page.getByRole('heading', { name: 'Cobalto' })).toBeVisible();
	await expect(page.getByRole('img', { name: /^Dial con el esmalte Cobalto, de noche$/ })).toBeVisible();
	await boton(page, 'Ver de día').click();
	await expect(page.getByRole('img', { name: /^Dial con el esmalte Cobalto, de día$/ })).toBeVisible();
	await expect(page.getByTestId('dial').locator('.anillo')).toHaveCSS('background-color', COBALTO);
	await tener(page, antes);

	// Se pregunta antes de cobrar, y se puede decir que no.
	const pregunta = page.getByRole('dialog', { name: '¿Comprar el esmalte Cobalto?' });
	await boton(page, 'Comprar el esmalte').click();
	await expect(pregunta).toContainText(`Cuesta ${PRECIO} monedas. Te quedarán`);
	await pregunta.getByRole('button', { name: 'Seguir mirando' }).click();
	await expect(pregunta).toBeHidden();
	await tener(page, antes);

	await boton(page, 'Comprar el esmalte').press('Enter');
	await pregunta.getByRole('button', { name: 'Comprar el esmalte' }).press('Enter');
	await expect(aviso(page, 'Esmalte Cobalto: es tuyo')).toBeVisible();
	await tener(page, antes - PRECIO);
	await expect(cosa(page, /^Cobalto .*Es tuyo$/)).toBeChecked();

	// El foco pasa a lo que se puede hacer ahora.
	await expect(boton(page, 'Ponerlo en el dial')).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(cosa(page, /^Cobalto .*Puesto$/)).toBeChecked();
	await expect(boton(page, 'Quitarlo del dial')).toBeFocused();

	await entrarEnUnaCaja(page);
	await hastaUnDial(page);
	await expect(page.getByTestId('dial').locator('.anillo')).toHaveCSS('background-color', COBALTO);
	// Y en la puerta de la portada.
	await page.goto('/');
	await expect(page.locator('.puerta .anillo')).toHaveCSS('stroke', COBALTO);
});

test('lo recién comprado se devuelve por todo su precio, y al salir del mercado ya no', async ({ page }) => {
	await entrarCon(page, conBotin(), '/mercado?ver=panuelos');
	const antes = await monedas(page);
	const panuelo = cosa(page, /^Lunares/);
	await panuelo.check();
	await boton(page, 'Comprar el pañuelo').click();
	await page.getByRole('dialog').getByRole('button', { name: 'Comprar el pañuelo' }).click();
	await boton(page, 'Ponérmelo').click();
	await tener(page, antes - 80);

	await boton(page, 'Devolver al Tuerto').click();
	await expect(aviso(page, 'Pañuelo Lunares: devuelto')).toBeVisible();
	await expect(page.getByText(`Recuperas 80 monedas. Tienes ${antes}.`)).toBeVisible();
	await tener(page, antes);
	await expect(boton(page, 'Comprar el pañuelo')).toBeFocused();
	await expect(panuelo).toHaveAccessibleName('Lunares 80 monedas');

	// Se compra otra vez y se juega algo: entonces ya es suyo del todo.
	await boton(page, 'Comprar el pañuelo').click();
	await page.getByRole('dialog').getByRole('button', { name: 'Comprar el pañuelo' }).click();
	await expect(boton(page, 'Devolver al Tuerto')).toBeVisible();
	await entrarEnUnaCaja(page);
	await descansar(page);
	await page.goto('/mercado?ver=panuelos');
	await panuelo.check();
	await expect(boton(page, 'Ponérmelo')).toBeVisible();
	await expect(boton(page, 'Devolver al Tuerto')).toHaveCount(0);
});

test('lo que no llega y lo que se gana dicen por qué, sin botón de comprar', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(1, 'Rosa'), '/mercado');
	const tiene = await monedas(page);
	expect(tiene).toBeLessThan(650);
	await cosa(page, /^Ámbar de sodio 650 monedas/).check();
	await expect(page.getByText('«Aquí no se fía, colega.»')).toBeVisible();
	await expect(page.getByText(`Te faltan ${650 - tiene} monedas.`, { exact: false }).last()).toBeVisible();
	await expect(boton(page, /^Comprar el esmalte/)).toHaveCount(0);

	await cosa(page, /^Herrumbre noble Se gana$/).check();
	await expect(page.getByText('No se vende. Se gana con la insignia «Lija fina».')).toBeVisible();
	await page.getByRole('link', { name: 'Ver la insignia' }).click();
	await expect(page.getByRole('heading', { name: 'Lija fina' })).toBeVisible();
});

test('el silenciador: tres como mucho, y se pone en la cerradura', async ({ page }) => {
	// Sin preguntar: se apaga en Ajustes, Juego.
	await entrarCon(page, conBotin(), '/ajustes/juego');
	await page.getByRole('switch', { name: 'Confirmar las compras' }).click();
	await expect(page.getByText('Cambio guardado.')).toBeVisible();
	await page.goto('/mercado');
	const antes = await monedas(page);
	for (const lleva of [1, 2, 3]) {
		await boton(page, 'Comprar un silenciador por 30').click();
		await expect(page.locator('.mostrador')).toContainText(`Silenciadores en el bolsillo: ${lleva} de 3.`);
	}
	await expect(page.getByText('No caben más.')).toBeVisible();
	await expect(boton(page, 'Comprar un silenciador por 30')).toHaveCount(0);
	await tener(page, antes - 90);

	await entrarEnUnaCaja(page);
	await boton(page, 'Pedir pista al Tuerto').click();
	const pistas = page.getByRole('complementary', { name: 'Pistas' });
	await expect(pistas).toContainText('Silenciadores en el bolsillo: 3 de 3.');
	await pistas.getByRole('button', { name: 'Poner el silenciador' }).click();
	await expect(pistas.getByRole('heading', { name: 'Silenciador' })).toBeFocused();
	await expect(page.getByText('Silenciador puesto: si esta combinación falla')).toBeVisible();
	await expect(pistas.getByRole('button', { name: 'Poner el silenciador' })).toHaveCount(0);
});

/** De cada sección nueva, una pieza: cómo se llama, qué se ve al probarla y dónde está al llevarla. */
const PIEZAS: {
	ver: string;
	pieza: string;
	cual: string;
	precio: number;
	vista: string;
	poner: string;
	quitar: string;
	donde: string;
	seVe: (page: Page) => Promise<boolean>;
}[] = [
	{
		ver: 'placas',
		pieza: 'la placa',
		cual: 'Cerrajería del Norte',
		precio: 250,
		vista: 'Tu nombre en la placa Cerrajería del Norte, de noche',
		poner: 'Ponerla en el carné',
		quitar: 'Quitarla del carné',
		donde: '/expediente',
		seVe: (page) => elCarne(page).locator('[data-placa="placa_cerrajeria_del_norte"]').isVisible()
	},
	{
		ver: 'marcos',
		pieza: 'el marco',
		cual: 'Madera de tranvía',
		precio: 200,
		vista: 'Tu retrato con el marco Madera de tranvía, de noche',
		poner: 'Ponerlo en el retrato',
		quitar: 'Quitarlo del retrato',
		donde: '/expediente',
		seVe: (page) => elCarne(page).locator('[data-marco="marco_madera_de_tranvia"]').isVisible()
	},
	{
		ver: 'terciopelos',
		pieza: 'el terciopelo',
		cual: 'Ciruela',
		precio: 400,
		vista: 'Estuche con el terciopelo Ciruela, de noche',
		poner: 'Forrar el estuche',
		quitar: 'Quitarlo del estuche',
		donde: '/insignias',
		seVe: (page) =>
			page
				.locator('.estuche')
				.evaluate((e) => getComputedStyle(e).backgroundColor === 'rgb(50, 24, 57)', undefined, { timeout: 2000 })
	},
	{
		ver: 'interfaz',
		pieza: 'el esmalte',
		cual: 'Azul telégrafo',
		precio: 1200,
		vista: 'Una pantalla del juego con el esmalte Azul telégrafo, de noche',
		poner: 'Ponerlo en todo el juego',
		quitar: 'Volver al de serie',
		donde: '/plano',
		seVe: (page) => page.evaluate(() => getComputedStyle(document.documentElement).backgroundColor === 'rgb(23, 44, 61)')
	},
	{
		ver: 'sonidos',
		pieza: 'el sonido',
		cual: 'Candado de taquilla',
		precio: 400,
		vista: 'La pieza que suena: Candado de taquilla, de noche',
		poner: 'Ponerlo en el dial',
		quitar: 'Quitarlo del dial',
		donde: '/trastienda?ver=dial',
		seVe: (page) => cosa(page, 'Candado de taquilla Puesto').isChecked({ timeout: 2000 })
	},
	{
		ver: 'ferro',
		pieza: 'el accesorio',
		cual: 'Farolillo',
		precio: 250,
		vista: 'Ferro, y encima: Farolillo, de noche',
		poner: 'Ponérselo a Ferro',
		quitar: 'Quitárselo a Ferro',
		donde: '/plano',
		seVe: (page) =>
			page.getByRole('button', { name: 'Tocar a Ferro' }).locator('[data-accesorio="ferro_farolillo"]').isVisible()
	}
];
const elCarne = (page: Page) => page.getByRole('region', { name: 'Carné de la banda' });

for (const { ver, pieza, cual, precio, vista, poner, quitar, donde, seVe } of PIEZAS) {
	test(`${ver}: se prueba, se compra, se pone, se ve en su sitio y se quita`, async ({ page }) => {
		await page.emulateMedia({ colorScheme: 'dark' });
		await entrarCon(page, conMonedas(), '/mercado');
		await page.getByRole('navigation', { name: 'El género' }).locator(`a[href$="ver=${ver}"]`).click();
		await expect(page).toHaveURL(new RegExp(`ver=${ver}$`));

		await cosa(page, new RegExp(`^${cual} `)).check();
		await expect(page.getByRole('img', { name: vista })).toBeVisible();
		await tener(page, 5000);
		await boton(page, `Comprar ${pieza}`).click();
		await page.getByRole('dialog').getByRole('button', { name: `Comprar ${pieza}` }).click();
		await tener(page, 5000 - precio);
		await expect(boton(page, poner)).toBeFocused();
		await page.keyboard.press('Enter');
		await expect(boton(page, quitar)).toBeFocused();
		await expect(cosa(page, new RegExp(`^${cual} .*Puest[oa]$`))).toBeChecked();

		await descansar(page);
		await page.goto(donde);
		await expect.poll(() => seVe(page).catch(() => false), { timeout: 15_000 }).toBe(true);

		await page.goto(`/mercado?ver=${ver}`);
		await cosa(page, new RegExp(`^${cual} `)).check();
		await boton(page, quitar).click();
		await expect(boton(page, poner)).toBeFocused();
		await descansar(page);
		await page.goto(donde);
		await expect(page.getByRole('main')).toBeVisible();
		await expect.poll(() => seVe(page).catch(() => false), { timeout: 15_000 }).toBe(false);
	});
}

test('sin ningún terciopelo comprado, el estuche es el verde de serie, de día y de noche', async ({ page }) => {
	await entrarCon(page, conBotin(), '/insignias');
	for (const [colorScheme, verde] of [
		['dark', 'rgb(18, 48, 42)'],
		['light', 'rgb(30, 70, 59)']
	] as const) {
		await page.emulateMedia({ colorScheme });
		await expect(page.locator('.estuche')).toHaveCSS('background-color', verde);
	}
	// Y en la muestra de la trastienda.
	await page.goto('/trastienda?ver=estuche');
	await expect(page.locator('.escaparate .forro')).toHaveCSS('fill', 'rgb(30, 70, 59)');
});

test('los sonidos se escuchan antes de comprarlos, aunque el juego esté en silencio', async ({ page }) => {
	const pedidos: string[] = [];
	page.on('request', (p) => {
		if (/\/audio\//.test(p.url())) pedidos.push(p.url());
	});
	await entrarCon(page, conMonedas(), '/mercado?ver=sonidos');
	await boton(page, 'Silenciar').click();
	await cosa(page, /^Ábaco del Mercado/).check();
	await boton(page, 'Escuchar').click();
	// Quien pide oírlo quiere oírlo: vuelve el sonido.
	await expect(boton(page, 'Silenciar')).toBeVisible();
	// El WebKit de Playwright para Windows no trae Web Audio: ahí no hay nada que descargar.
	if (await page.evaluate(() => typeof AudioContext === 'undefined')) return;
	await expect.poll(() => pedidos.length).toBeGreaterThan(0);
	await tener(page, 5000);
});

test('Ferro lleva varias cosas a la vez, y en la trastienda son casillas', async ({ page }) => {
	await entrarCon(page, conMonedas(['ferro_bufanda', 'ferro_pajarita']), '/trastienda?ver=ferro');
	const ferro = page.getByRole('region', { name: 'Lo que lleva Ferro' });
	await expect(ferro).toContainText('No lleva nada encima.');
	const casilla = (nombre: string) => ferro.getByRole('checkbox', { name: nombre });
	await casilla('Bufanda').focus();
	await page.keyboard.press('Space');
	await expect(casilla('Bufanda Puesto')).toBeChecked();
	await casilla('Pajarita').check();
	await expect(ferro).toContainText('Lleva: Bufanda, Pajarita.');
	await expect(ferro.getByRole('img')).toHaveAccessibleName(/^Ferro, y encima: Bufanda, Pajarita, de/);
	await expect(ferro.getByRole('img').locator('[data-accesorio]')).toHaveCount(2);
	await casilla('Bufanda').uncheck();
	await expect(ferro).toContainText('Lleva: Pajarita.');
});

test('las portadas y las anillas no se compran: se eligen en la trastienda, que dice cómo se ganan', async ({ page }) => {
	await entrarCon(page, conMonedas(['portada_diccionario', 'anilla_de_laton']), '/trastienda?ver=cuaderno');
	const portada = page.getByRole('region', { name: 'La portada del Cuaderno' });
	const anilla = page.getByRole('region', { name: 'La anilla del llavero' });
	await expect(portada).toContainText('Llevas puesta: Hule verde.');
	await portada.getByRole('radio', { name: 'Diccionario' }).check();
	await expect(portada).toContainText('Llevas puesta: Diccionario.');
	await anilla.getByRole('radio', { name: 'Anilla de latón' }).check();
	await expect(anilla).toContainText('Llevas puesta: Anilla de latón.');

	await portada.getByText(/^Por conseguir: \d+$/).click();
	await expect(portada.getByRole('listitem').filter({ hasText: /^Marmoleado: con la insignia/ })).toBeVisible();
	const seVende = page.getByRole('navigation', { name: 'Lo que hay en la trastienda' });
	await expect(seVende).toBeVisible();
	await expect(portada.getByRole('link', { name: 'el mercado del Tuerto' })).toHaveCount(0);

	await descansar(page);
	await portada.getByRole('link', { name: 'Abrir el Cuaderno' }).click();
	await expect(page.locator('[data-portada="portada_diccionario"]').filter({ visible: true })).toHaveCount(1);
	await page.goto('/llavero');
	await expect(page.locator('[data-anilla="anilla_de_laton"]').first()).toBeAttached();
});

test('un esmalte de la interfaz: Ajustes lo ofrece si es tuyo, y al devolverlo ya no', async ({ page }) => {
	const enAjustes = page.getByRole('radiogroup', { name: 'Esmalte de la interfaz' });
	const abrirAjustes = async () => {
		await descansar(page);
		await page.goto('/ajustes/aspecto');
		await expect(page.getByRole('radiogroup', { name: 'Contraste alto' })).toBeVisible();
	};
	const html = page.locator('html');
	await page.emulateMedia({ colorScheme: 'light' });
	await entrarCon(page, conMonedas(), '/ajustes/aspecto');
	await expect(page.getByRole('radiogroup', { name: 'Contraste alto' })).toBeVisible();
	await expect(enAjustes).toHaveCount(0);

	const comprar = async () => {
		await page.goto('/mercado?ver=interfaz');
		await cosa(page, /^Gris acero/).check();
		await expect(page.getByText('Solo cambia el modo de día: de noche, todo sigue como siempre.')).toBeVisible();
		await boton(page, 'Comprar el esmalte').click();
		await page.getByRole('dialog').getByRole('button', { name: 'Comprar el esmalte' }).click();
		await boton(page, 'Ponerlo en todo el juego').click();
		await expect(html).toHaveAttribute('data-esmalte', 'gris-acero');
	};
	await comprar();
	// Al devolverlo se lo quita: no se queda puesto algo que ya no se tiene.
	await boton(page, 'Devolver al Tuerto').click();
	await expect(html).not.toHaveAttribute('data-esmalte', 'gris-acero');
	await tener(page, 5000);
	await abrirAjustes();
	await expect(enAjustes).toHaveCount(0);

	await comprar();
	await abrirAjustes();
	await expect(enAjustes.getByRole('radio')).toHaveCount(2);
	await enAjustes.getByRole('radio', { name: 'De serie' }).check();
	await expect(html).not.toHaveAttribute('data-esmalte', 'gris-acero');
	await enAjustes.getByRole('radio', { name: 'Gris acero (día)' }).check();
	await expect(html).toHaveAttribute('data-esmalte', 'gris-acero');
	await page.goto('/trastienda?ver=interfaz');
	await expect(cosa(page, 'Gris acero Puesto')).toBeChecked();
});

test('un esmalte de la interfaz que se llevaba de antes no se pierde', async ({ page }) => {
	await entrarCon(page, conMonedas(), '/ajustes/aspecto');
	// Con el primer cambio se guardan los ajustes de esta partida.
	await page.getByRole('radiogroup', { name: 'Fondos ilustrados' }).getByRole('radio', { name: 'Sencillos' }).check();
	await expect(page.locator('html')).toHaveAttribute('data-fondos', 'sencillos');
	await page.evaluate(() => {
		const documento = JSON.parse(localStorage.getItem('rc.ajustes.v1')!);
		const suyos = documento.partidas[documento.activa] ?? {};
		documento.partidas[documento.activa] = { ...suyos, aspecto: { ...suyos.aspecto, esmalte: 'azul-telegrafo' } };
		localStorage.setItem('rc.ajustes.v1', JSON.stringify(documento));
	});
	await page.reload();
	const enAjustes = page.getByRole('radiogroup', { name: 'Esmalte de la interfaz' });
	await expect(enAjustes.getByRole('radio', { name: 'Azul telégrafo (noche)' })).toBeChecked();
	await enAjustes.getByRole('radio', { name: 'De serie' }).check();
	await enAjustes.getByRole('radio', { name: 'Azul telégrafo (noche)' }).check();
	await expect(page.locator('html')).toHaveAttribute('data-esmalte', 'azul-telegrafo');
});

test('la trastienda: los trofeos, y con las flechas se cambia lo que se lleva puesto', async ({ page }) => {
	await page.emulateMedia({ colorScheme: 'dark' });
	await entrarCon(page, conBotin(), '/');
	await page.getByRole('link', { name: /^La trastienda/ }).click();
	await expect(titulo(page, 'La trastienda')).toBeVisible();
	const carteles = page.getByRole('navigation', { name: 'Lo que hay en la trastienda' });
	await carteles.getByRole('link', { name: 'Trofeos' }).click();
	const trofeos = page.getByRole('region', { name: 'Trofeos' });
	// Hay un sitio por parada en servicio, así que el total crece con el contenido.
	await expect(trofeos).toContainText(/\b2 de \d+\./);
	const sitio = trofeos.getByRole('listitem');
	await expect(sitio.nth(0)).toHaveText(/Carné de la banda\s*Estación del Norte/);
	await expect(sitio.nth(1)).toHaveText(/Lacre de apartados\s*Barrio de los Casilleros/);
	await expect(sitio.nth(2)).toHaveText(
		/Un sitio libre\s*Termina «Mercado de Pesos y Medidas» para llenarlo\./
	);

	await carteles.getByRole('link', { name: 'Mi aspecto' }).click();
	const panuelo = page.getByRole('region', { name: 'El pañuelo' });
	await expect(panuelo.getByRole('radio', { name: 'Latón Puesto' })).toBeChecked();
	await panuelo.getByRole('radio', { name: 'Latón Puesto' }).focus();
	await page.keyboard.press('ArrowRight');
	await page.keyboard.press('ArrowRight');
	await expect(panuelo.getByRole('radio', { name: 'Azul telégrafo Puesto' })).toBeChecked();
	await expect(panuelo).toContainText('Llevas puesto: Azul telégrafo.');
	await expect(panuelo.getByRole('img')).toHaveAccessibleName('Tu silueta con el pañuelo Azul telégrafo, de noche');

	// El esmalte de lacre viene con el Barrio de los Casilleros.
	await carteles.getByRole('link', { name: 'El dial' }).click();
	const dial = page.getByRole('region', { name: 'El esmalte del dial' });
	await dial.getByRole('radio', { name: 'Lacre' }).check();
	await expect(dial).toContainText('Llevas puesto: Lacre.');

	// Se queda guardado.
	await descansar(page);
	await page.reload();
	await expect(dial.getByRole('radio', { name: 'Lacre Puesto' })).toBeChecked();
	await page.goto('/trastienda');
	await expect(panuelo.getByRole('radio', { name: 'Azul telégrafo Puesto' })).toBeChecked();

	// Al mercado se va y se vuelve por el mismo sitio.
	await page.getByRole('banner').getByRole('link', { name: 'El mercado del Tuerto' }).click();
	await page.getByRole('link', { name: 'Volver a la trastienda' }).click();
	await expect(titulo(page, 'La trastienda')).toBeFocused();
});

test('el carné de la trastienda: el marco se quita con «Ninguno», y el título se elige entre los ganados', async ({ page }) => {
	await entrarCon(page, conMonedas(['marco_escaparate']), '/trastienda');
	const marco = page.getByRole('region', { name: 'El marco' });
	const enElCarne = elCarne(page).locator('[data-marco]');
	await expect(marco.getByRole('radio', { name: 'Ninguno Puesto' })).toBeChecked();
	await expect(enElCarne).toHaveCount(0);
	await marco.getByRole('radio', { name: 'Escaparate' }).check();
	await expect(enElCarne).toHaveAttribute('data-marco', 'marco_escaparate');
	await marco.getByRole('radio', { name: 'Ninguno' }).check();
	await expect(enElCarne).toHaveCount(0);
	await expect(marco).toContainText('Llevas puesto: Ninguno.');

	const eleccion = page.getByRole('combobox', { name: 'Tu título' });
	const texto = await eleccion.getByRole('option').nth(1).innerText();
	await eleccion.selectOption({ index: 1 });
	await expect(elCarne(page)).toContainText(`«${texto}»`);
	await eleccion.selectOption('');
	await expect(elCarne(page)).not.toContainText('«');
});

test('sin terminar el prólogo no hay mercado ni trastienda a la vista', async ({ page }) => {
	await entrarCon(page, partidaEnLaParada(0, 'Rosa'));
	await expect(page.getByRole('link', { name: 'Volver a la portada' })).toBeVisible();
	await expect(page.getByRole('link', { name: 'El mercado del Tuerto' })).toHaveCount(0);
	await page.goto('/');
	await expect(page.getByRole('link', { name: 'Seguir el golpe' })).toBeVisible();
	await expect(page.getByRole('link', { name: /^La trastienda/ })).toHaveCount(0);

	// Con la dirección se llega, pero no se vende nada: se dice cuándo abre.
	await page.goto('/mercado');
	await expect(page.getByText('El mercado se abre al terminar el prólogo.')).toBeVisible();
	await expect(boton(page, /^Comprar/)).toHaveCount(0);
	await expect(page.getByRole('radio')).toHaveCount(0);
	const { violations } = await new AxeBuilder({ page }).analyze();
	expect(violations).toEqual([]);
	await page.getByRole('link', { name: 'Ir al plano' }).click();
	await expect(page).toHaveURL('/plano');
});

test('con contraste alto, el dial no lleva color y se avisa', async ({ page }) => {
	await entrarCon(page, conBotin(), '/ajustes/aspecto');
	await page.getByRole('radiogroup', { name: 'Contraste alto' }).getByRole('radio', { name: 'Sí' }).check();
	await page.goto('/trastienda');
	await expect(page.getByText('Con contraste alto, los pañuelos se ven lisos, de color latón.')).toBeVisible();
	await expect(page.getByText('Con contraste alto, la placa es siempre la de latón.')).toBeVisible();
	await page.goto('/trastienda?ver=dial');
	await expect(page.getByText('Con contraste alto, el dial usa su esmalte de alto contraste.')).toBeVisible();
	await page.goto('/trastienda?ver=estuche');
	await expect(page.getByText('Con contraste alto, el estuche es siempre el verde.')).toBeVisible();
});

test('un alias de 20 letras cabe en todas las placas, también a 320 px', async ({ page }) => {
	await page.setViewportSize({ width: 320, height: 700 });
	const largo = 'Wenceslao Montemayor';
	const placas = ['placa_gran_hotel', 'placa_la_puntual', 'placa_cocheras_municipales'];
	await entrarCon(page, conMonedas(placas, largo), '/trastienda');
	const placa = page.getByRole('region', { name: 'La placa' });
	for (const nombre of ['Gran Hotel Continental', 'Relojería La Puntual', 'Cocheras Municipales']) {
		await placa.getByRole('radio', { name: nombre }).check();
		await expect(elCarne(page)).toContainText(largo);
		const sobra = await page.locator('.placa .letras').evaluateAll((todas) =>
			todas.map((e) => Math.max(e.scrollWidth - e.clientWidth, e.getBoundingClientRect().height - e.parentElement!.clientHeight))
		);
		expect(Math.max(...sobra), nombre).toBeLessThanOrEqual(0);
	}
	expect(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth)).toBe(true);
});

for (const colorScheme of ['dark', 'light'] as const) {
	for (const [width, height] of [
		[1280, 800],
		[390, 844]
	] as const) {
		test.describe(`${colorScheme === 'dark' ? 'de noche' : 'de día'}, a ${width} px`, () => {
			test.use({ colorScheme, viewport: { width, height } });

			test('axe sin violaciones y nada se sale', async ({ page, browserName }) => {
				test.skip(browserName !== 'chromium', 'axe mira el árbol de la página: es el mismo en todos');
				test.setTimeout(120_000);
				const problemas: string[] = [];
				const mirar = async (donde: string) => {
					await quieta(page);
					const { violations } = await new AxeBuilder({ page }).analyze();
					for (const v of violations) {
						problemas.push(`${donde}: ${v.id} ${v.nodes.map((n) => n.target.join(' ')).slice(0, 3).join(', ')}`);
					}
					const sobra = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
					if (sobra > 0) problemas.push(`${donde}: se sale ${sobra} px`);
				};

				const ganadas = ['ferro_bufanda', 'ferro_pajarita', 'portada_marmoleado', 'marco_filete_dorado', 'placa_la_puntual'];
				await entrarCon(page, conMonedas([...ganadas, 'terciopelo_granate']), '/mercado');
				await cosa(page, /^Granate/).check();
				await mirar('esmaltes');
				await boton(page, 'Comprar el esmalte').click();
				await mirar('la pregunta');
				await page.keyboard.press('Escape');
				await cosa(page, /^Pan de oro/).check();
				await mirar('algo que se gana');
				for (const nombre of ['Placas', 'Marcos', 'Pañuelos', 'Sonidos', 'Ferro', 'Terciopelos', 'Interfaz']) {
					const enlace = page.getByRole('navigation', { name: 'El género' }).getByRole('link', { name: nombre });
					await enlace.click();
					await expect(enlace).toHaveAttribute('aria-current', 'page');
					await expect(page.getByRole('radio').first()).toBeVisible();
					await mirar(`mercado, ${nombre}`);
				}
				await page.goto('/trastienda');
				await expect(cosa(page, 'Filete dorado')).toBeVisible();
				await mirar('trastienda');
				await cosa(page, 'Filete dorado').check();
				await cosa(page, 'Relojería La Puntual').check();
				await mirar('trastienda, con el carné cambiado');
				for (const nombre of ['El dial', 'El estuche', 'Cuaderno y llavero', 'Ferro', 'La interfaz', 'Trofeos']) {
					const enlace = page
						.getByRole('navigation', { name: 'Lo que hay en la trastienda' })
						.getByRole('link', { name: nombre });
					await enlace.click();
					await expect(enlace).toHaveAttribute('aria-current', 'page');
					if (nombre === 'El estuche') await cosa(page, 'Granate').check();
					if (nombre === 'Cuaderno y llavero') await page.getByText(/^Por conseguir/).first().click();
					await mirar(`trastienda, ${nombre}`);
				}
				await descansar(page);
				await page.goto('/insignias');
				await expect(page.locator('.estuche')).toBeVisible();
				await mirar('el estuche granate');
				await page.goto('/');
				await expect(page.getByRole('link', { name: /^La trastienda/ })).toBeVisible();
				await mirar('portada');
				expect(problemas).toEqual([]);
			});
		});
	}
}
