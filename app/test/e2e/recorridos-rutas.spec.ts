// E2E-14 y E2E-15 (plan 7.6.4): todas las pantallas se abren por su dirección, con la consola limpia y sin pedir nada a
// otro origen; y cada dirección abre lo que dice o, si la partida todavía no llega ahí, un sitio con sentido.
//
// La lista de pantallas sale de `src/routes`: una nueva entra sola. Si lleva algo variable en la dirección, falta decir
// con qué ejemplo se prueba, y hay una prueba que lo pide.
//
// Al final, lo que falta de E2E-19 (los atajos): lo demás está en `atajos.spec.ts`.
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { SECCIONES as DE_AJUSTES } from '../../src/lib/ajustes/secciones.ts';
import { SECCIONES as DEL_CUADERNO } from '../../src/lib/cuaderno/cuaderno.ts';
import { partidaEnLaParada } from './jugador.ts';
import { descansar, entrarCon, esAvisoDeMedida } from './recorrido.ts';

interface Visita {
	ruta: string;
	/** Adónde lleva, si no se queda donde dice. */
	queda?: string;
	/** El `h1`. */
	titulo?: string | RegExp;
	/** Otra cosa que tiene que verse. */
	ve?: (page: Page) => Locator;
}

// --- Las pantallas que hay -------------------------------------------------------------------------------------------

const CARPETA = fileURLToPath(new URL('../../src/routes/', import.meta.url));

/** `/distrito/[id]/plan`, y si pide tener una partida empezada: son las del grupo `(juego)`. */
const PANTALLAS = new Map(
	readdirSync(CARPETA, { recursive: true, encoding: 'utf8' })
		.map((archivo) => archivo.split(/[\\/]/))
		.filter((trozos) => /^\+page\.(svelte|ts)$/.test(trozos.pop() ?? ''))
		.map((trozos): [string, boolean] => [
			`/${trozos.filter((t) => !/^\(.*\)$/.test(t)).join('/')}`,
			trozos.includes('(juego)')
		])
		.sort(([a], [b]) => a.localeCompare(b))
);

const reto = (page: Page) => page.locator('#titulo-reto');
const detalle = (nombre: string | RegExp) => (page: Page) => page.getByRole('region', { name: nombre });
const texto = (que: string | RegExp) => (page: Page) => page.getByText(que);

