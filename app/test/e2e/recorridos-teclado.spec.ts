// Jugar sin ratón (plan 7.6.4, E2E-09) y sin que nada se mueva (E2E-10). El foco de las pantallas sueltas se mira en
// `tema.spec.ts`, y la apertura con cada ajuste de movimiento, en `apertura.spec.ts`: aquí se juega de verdad.
import { expect, test, type Locator, type Page } from '@playwright/test';
import { Jugador, partidaEnLaParada } from './jugador.ts';
import { entrarCon, quieta, seExplica } from './recorrido.ts';

// ---------------------------------------------------------------------------------------------
// E2E-09. Solo con el teclado
// ---------------------------------------------------------------------------------------------

/** Lo que falla en la parada en la que está el foco, si falla algo. `null`: el foco no está en ninguna pieza. */
async function comoSeVeElFoco(): Promise<{ que: string; fallos: string[] } | null> {
	// Lo que el navegador desplaza para enseñarlo llega en el fotograma siguiente.
	await new Promise((ya) => requestAnimationFrame(() => requestAnimationFrame(ya)));
	const pieza = document.activeElement;
	if (!pieza || pieza === document.body) return null;
	const nombrar = (el: Element) => {
		const texto = el.getAttribute('aria-label') || el.textContent || '';
		const clase = (el.getAttribute('class') ?? '').replace(/\s*svelte-\w+/g, '').trim();
		return `<${el.tagName.toLowerCase()}${clase && ` class="${clase}"`}> «${texto.replace(/\s+/g, ' ').trim().slice(0, 40)}»`;
	};
	const etiqueta = pieza.closest('label') ?? (pieza as HTMLInputElement).labels?.[0];
	const que = nombrar(etiqueta ?? pieza);

	/** Se pinta: ni ella ni lo que la contiene es transparente. */
	const sePinta = (el: Element) => {
		for (let e: Element | null = el; e; e = e.parentElement) {
			if (Number(getComputedStyle(e).opacity) < 0.3) return false;
		}
		return true;
	};
	const conAnillo = (el: Element) => {
		const { outlineStyle, outlineWidth, outlineColor } = getComputedStyle(el);
		const transparente = /^(transparent|rgba\(.*, 0\)|.*\/ 0\))$/.test(outlineColor);
		return outlineStyle !== 'none' && parseFloat(outlineWidth) >= 2 && !transparente && sePinta(el);
	};
	// El anillo lo lleva ella o, si es un círculo que no se pinta, la tecla o el dibujo que lo rodea.
	const alrededor: Element[] = [pieza];
	for (let e = pieza.parentElement, n = 0; e && e !== document.body && n < 4; e = e.parentElement, n++) alrededor.push(e);
	alrededor.push(...(etiqueta?.querySelectorAll('*') ?? []), ...(pieza.parentElement?.children ?? []));
	const marcada = alrededor.find(conAnillo);
	if (!marcada) return { que, fallos: ['no se ve el foco: no tiene contorno'] };

	// Un enlace partido en dos renglones son dos cajas: vale la primera.
	const [primera] = marcada.getClientRects();
	const caja = getComputedStyle(marcada).display === 'inline' && primera ? primera : marcada.getBoundingClientRect();
	const { clientWidth, clientHeight } = document.documentElement;
	const izquierda = Math.max(0, caja.left);
	const derecha = Math.min(clientWidth, caja.right);
	const arriba = Math.max(0, caja.top);
	const abajo = Math.min(clientHeight, caja.bottom);
	if (derecha <= izquierda || abajo <= arriba) return { que, fallos: ['está fuera de la ventana'] };
	const tapan = new Set<string>();
	for (const [x, y] of [
		[0.5, 0.5],
		[0.2, 0.25],
		[0.8, 0.25],
		[0.2, 0.75],
		[0.8, 0.75]
	] as const) {
		const encima = document.elementFromPoint(izquierda + (derecha - izquierda) * x, arriba + (abajo - arriba) * y);
		if (!encima || marcada.contains(encima) || encima.contains(marcada) || pieza.contains(encima)) continue;
		tapan.add(nombrar(encima));
	}
	return { que, fallos: [...tapan].map((t) => `lo tapa ${t}`) };
}