/** Con una partida que acaba de llegar al Mercado (la parada 2). Las que no están son su propia dirección. */
const EJEMPLOS: Record<string, Visita[]> = {
	'/ajustes': [{ ruta: '/ajustes', queda: '/ajustes/aspecto', titulo: 'Ajustes' }],
	'/ajustes/[seccion]': DE_AJUSTES.map(({ id, nombre }) => ({
		ruta: `/ajustes/${id}`,
		titulo: 'Ajustes',
		ve: (page) => page.getByRole('heading', { level: 2, name: nombre, exact: true })
	})),
	'/ajustes/datos/enviados': [{ ruta: '/ajustes/datos/enviados', queda: '/ajustes/datos', titulo: 'Ajustes' }],
	'/bienvenida': [{ ruta: '/bienvenida', queda: '/', titulo: 'Revientacajas' }],
	'/cuaderno': [{ ruta: '/cuaderno', queda: '/cuaderno/apuntes', titulo: 'Cuaderno' }],
	'/cuaderno/[seccion]/[[cual]]': [
		...Object.keys(DEL_CUADERNO).map((id) => ({ ruta: `/cuaderno/${id}`, titulo: 'Cuaderno' })),
		{ ruta: '/cuaderno/apuntes/C01.7', titulo: 'Cuaderno', ve: detalle(/^Ámbito de bloque/) },
		{ ruta: '/cuaderno/glosario/ambito', titulo: 'Cuaderno', ve: detalle('ámbito') },
		{ ruta: '/cuaderno/laminas/G01-lo-que-dice-el-cartel', titulo: 'Cuaderno', ve: (page) => page.locator('.lamina') }
	],
	'/dev/reto/[id]': [{ ruta: '/dev/reto/R01.6', titulo: 'Reto R01.6', ve: reto }],
	'/distrito/[id]': [
		{ ruta: '/distrito/0', titulo: 'Estación del Norte' },
		{ ruta: '/distrito/2', titulo: 'Mercado de Pesos y Medidas' }
	],
	'/distrito/[id]/caja/[caja]/resumen': [
		{ ruta: '/distrito/1/caja/mostrador/resumen', titulo: 'Caja abierta' }
	],
	'/distrito/[id]/caja/[caja]/rueda/[n]': [
		{ ruta: '/distrito/2/caja/especias/rueda/1', ve: reto },
		// Ya abierta: entrar la empezaría otra vez, y eso se pide en su resumen.
		{
			ruta: '/distrito/1/caja/mostrador/rueda/3',
			queda: '/distrito/1/caja/mostrador/resumen',
			titulo: 'Caja abierta'
		}
	],
	// En la web no hay taller: la caja se abre por piezas.
	'/distrito/[id]/caja/[caja]/taller': [
		{ ruta: '/distrito/2/caja/especias/taller', queda: '/distrito/2/caja/especias/rueda/1', ve: reto }
	],
	// Solo se ofrecen en un momento de la parada: van en su propia prueba.
	'/distrito/[id]/examen': [],
	'/distrito/[id]/prueba': [],
	'/distrito/[id]/lamina/[guion]': [
		{ ruta: '/distrito/1/lamina/G01-lo-que-dice-el-cartel', titulo: 'Lámina', ve: (page) => page.locator('.lamina') }
	],
	'/distrito/[id]/plan': [
		{ ruta: '/distrito/2/plan', titulo: 'El plan del Jefe', ve: texto(/^Página 1 de \d+$/) },
		{ ruta: '/distrito/2/plan?pagina=2', titulo: 'El plan del Jefe', ve: texto(/^Página 2 de \d+$/) }
	],
	'/distrito/[id]/revision': [{ ruta: '/distrito/2/revision', titulo: 'Revisión del Jefe', ve: reto }],
	'/insignias': [
		{ ruta: '/insignias', titulo: 'Insignias' },
		{ ruta: '/insignias?ver=lacre_y_bisagra', titulo: 'Insignias', ve: detalle('Lacre y bisagra') }
	],
	'/llavero': [
		{ ruta: '/llavero', titulo: 'Llavero' },
		{ ruta: '/llavero?llave=C01.7', titulo: 'Llavero', ve: detalle(/^Ámbito de bloque/) }
	],
	'/distrito/[id]/practica': [{ ruta: '/distrito/1/practica', titulo: 'La mesa de trabajo', ve: reto }],
	'/practica': [
		{ ruta: '/practica', titulo: 'La mesa de trabajo', ve: texto('¿Qué llave quieres practicar?') }
	],
	'/practica/[concepto]': [{ ruta: '/practica/C01.1', titulo: 'La mesa de trabajo', ve: reto }],
	'/repaso': [
		{ ruta: '/repaso', titulo: 'El trabajito de la noche', ve: reto },
		{ ruta: '/repaso?parada=1', titulo: 'El trabajito de la noche', ve: reto },
		{ ruta: '/repaso?llave=C01.7', titulo: 'El trabajito de la noche', ve: reto }
	],
	'/taller/etapa/[n]': [
		{ ruta: '/taller/etapa/1', titulo: /Etapa 1\b/ },
		{ ruta: '/taller/etapa/14', titulo: /Etapa 14\b/ }
	]
};

const visitasDe = (pantalla: string): Visita[] => EJEMPLOS[pantalla] ?? [{ ruta: pantalla }];

/** De pocas en pocas: cada prueba tiene que acabar en 30 segundos, y así se ve antes cuál falla. */
function enGrupos<T>(todas: T[], cuantas: number): T[][] {
	return Array.from({ length: Math.ceil(todas.length / cuantas) }, (_, i) =>
		todas.slice(i * cuantas, (i + 1) * cuantas)
	);
}

// --- Qué se vigila ---------------------------------------------------------------------------------------------------

/** La política entera, la de la cabecera de publicación. `vite preview` solo sirve la de los programas y los estilos. */
const POLITICA =
	/^\s+Content-Security-Policy:\s*(.+?)\s*$/m.exec(
		readFileSync(new URL('../../static/_headers', import.meta.url), 'utf8')
	)?.[1] ?? '';

/** Con los hashes de lo que la página lleva escrito dentro, como la sella `scripts/sellar-cabeceras.mjs`. */
function politicaPara(html: string): string {
	const hashes = [...html.matchAll(/<script(?![^>]*\bsrc=)[^>]*>([\s\S]*?)<\/script>/gi)].map(
		([, dentro = '']) => `'sha256-${createHash('sha256').update(dentro).digest('base64')}'`
	);
	return POLITICA.replace(/script-src [^;]*/, (suya) => [suya, ...hashes].join(' '));
}

/** Las que se están yendo de una pantalla: irse con una descarga a medias la corta, y sale en la consola como un error. */
const yendose = new WeakSet<Page>();

/** Apunta todo lo que no tendría que pasar en una pantalla. Va antes de abrir ninguna. */
async function vigilar(page: Page, origen: string): Promise<string[]> {
	const faltas: string[] = [];
	const apuntar = (que: string) => {
		if (!yendose.has(page)) faltas.push(`${page.url().replace(origen, '')}: ${que}`);
	};
	const deCasa = (url: string) => /^(data|blob):/.test(url) || new URL(url).origin === origen;

	page.on('console', (m) => {
		if (m.type() === 'error') apuntar(`en la consola, ${m.text()}`);
	});
	page.on('pageerror', (e) => {
		if (!esAvisoDeMedida(e)) apuntar(`excepción, ${e.message}`);
	});
	page.on('request', (r) => {
		if (!deCasa(r.url())) apuntar(`petición a otro origen, ${r.url()}`);
	});
	page.on('response', (r) => {
		if (r.request().resourceType() === 'document' || !r.url().startsWith(origen)) return;
		// Publicada, la web contesta a un archivo que no está con su página de siempre y un 200.
		const esPagina = (r.headers()['content-type'] ?? '').startsWith('text/html');
		if (r.status() >= 400 || esPagina) apuntar(`falta un archivo, ${r.url()} (${r.status()})`);
	});
	await page.addInitScript(() =>
		document.addEventListener('securitypolicyviolation', (e) =>
			console.error(`política incumplida: ${e.violatedDirective} ${e.blockedURI}`)
		)
	);
	await page.route(
		(url) => url.origin === origen && !/^\/(_app|arte|audio|contenido|fuentes)\//.test(url.pathname),
		async (route) => {
			if (route.request().resourceType() !== 'document') return route.fallback();
			const respuesta = await route.fetch();
			const html = await respuesta.text();
			const headers = respuesta.headers();
			delete headers['content-encoding'];
			delete headers['content-length'];
			headers['content-security-policy'] = politicaPara(html);
			await route.fulfill({ status: respuesta.status(), headers, body: html });
		}
	);
	return faltas;
}

/** La historia sale al llegar a un sitio por primera vez. Aquí se mira lo que hay detrás. */
async function sinEscenas(page: Page) {
	const saltar = page.getByRole('button', { name: 'Saltar la escena' });
	const saltarla = () => saltar.click({ timeout: 1000 }).catch(() => undefined);
	await page.addLocatorHandler(saltar, saltarla, { noWaitAfter: true });
}

const h1 = (page: Page, name: string | RegExp = /\S/) => page.getByRole('heading', { level: 1, name }).first();

/** Va a una dirección y mira que se vea lo suyo. Si no, se apunta y se sigue con las demás. */
async function visitar(page: Page, { ruta, queda = ruta, titulo, ve }: Visita) {
	yendose.add(page);
	await page.goto('about:blank');
	yendose.delete(page);
	await page.goto(ruta);
	await expect.soft(h1(page, titulo), `el título de ${ruta}`).toBeVisible({ timeout: 10_000 });
	if (ve) await expect.soft(ve(page).first(), `lo que enseña ${ruta}`).toBeVisible();
	await expect.soft(page, `adónde lleva ${ruta}`).toHaveURL(queda);
	// Que dé tiempo a ver lo que se pide al final. Alguna vez Firefox no avisa de que ya no queda nada, y se sigue.
	await page.waitForLoadState('networkidle', { timeout: 10_000 }).catch(() => undefined);
}

const enElMercado = () => partidaEnLaParada(2, 'Rosa', { haceDias: 5 });

/** Entra y pasa la escena de llegada: al saltarla, el distrito lleva a su plan. */
async function llegarAlMercado(page: Page) {
	await sinEscenas(page);
	await entrarCon(page, enElMercado(), '/distrito/2');
	await expect(h1(page, 'El plan del Jefe')).toBeVisible({ timeout: 10_000 });
	await descansar(page);
}

test.beforeEach(async ({ page }) => {
	await page.emulateMedia({ reducedMotion: 'reduce' });
});

// --- E2E-15: todas, con la consola limpia ----------------------------------------------------------------------------