/** Quien juega sin ratón: va con Tab hasta lo que busca, y en cada parada mira que el foco se vea. */
class SinRaton {
	readonly page: Page;
	readonly jugador: Jugador;
	readonly fallos = new Set<string>();
	paradas = 0;

	constructor(page: Page, jugador: Jugador) {
		this.page = page;
		this.jugador = jugador;
		// `Jugador` sabe cuál es la buena, pero la marca con el ratón.
		jugador['marcar'] = async (opciones, es, cual) => {
			const vistas = await opciones.locator('.cual').allInnerTexts();
			const i = vistas.findIndex((v) => es(v.replaceAll('·', ' ').replace(/\s+/g, ' ').trim()));
			if (i === -1) throw new Error(`No veo la opción «${cual}» entre: ${vistas.join(' | ')}`);
			await this.elegir(opciones.nth(i).locator('input'));
		};
	}

	/** Con Tab, y con las flechas dentro de unas opciones. */
	async ir(meta: Locator) {
		await expect(meta).toBeVisible();
		for (let i = 0; i < 90; i++) {
			const como = await meta.evaluate((el) => {
				const aqui = document.activeElement;
				if (aqui === el) return 'ya';
				const deOpciones = (e: Element | null): e is HTMLInputElement =>
					e instanceof HTMLInputElement && e.type === 'radio';
				return deOpciones(aqui) && deOpciones(el) && aqui.name === el.name ? 'ArrowDown' : 'Tab';
			});
			if (como === 'ya') return;
			await this.page.keyboard.press(como);
			this.paradas++;
			const visto = await this.page.evaluate(comoSeVeElFoco);
			const donde = new URL(this.page.url()).pathname;
			for (const fallo of visto?.fallos ?? []) this.fallos.add(`${donde}: ${visto?.que}: ${fallo}`);
		}
		throw new Error(`Con el teclado no se llega a ${String(meta)}`);
	}

	async pulsar(meta: Locator) {
		await this.ir(meta);
		await this.page.keyboard.press('Enter');
	}

	/** Con las flechas se elige al pasar; con Tab hay que marcarla. */
	async elegir(meta: Locator) {
		await this.ir(meta);
		if (!(await meta.isChecked())) await this.page.keyboard.press('Space');
		await expect(meta).toBeChecked();
	}

	/** Contesta bien lo que hay en pantalla. */
	async contestar() {
		const { page, jugador } = this;
		await expect(page.locator('#titulo-reto')).toBeVisible();
		const { reto, buena } = await jugador['leer']();
		const { cuerpo } = reto;
		const linea = (n: number) => this.elegir(page.getByLabel(`Línea ${n}`, { exact: true }));
		if (buena.tipo === 'Orden' && cuerpo.tipo === 'Ordenar') {
			for (const cual of buena.lineas) {
				const texto = cuerpo.lineas[cual]!.map((f) => f.texto).join('');
				const suelta = { name: `Añadir al programa: ${texto}`, exact: true };
				await this.pulsar(page.locator('.bandeja').getByRole('button', suelta).first());
			}
		} else if (buena.tipo === 'Lineas') {
			for (const n of buena.lineas) await linea(n);
		} else if (buena.tipo === 'NoCompila' && cuerpo.tipo === 'Compila') {
			await jugador['elegir'](cuerpo.motivos[buena.motivo]!);
			if (cuerpo.pide_linea) await linea(buena.linea ?? 1);
		} else if (['Opcion', 'Opciones', 'Compila'].includes(buena.tipo)) {
			await jugador['poner'](reto, buena);
		} else {
			throw new Error(`Sin ratón, todavía no sé contestar ${buena.tipo} (${reto.id})`);
		}
		await this.pulsar(jugador.boton('Probar combinación'));
	}