test('cada pantalla tiene su ejemplo, y no sobra ninguno', () => {
	const conHuecos = [...PANTALLAS.keys()].filter((p) => p.includes('['));
	expect(conHuecos.length).toBeGreaterThan(5);
	expect(conHuecos.filter((p) => !EJEMPLOS[p]), 'pantallas sin ejemplo en EJEMPLOS').toEqual([]);
	expect(Object.keys(EJEMPLOS).filter((p) => !PANTALLAS.has(p)), 'ejemplos de pantallas que ya no están').toEqual([]);
});

test('lo que se vigila se ve de verdad', async ({ page, baseURL }) => {
	const faltas = await vigilar(page, baseURL!);
	await page.goto('/privacidad');
	await expect(h1(page)).toBeVisible();
	expect(faltas).toEqual([]);
	await page.evaluate(() => {
		const intruso = document.createElement('script');
		intruso.textContent = 'window.intruso = true';
		document.head.append(intruso);
		// `.invalid` no existe en ninguna red, y además la política no la deja salir.
		fetch('https://otro.invalid/').catch(() => undefined);
		fetch('/arte/no-esta.json').catch(() => undefined);
	});
	await expect.poll(() => faltas.join('\n')).toMatch(/política incumplida: script-src/);
	await expect.poll(() => faltas.join('\n')).toMatch(/política incumplida: connect-src https:\/\/otro\.invalid/);
	await expect.poll(() => faltas.join('\n')).toMatch(/falta un archivo, .*\/arte\/no-esta\.json/);
	expect(await page.evaluate(() => 'intruso' in window)).toBe(false);
});

for (const grupo of enGrupos([...PANTALLAS.keys()].flatMap(visitasDe), 7)) {
	test(`con la consola limpia: ${grupo.map((v) => v.ruta).join(' ')}`, async ({ page, baseURL, browserName }) => {
		const faltas = await vigilar(page, baseURL!);
		await llegarAlMercado(page);
		// El WebKit de Playwright para Windows no trae con qué hacer sonidos, y ese banco no hace otra cosa.
		const sordo = browserName === 'webkit' && process.platform === 'win32';
		for (const visita of grupo) if (!sordo || visita.ruta !== '/dev/sonido') await visitar(page, visita);
		expect(faltas).toEqual([]);
	});
}

/** La prueba, mientras no se haya empezado la parada. El examen, a mitad de una en la que no se ha fallado casi nada. */
const DE_ACCESO = [
	{ ruta: '/distrito/2/prueba', titulo: 'Prueba de acceso', antesDe: undefined },
	{ ruta: '/distrito/1/examen', titulo: 'Examen de acceso', antesDe: '01-barrio-de-los-casilleros/trastienda' }
];

for (const { ruta, titulo, antesDe } of DE_ACCESO) {
	test(`con la consola limpia: ${ruta}`, async ({ page, baseURL }) => {
		const faltas = await vigilar(page, baseURL!);
		await sinEscenas(page);
		await entrarCon(page, partidaEnLaParada(2, 'Rosa', { haceDias: 5, antesDe }));
		await visitar(page, { ruta, titulo, ve: reto });
		expect(faltas).toEqual([]);
	});
}

test('con la consola limpia: una rueda contestada, con su explicación', async ({ page, baseURL }) => {
	const faltas = await vigilar(page, baseURL!);
	await sinEscenas(page);
	const enLaCantina = partidaEnLaParada(1, 'Rosa', { antesDe: '00-estacion-del-norte/cantina' });
	await entrarCon(page, enLaCantina, '/distrito/0/caja/cantina/rueda/1');
	await page.getByRole('button', { name: 'No lo sé todavía' }).click();
	await expect(page.getByRole('heading', { level: 3, name: 'Por qué', exact: true })).toBeVisible();
	await page.waitForLoadState('networkidle');
	expect(faltas).toEqual([]);
});

// --- E2E-14: sin haber empezado ninguna partida ----------------------------------------------------------------------

/** Las que son del juego llevan a la portada, que es donde se empieza. Las demás se leen igual. */
const deQuienLlega = [...PANTALLAS]
	.filter(([pantalla]) => !pantalla.startsWith('/dev/'))
	.flatMap(([pantalla, pidePartida]): Visita[] => {
		const empezar = (page: Page) => page.getByRole('link', { name: 'Empezar el golpe' });
		if (pidePartida) {
			const { ruta } = visitasDe(pantalla)[0] ?? { ruta: pantalla.replace('[id]', '1') };
			return [{ ruta, queda: '/', titulo: 'Revientacajas', ve: empezar }];
		}
		if (pantalla === '/bienvenida') return [{ ruta: '/bienvenida', titulo: 'Antes de subir al tren' }];
		return visitasDe(pantalla);
	});

for (const grupo of enGrupos(deQuienLlega, 9)) {
	test(`sin partida: ${grupo.map((v) => v.ruta).join(' ')}`, async ({ page, baseURL }) => {
		const faltas = await vigilar(page, baseURL!);
		for (const visita of grupo) await visitar(page, visita);
		expect(faltas).toEqual([]);
	});
}

// --- E2E-14: enlaces profundos ---------------------------------------------------------------------------------------

test('la dirección de una rueda abre la caja por donde iba', async ({ page }) => {
	await llegarAlMercado(page);
	await page.goto('/distrito/2/caja/especias/rueda/1');
	await expect(reto(page)).toBeVisible();
	const primero = await reto(page).innerText();
	// «No lo sé todavía» también pasa de rueda, y no hace falta saber la respuesta.
	await page.getByRole('button', { name: 'No lo sé todavía' }).click();
	await expect(page.locator('#titulo-resultado')).toBeVisible();
	await page.getByRole('button', { name: 'Siguiente rueda' }).click();
	await expect(page).toHaveURL('/distrito/2/caja/especias/rueda/2');
	await expect(page).toHaveTitle(/Rueda 2 de \d/);
	await expect(reto(page)).not.toHaveText(primero);
	const segundo = await reto(page).innerText();
	await descansar(page);

	// La de una ya hecha, la suya, una que no hay y el resumen, que aún no tiene: siempre se sigue por la que toca. El
	// número de la dirección solo informa, y no se corrige hasta que se pasa de rueda.
	for (const que of ['rueda/1', 'rueda/2', 'rueda/9', 'resumen']) {
		await page.goto(`/distrito/2/caja/especias/${que}`);
		await expect(reto(page)).toHaveText(segundo);
		await expect(page).toHaveTitle(/Rueda 2 de \d/);
	}
});

test('una insignia y una llave se abren por su dirección, y dicen cómo están', async ({ page }) => {
	await sinEscenas(page);
	await entrarCon(page, enElMercado(), '/insignias?ver=lacre_y_bisagra');
	const insignia = page.getByRole('region', { name: 'Lacre y bisagra' });
	await expect(insignia).toContainText('Termina el Barrio de los Casilleros.');
	await expect(insignia).toContainText(/\d{4}/);
	await page.goto('/llavero?llave=C01.7');
	await expect(page.getByRole('region', { name: /^Ámbito de bloque/ })).toContainText('Tallada');
});

/** Con la partida recién salida del prólogo, El Puerto (la parada 5) queda lejos. */
const LEJOS: Visita[] = [
	{ ruta: '/distrito/5', titulo: 'El Puerto', ve: texto(/^Se abre al terminar /) },
	{ ruta: '/distrito/banco', titulo: 'Banco Central de Herrumbre' },
	...['rueda/1', 'rueda/4', 'resumen', 'taller'].map((que) => ({
		ruta: `/distrito/5/caja/consigna/${que}`,
		queda: '/distrito/5?aviso=bloqueada',
		titulo: 'El Puerto',
		ve: texto(/^Esa caja se abre después/)
	})),
	// Lo que se aprende en una parada se puede leer antes de llegar.
	{ ruta: '/distrito/5/plan', titulo: 'El plan del Jefe', ve: texto(/^Página 1 de \d+$/) }
];
const RONDAS_LEJOS: Visita[] = [
	...['prueba', 'examen', 'revision'].map((que) => ({
		ruta: `/distrito/5/${que}`,
		ve: texto('Ahora no se puede empezar')
	})),
	{ ruta: '/practica/C05.1', titulo: 'La mesa de trabajo', ve: texto('Ahora no se puede empezar') },
	{ ruta: '/distrito/5/practica', titulo: 'La mesa de trabajo', ve: texto('Ahora no se puede empezar') },
	{ ruta: '/golpe-del-dia', titulo: 'Golpe del día', ve: texto(/^El golpe del día se abre al terminar/) },
	{ ruta: '/insignias?ver=lacre_y_bisagra', titulo: 'Insignias', ve: detalle('Lacre y bisagra') },
	{ ruta: '/llavero?llave=C05.1', titulo: 'Llavero', ve: texto(/^En bruto\. Aún no la has trabajado/) }
];