	/** Pasa una escena entera, frase a frase. */
	async verEscena(titulo: string) {
		const escena = this.page.getByRole('dialog', { name: titulo });
		const seguir = escena.getByRole('button', { name: /^(Siguiente|Contestar|Terminar)$/ });
		for (let paso = 1, queda = true; queda; paso++) {
			await expect(escena.locator('.cuenta')).toHaveText(new RegExp(`^${paso} de `));
			const dice = await seguir.innerText();
			if (dice === 'Contestar') await this.elegir(escena.getByRole('radio').first());
			await this.pulsar(seguir);
			queda = dice !== 'Terminar';
		}
		await expect(escena).toBeHidden();
	}

	/** Ni un clic en toda la prueba, y el foco siempre a la vista. */
	async todoBien() {
		expect(await this.page.evaluate(() => sessionStorage.getItem('raton'))).toBeNull();
		expect(this.paradas).toBeGreaterThan(20);
		expect([...this.fallos]).toEqual([]);
	}
}

test.describe('solo con el teclado', () => {
	test.beforeEach(async ({ page, browserName }) => {
		test.skip(
			browserName === 'webkit' && process.platform === 'win32',
			'WebKit en Windows no pasa con Tab por los enlaces ni por los botones'
		);
		await page.emulateMedia({ reducedMotion: 'reduce' });
		page.on('pageerror', (e) => {
			throw e;
		});
		await page.addInitScript(() => {
			addEventListener('pointerdown', () => sessionStorage.setItem('raton', 'sí'), true);
		});
	});

	test('de la portada al cobro de la primera caja, y el foco se ve en cada parada', async ({ page }) => {
		const jugador = new Jugador(page, 0);
		const yo = new SinRaton(page, jugador);
		await page.goto('/');
		await expect(page.getByText('Las partidas se guardan solo en este equipo.')).toBeVisible();
		await yo.pulsar(page.getByRole('link', { name: 'Empezar el golpe' }));

		await yo.ir(page.getByLabel('¿Cómo te llaman'));
		await page.keyboard.press('ControlOrMeta+a');
		await page.keyboard.type('Rosa');
		await yo.pulsar(jugador.boton('Subir al tren'));
		await yo.verEscena('Llegas tarde');

		const pagina = page.getByText(/^Página \d+ de \d+$/);
		const paginas = Number((await pagina.innerText()).split(' de ')[1]);
		let preguntas = 0;
		for (let cual = 1; cual <= paginas; cual++) {
			await expect(pagina).toHaveText(`Página ${cual} de ${paginas}`);
			if (await page.locator('#titulo-reto').isVisible()) {
				await yo.contestar();
				await expect(page.locator('#titulo-resultado')).toHaveText('La rueda encaja');
				preguntas++;
			}
			const seguir = page.getByRole('link', { name: 'Empezar la primera caja' });
			await yo.pulsar(cual < paginas ? jugador.boton('Siguiente') : seguir);
		}
		expect(preguntas).toBeGreaterThan(0);

		await yo.ir(page.getByRole('spinbutton', { name: 'Rueda 1 de 3' }));
		await jugador.abrirTaquilla();
		await page.waitForURL('**/caja/taquilla/resumen');
		await expect(page.getByText('Ya tienes 80 monedas')).toBeVisible();
		// Y se puede seguir.
		await yo.pulsar(jugador.boton('Siguiente caja'));
		await expect(page.getByRole('dialog', { name: 'Primer clac' })).toBeVisible();
		await yo.todoBien();
	});

	/** Entra en la hucha de la cantina, sin empezar y con los consejos de Ferro. */
	async function enLaCantina(page: Page): Promise<SinRaton> {
		const jugador = new Jugador(page, 0);
		const partida = partidaEnLaParada(1, 'Rosa', { antesDe: '00-estacion-del-norte/cantina' });
		const saltar = jugador.boton('Saltar la escena');
		await page.addLocatorHandler(saltar, () => saltar.press('Enter'), { noWaitAfter: true });
		await entrarCon(page, partida, '/distrito/0/caja/cantina/rueda/1', true);
		await expect(page.locator('#titulo-reto')).toBeVisible();
		await expect(jugador.boton('Entendido')).toBeVisible();
		return new SinRaton(page, jugador);
	}

	test('una hucha, de cerrar el consejo de Ferro a girar la manivela', async ({ page }) => {
		const yo = await enLaCantina(page);
		const { jugador } = yo;
		// Para importar la partida sí se ha usado.
		await page.evaluate(() => sessionStorage.removeItem('raton'));
		await yo.pulsar(jugador.boton('Entendido'));
		await expect(jugador.boton('Entendido')).toHaveCount(0);

		const porque = page.getByRole('heading', { name: 'Dígame por qué' });
		const resultado = page.locator('#titulo-resultado');
		for (let rueda = 1; rueda <= 4; rueda++) {
			await expect(page.locator('header')).toContainText(`Rueda ${rueda} de 4`);
			await yo.contestar();
			await expect(porque.or(resultado)).toBeVisible();
			if (await porque.isVisible()) await yo.pulsar(page.locator('.razones button').first());
			await expect(resultado).toHaveText(/^La rueda encaja/);
			await yo.pulsar(jugador.boton(rueda < 4 ? 'Siguiente rueda' : 'Girar la manivela'));
		}
		await page.waitForURL('**/caja/cantina/resumen');
		await expect(page.getByText(/^Botín de la caja: \d+ monedas/)).toBeVisible();
		await yo.todoBien();
	});

	test('el consejo de Ferro no tapa el botón que tiene el foco', async ({ page }) => {
		const yo = await enLaCantina(page);
		const { jugador } = yo;
		const razon = page.locator('.razones button').first();
		const resultado = page.locator('#titulo-resultado');
		for (let rueda = 1; rueda <= 2; rueda++) {
			await yo.contestar();
			await expect(razon.or(resultado)).toBeVisible();
			if (await razon.isVisible()) await razon.press('Enter');
			await expect(resultado).toBeVisible();
			await jugador.boton('Siguiente rueda').press('Enter');
		}
		// En la tercera se ordenan líneas: sin código al lado, las ruedas van debajo de los botones.
		await expect(page.locator('header')).toContainText('Rueda 3 de 4');
		await expect(page.locator('.bandeja')).toBeVisible();
		await expect(jugador.boton('Entendido')).toBeVisible();
		yo.fallos.clear();
		await yo.contestar();

		// FALLO DEL JUEGO, sin arreglar: `elegirSitio`, en `src/lib/ferro/Ferro.svelte`, solo mira si la etiqueta cabe en la
		// ventana. Si no cabe debajo de las ruedas la pone encima, que aquí es donde están «Probar combinación», «No lo sé
		// todavía» (entero) y «Pedir pista». Hasta decir «Entendido» no se ven, y con el ratón tampoco se les puede dar.
		test.fail(true, 'La etiqueta de Ferro tapa los botones de la respuesta');
		expect([...yo.fallos]).toEqual([]);
	});
});

// ---------------------------------------------------------------------------------------------
// E2E-10. Con el movimiento reducido no se mueve nada
// ---------------------------------------------------------------------------------------------

/**
 * Apunta toda animación o transición que mueva algo de sitio o le cambie el tamaño, desde antes de que arranque la app
 * y en todas las páginas que se abran después. Un fundido, un color o una sombra no son movimiento.
 */
async function vigilar(page: Page) {
	const vistos = new Set<string>();
	let pantalla = '';
	await page.exposeFunction('seHaMovido', (que: string) => {
		vistos.add(`${pantalla}: ${que}`);
	});
	await page.addInitScript(() => {
		const avisar = Reflect.get(window, 'seHaMovido') as (que: string) => void;
		const MUEVEN = new Set(
			(
				'transform translate rotate scale offsetDistance offsetPath offsetRotate left right top bottom ' +
				'insetBlockStart insetBlockEnd insetInlineStart insetInlineEnd width height inlineSize blockSize ' +
				'minWidth minHeight maxWidth maxHeight marginTop marginRight marginBottom marginLeft ' +
				'gridTemplateColumns gridTemplateRows backgroundPositionX backgroundPositionY ' +
				'strokeDashoffset cx cy r x y d'
			).split(' ')
		);
		const dichos = new Set<string>();
		function mirar(una: Animation) {
			const efecto = una.effect;
			if (una.playState !== 'running' || !(efecto instanceof KeyframeEffect)) return;
			const dura = Number(efecto.getComputedTiming().duration);
			if (!(dura > 0)) return;
			const pieza = efecto.target;
			const transicion = una instanceof CSSTransition ? una.transitionProperty : undefined;
			// Lo único que puede moverse: un botón se hunde un píxel al pulsarlo (`base.css`, `.boton`; plan 5.7.2). Es la
			// respuesta al dedo, no un desplazamiento, y con «Mínimas» tampoco está.
			if (transicion === 'transform' && dura <= 80 && pieza?.matches('.boton')) return;
			const marcos = efecto.getKeyframes();
			for (const que of new Set(marcos.flatMap((m) => Object.keys(m)))) {
				if (!MUEVEN.has(que) && !que.startsWith('--')) continue;
				const valores = marcos.map((m) => m[que]).filter((v) => v !== undefined);
				if (valores.length > 1 && new Set(valores).size === 1) continue;
				const nombre =
					transicion !== undefined
						? 'transición'
						: `animación${una instanceof CSSAnimation ? ` «${una.animationName}»` : ''}`;
				const clase = (pieza?.getAttribute('class') ?? '').replace(/\s*svelte-\w+/g, '').trim();
				const dicho = `${nombre} de ${que} (${dura} ms) en <${pieza?.tagName.toLowerCase()} class="${clase}">`;
				if (dichos.has(dicho)) continue;
				dichos.add(dicho);
				avisar(dicho);
			}
		}
		const mirarTodas = () => document.getAnimations().forEach(mirar);
		// Una muy corta puede empezar y acabar entre dos fotogramas: por eso también se mira al empezar cada una.
		for (const cuando of ['transitionrun', 'animationstart']) addEventListener(cuando, mirarTodas, true);
		const { animate } = Element.prototype;
		Element.prototype.animate = function (...como) {
			const una = animate.apply(this, como);
			mirar(una);
			return una;
		};
		const cadaFotograma = () => {
			mirarTodas();
			requestAnimationFrame(cadaFotograma);
		};
		requestAnimationFrame(cadaFotograma);
	});
	return { vistos, en: (donde: string) => (pantalla = donde) };
}