for (const [nombre, lejos] of [
	['las cajas', LEJOS],
	['las rondas y la colección', RONDAS_LEJOS]
] as const) {
	test(`lo que aún no se ha abierto dice por qué y deja seguir: ${nombre}`, async ({ page }) => {
		await sinEscenas(page);
		await entrarCon(page, partidaEnLaParada(1, 'Rosa'));
		await expect(h1(page, 'Plano de Herrumbre')).toBeVisible({ timeout: 10_000 });
		for (const visita of lejos) {
			await visitar(page, visita);
			// Nunca un callejón: hay algo que pulsar para irse.
			await expect.soft(page.getByRole('link', { name: /^(Ir a|Volver a|Empezar|Saltar el plan)/ }).first()).toBeVisible();
		}
	});
}

const NO_EXISTE = 'Esta página no existe en Herrumbre';

test('una dirección mal copiada lo dice y lleva a la portada', async ({ page }) => {
	const MALAS = [
		'/no-existe',
		'/ajustes/nada',
		'/cuaderno/nada',
		'/taller/etapa/15',
		'/distrito/hola',
		'/distrito/5/nada'
	];
	for (const ruta of MALAS) {
		await page.goto(ruta);
		await expect.soft(h1(page, NO_EXISTE), ruta).toBeVisible({ timeout: 10_000 });
	}
	await page.getByRole('link', { name: 'Ir a la portada' }).click();
	await expect(page.getByRole('link', { name: 'Empezar el golpe' })).toBeVisible();
});

test('una caja o una lámina que no existen llevan a su parada', async ({ page }) => {
	await sinEscenas(page);
	await entrarCon(page, enElMercado());
	await visitar(page, {
		ruta: '/distrito/1/caja/no-existe/rueda/1',
		queda: '/distrito/1',
		titulo: 'Barrio de los Casilleros'
	});
	await expect(page.getByText('Esa caja se abre después')).toHaveCount(0);
	await visitar(page, {
		ruta: '/distrito/1/lamina/NO-EXISTE',
		titulo: 'Lámina',
		ve: texto('Esta lámina no existe en Herrumbre.')
	});
	await expect(page.getByRole('link', { name: 'Volver a la parada' })).toBeVisible();
});

test('una parada que no existe no se abre', async ({ page }) => {
	await sinEscenas(page);
	await entrarCon(page, enElMercado(), '/distrito/99');
	await expect(h1(page, NO_EXISTE)).toBeVisible();
	await page.goto('/distrito/16');
	await expect(h1(page, NO_EXISTE)).toBeVisible();
});

// --- E2E-19: los atajos que no mira `atajos.spec.ts` -----------------------------------------------------------------

test('las cifras eligen su opción, y las que sobran no hacen nada', async ({ page }) => {
	await page.goto('/dev/reto/R00.8');
	const opciones = page.locator('.respuesta .opciones').getByRole('radio');
	await expect(opciones).toHaveCount(4);
	for (const cual of [1, 2, 3, 4]) {
		await page.keyboard.press(String(cual));
		await expect(opciones.nth(cual - 1)).toBeChecked();
		await expect(opciones.nth(cual - 1)).toBeFocused();
	}
	for (const sobra of ['5', '6', '0']) await page.keyboard.press(sobra);
	await expect(opciones.nth(3)).toBeChecked();
	await expect(page.locator('#titulo-resultado')).toHaveCount(0);
});

test('la S pasa por las tres seguridades, y vuelve a la primera', async ({ page }) => {
	await sinEscenas(page);
	await entrarCon(page, enElMercado(), '/practica/C01.1');
	const grupo = page.getByRole('group', { name: 'Tu seguridad (opcional)' });
	const idea = page.getByRole('button', { name: 'Ya tengo una idea' });
	await expect(grupo.or(idea)).toBeVisible();
	if (await idea.isVisible()) await idea.click();
	await expect(grupo.getByRole('radio', { checked: true })).toHaveCount(0);
	for (const nombre of ['Lo sé', 'Creo que sí', 'Lo dudo', 'Lo sé']) {
		await page.keyboard.press('s');
		await expect(grupo.getByRole('radio', { name: nombre, exact: true })).toBeChecked();
	}
});