test.describe('con el movimiento reducido', () => {
	const COMPLETO = { como: 'en «Completas»', sistema: 'no-preference', ajuste: 'Completas', vale: 'completo' } as const;
	const REDUCIDO = { como: 'si lo pide el sistema', sistema: 'reduce', ajuste: undefined, vale: 'reducido' } as const;
	const MINIMO = { como: 'en «Mínimas»', sistema: 'no-preference', ajuste: 'Mínimas', vale: 'ninguno' } as const;

	type Modo = typeof COMPLETO | typeof REDUCIDO | typeof MINIMO;

	/** Entra con la partida, elige las animaciones y empieza a vigilar lo que se abra después. */
	async function entrar(page: Page, partida: string, { sistema, ajuste, vale }: Modo) {
		await page.emulateMedia({ reducedMotion: sistema });
		const escena = page.getByRole('button', { name: 'Saltar la escena' });
		await page.addLocatorHandler(escena, () => escena.click(), { noWaitAfter: true });
		await entrarCon(page, partida, '/ajustes/movimiento');
		await expect(page.getByRole('radio', { name: 'Mínimas' })).toBeVisible();
		if (ajuste) await page.getByRole('radio', { name: ajuste }).check();
		await expect(page.locator('html')).toHaveAttribute('data-movimiento', vale);
		return vigilar(page);
	}

	for (const modo of [REDUCIDO, MINIMO]) {
		test(`nada se mueve en la portada, el plano, el plan del Jefe ni el estuche, ${modo.como}`, async ({ page }) => {
			const { vistos, en } = await entrar(page, partidaEnLaParada(2, 'Rosa'), modo);
			en('portada');
			await page.goto('/');
			// Lo que se mueve en la portada llega cuando ya está pintada.
			await expect(page.getByText(/^\d+ de \d+ en el estuche$/)).toBeVisible();
			await page.getByRole('link', { name: 'Insignias' }).hover();
			await page.getByRole('link', { name: 'Seguir el golpe' }).hover();
			await quieta(page);

			en('plano');
			await page.getByRole('link', { name: 'Plano de Herrumbre' }).click();
			await page.waitForURL('**/plano');
			// Aquí sale Ferro a señalar la parada.
			await page.locator('a[aria-current="location"]').hover();
			await quieta(page);

			en('plan del Jefe');
			await page.goto('/distrito/0/plan?pagina=2');
			const adelante = page.getByRole('button', { name: 'Paso adelante' }).first();
			await adelante.click();
			await quieta(page);
			await adelante.click();
			await page.getByRole('button', { name: 'Siguiente' }).click();
			await expect(page.getByText(/^Página 3 de/)).toBeVisible();
			await quieta(page);

			en('estuche');
			await page.goto('/insignias');
			const insignia = page.locator('.estuche li button').first();
			await insignia.hover();
			await insignia.click();
			await page.getByRole('radio', { name: 'Por conseguir' }).check();
			await quieta(page);
			expect([...vistos]).toEqual([]);
		});

		test(`nada se mueve en la cerradura, ni al fallar, ni al acertar, ni al cobrar, ${modo.como}`, async ({ page }) => {
			const { vistos, en } = await entrar(page, partidaEnLaParada(1, 'Rosa', { sinLaUltima: true }), modo);
			const jugador = new Jugador(page, 0);
			en('cerradura');
			await page.goto('/distrito/0/caja/J00/rueda/1');
			const manivela = jugador.boton('Girar la manivela');
			for (let turno = 1; turno <= 6; turno++) {
				en(turno === 1 ? 'cerradura, al fallar' : 'cerradura, al acertar');
				await jugador.contestar(turno > 1);
				await seExplica(page);
				await quieta(page);
				if (await manivela.isVisible()) break;
				await jugador.boton(/^(Siguiente rueda|Volver a intentarlo)$/).click();
			}
			en('cobro');
			await manivela.click();
			await page.waitForURL('**/caja/J00/resumen');
			await expect(page.getByRole('heading', { level: 1, name: 'Caja abierta' })).toBeVisible();
			await quieta(page);
			expect([...vistos]).toEqual([]);
		});
	}

	for (const modo of [COMPLETO, REDUCIDO, MINIMO]) {
		const quieto = modo.vale !== 'completo';
		test(`el Cuaderno, dentro de una caja, ${quieto ? 'sale sin deslizarse' : 'se desliza'} ${modo.como}`, async ({ page }) => {
			const { vistos, en } = await entrar(page, partidaEnLaParada(2, 'Rosa'), modo);
			await page.goto('/distrito/2/caja/especias/rueda/1');
			await expect(page.locator('#titulo-reto')).toBeVisible();
			await quieta(page);
			vistos.clear();
			en('Cuaderno');
			await page.getByRole('button', { name: 'Cuaderno' }).click();
			await expect(page.getByRole('heading', { name: 'Cuaderno', level: 2 })).toBeVisible();
			await quieta(page);
			// Con todo en movimiento se ve moverse: así se sabe que lo de vigilar funciona.
			if (!quieto) {
				expect([...vistos].filter((v) => v.includes('class="panel"'))).not.toEqual([]);
				return;
			}
			// FALLO DEL JUEGO, sin arreglar: a `src/lib/cuaderno/Panel.svelte` le falta su regla para
			// `data-movimiento='reducido'` (la tienen `Dialogo.svelte` y `Escena.svelte`), y su animación `entrar` lo trae
			// 2 rem desde la derecha en 200 ms. El plan (5.7.5) solo deja un fundido. Con «Mínimas» sí está bien.
			test.fail(modo.vale === 'reducido', 'El panel del Cuaderno se desliza con las animaciones reducidas');
			expect([...vistos]).toEqual([]);
		});
	}
});
