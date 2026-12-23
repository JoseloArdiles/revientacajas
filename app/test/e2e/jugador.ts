// Quien juega el prólogo en las pruebas: mira la pantalla y contesta, bien o mal a propósito.
//
// No lleva las respuestas escritas: las pregunta al mismo núcleo que usa el juego, con el contenido que se
// acaba de generar. Así, cambiar un reto no rompe estas pruebas; dejar uno que no se pueda contestar, sí.
import { readFileSync } from 'node:fs';
import { expect, type Locator, type Page } from '@playwright/test';
import {
	initSync,
	Motor,
	type Respuesta,
	type Salida,
	type VistaReto
} from '../../src/lib/nucleo/generado/nucleo.js';
import { sinMarcas } from '../../src/lib/textos.ts';

const contenido = new URL('../../static/contenido/', import.meta.url);
const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);

interface DistritoDelIndice {
	parada: number | 'banco';
	archivos: { ruta: string }[];
}

/** Lo mismo escrito igual: sin marcas y con un solo espacio entre palabras. */
const limpio = (texto: string) => sinMarcas(texto).replace(/\s+/g, ' ').trim();

export class Jugador {
	readonly page: Page;
	private motor: Motor;
	/** El identificador de cada reto, por su título. */
	private retos = new Map<string, string>();

	constructor(page: Page, parada = 0) {
		this.page = page;
		initSync({ module: readFileSync(wasm) });
		const indice = readFileSync(new URL('indice.json', contenido), 'utf8');
		this.motor = new Motor(indice, undefined, 1n);
		const { distritos } = JSON.parse(indice) as { distritos: DistritoDelIndice[] };
		for (const { ruta } of distritos.find((d) => d.parada === parada)?.archivos ?? []) {
			const texto = readFileSync(new URL(ruta, contenido), 'utf8');
			this.motor.cargar_distrito(texto);
			const { retos } = JSON.parse(texto) as { retos: { id: string; titulo: string }[] };
			for (const { id, titulo } of retos) {
				if (this.retos.has(titulo)) throw new Error(`Dos retos se titulan igual: ${titulo}`);
				this.retos.set(titulo, id);
			}
		}
	}

	boton(nombre: string | RegExp): Locator {
		return this.page.getByRole('button', { name: nombre });
	}

	/** El reto que se ve y una respuesta buena. */
	private async leer(): Promise<{ reto: VistaReto; buena: Respuesta }> {
		const titulo = (await this.page.locator('#titulo-reto').textContent())?.trim() ?? '';
		const id = this.retos.get(titulo);
		if (!id) throw new Error(`En pantalla hay un reto que no conozco: «${titulo}»`);
		const reto = this.motor.pregunta(id, 1n);
		// Da igual qué se conteste: la corrección trae siempre la solución.
		const buena = this.motor.corregir_pregunta(id, 1n, algo(reto)).soluciones[0]?.respuesta;
		if (!reto || !buena) throw new Error(`El reto ${id} no tiene solución`);
		return { reto, buena };
	}

	/** Contesta lo que hay en pantalla y lo prueba. Mal: con algo que no es la solución. */
	async contestar(bien: boolean): Promise<string> {
		const idea = this.boton('Ya tengo una idea');
		await expect(this.page.locator('#titulo-reto')).toBeVisible();
		if (await idea.isVisible()) await idea.click();
		const { reto, buena } = await this.leer();
		await this.poner(reto, bien ? buena : otra(reto, buena));
		await this.boton('Probar combinación').click();
		return reto.id;
	}

	private async poner(reto: VistaReto, respuesta: Respuesta) {
		const { page } = this;
		const { cuerpo } = reto;
		const linea = (n: number) => page.getByLabel(`Línea ${n}`, { exact: true });

		if (respuesta.tipo === 'Opcion' && cuerpo.tipo === 'OpcionMultiple') {
			await this.elegir(cuerpo.opciones[respuesta.indice]!);
		} else if (respuesta.tipo === 'Opciones' && cuerpo.tipo === 'OpcionMultiple') {
			for (const i of respuesta.indices) await this.elegir(cuerpo.opciones[i]!);
		} else if (respuesta.tipo === 'Opcion' && cuerpo.tipo === 'PredecirSalida') {
			await this.elegirSalida(cuerpo.salidas[respuesta.indice]!);
		} else if (respuesta.tipo === 'Texto') {
			await page.locator('.respuesta textarea').fill(respuesta.texto.replace(/\n$/, ''));
			if (respuesta.panico) await page.locator('.respuesta input[type="checkbox"]').check();
		} else if (respuesta.tipo === 'Compila' && cuerpo.tipo === 'Compila') {
			await this.elegirSalida(cuerpo.salidas[respuesta.salida]!);
		} else if (respuesta.tipo === 'NoCompila' && cuerpo.tipo === 'Compila') {
			await this.elegir(cuerpo.motivos[respuesta.motivo]!);
			if (cuerpo.pide_linea) await linea(respuesta.linea ?? 1).check();
		} else if (respuesta.tipo === 'Huecos') {
			for (const [i, valor] of respuesta.valores.entries()) {
				await page.locator('.codigo .hueco').nth(i).fill(valor);
			}
		} else if (respuesta.tipo === 'Orden' && cuerpo.tipo === 'Ordenar') {
			for (const cual of respuesta.lineas) {
				const texto = cuerpo.lineas[cual]!.map((f) => f.texto).join('');
				await page.locator('.bandeja').getByRole('button', { name: texto }).first().click();
			}
		} else if (respuesta.tipo === 'Preguntas' && cuerpo.tipo === 'LeerFicha') {
			for (const [i, cual] of respuesta.por_pregunta.entries()) {
				await this.elegir(
					cuerpo.preguntas[i]!.opciones[cual]!,
					page.locator('.respuesta .opciones').nth(i)
				);
			}
		} else if (respuesta.tipo === 'Lineas') {
			for (const n of respuesta.lineas) await linea(n).check();
		} else {
			throw new Error(`No sé contestar ${respuesta.tipo} en un reto de ${cuerpo.tipo}`);
		}
	}

	/** Marca la opción con ese texto. */
	private async elegir(texto: string, donde: Locator = this.page.locator('.respuesta .opciones')) {
		await this.marcar(donde.locator('label'), (visto) => visto === limpio(texto), texto);
	}

	private async elegirSalida({ texto, panico = false }: Salida) {
		const dentro = limpio(texto) || 'No imprime nada';
		await this.marcar(
			this.page.locator('.respuesta .opciones label:has(.salida)'),
			(visto) => visto.replace(/ ?y se detiene.*$/, '') === dentro && /se detiene/.test(visto) === panico,
			dentro
		);
	}

	private async marcar(opciones: Locator, es: (visto: string) => boolean, cual: string) {
		const vistos = await opciones.locator('.cual').allInnerTexts();
		// Los espacios de una salida pueden verse como puntos.
		const i = vistos.findIndex((v) => es(v.replaceAll('·', ' ').replace(/\s+/g, ' ').trim()));
		if (i === -1) throw new Error(`No veo la opción «${cual}» entre: ${vistos.join(' | ')}`);
		await opciones.nth(i).locator('input').check();
	}

	/** Abre la taquilla con lo que contesta la cerradura, solo con el teclado. Dice en cuántos intentos. */
	async abrirTaquilla(): Promise<number> {
		const { page } = this;
		const todas = todasLasCombinaciones();
		let posibles = todas;
		const filas = page.locator('main ol li');
		/** Lee lo que ha contestado a un intento, y descarta lo que ya no puede ser. */
		const leer = async (intento: number): Promise<boolean> => {
			const fila = filas.nth(intento - 1);
			await expect(fila).toBeVisible();
			const cifras = (await fila.locator('strong').allInnerTexts()).map(Number);
			const dice = await fila
				.locator('.respuesta')
				.evaluateAll((unas) =>
					unas.map((una) => una.className.match(/EnSuSitio|EnOtroSitio|NoEsta/)?.[0]).join()
				);
			posibles = posibles.filter((c) => loQueDiria(c, cifras) === dice);
			return !/EnOtroSitio|NoEsta/.test(dice);
		};

		await page.getByRole('spinbutton', { name: 'Rueda 1 de 3' }).focus();
		// Puede que ya se haya probado alguna vez.
		const hechos = await filas.count();
		for (let i = 1; i <= hechos; i++) await leer(i);
		for (let intento = hechos + 1; intento <= 6; intento++) {
			const prueba = intento === 1 ? [0, 1, 2] : laQueMasDice(todas, posibles);
			for (const cifra of prueba) await page.keyboard.press(String(cifra));
			await page.keyboard.press('Enter');
			if (await leer(intento)) return intento;
			// El foco está en la última rueda: se vuelve a la primera.
			for (let i = 1; i < 3; i++) await page.keyboard.press('ArrowLeft');
		}
		throw new Error('No se ha abierto la taquilla en seis intentos');
	}

	/** Pasa la escena que haya, frase a frase. */
	async verEscena(titulo: string) {
		const escena = this.page.getByRole('dialog', { name: titulo });
		await expect(escena).toBeVisible();
		for (let i = 0; i < 20 && (await escena.isVisible()); i++) {
			const opcion = escena.getByRole('radio').first();
			if (await opcion.isVisible()) await opcion.check();
			await escena.getByRole('button', { name: /^(Siguiente|Contestar|Terminar)$/ }).click();
			// El último botón cierra la escena, y puede tardar un momento.
			await this.page.waitForTimeout(20);
		}
		await expect(escena).toBeHidden();
	}
}

/** Una respuesta cualquiera del tipo que pide el reto. */
function algo(reto: VistaReto | undefined): Respuesta {
	const cuerpo = reto?.cuerpo;
	switch (cuerpo?.tipo) {
		case 'OpcionMultiple':
			return cuerpo.varias ? { tipo: 'Opciones', indices: [0] } : { tipo: 'Opcion', indice: 0 };
		case 'PredecirSalida':
			return cuerpo.modo === 'Elegir'
				? { tipo: 'Opcion', indice: 0 }
				: { tipo: 'Texto', texto: 'nada de nada', panico: false };
		case 'Compila':
			return { tipo: 'Compila', salida: 0 };
		case 'Hueco':
			return { tipo: 'Huecos', valores: cuerpo.huecos.map(() => 'nada') };
		case 'Ordenar':
			return { tipo: 'Orden', lineas: [0] };
		case 'LeerFicha':
			return { tipo: 'Preguntas', por_pregunta: cuerpo.preguntas.map(() => 0) };
		case 'Senalar':
			return { tipo: 'Lineas', lineas: [1] };
		default:
			throw new Error(`No sé contestar ${reto?.id}`);
	}
}

/** Una respuesta que no es la buena. */
function otra({ cuerpo, id }: VistaReto, buena: Respuesta): Respuesta {
	switch (buena.tipo) {
		case 'Opcion':
			return { tipo: 'Opcion', indice: buena.indice === 0 ? 1 : 0 };
		case 'Opciones':
			return { tipo: 'Opciones', indices: buena.indices.includes(0) ? [1] : [0] };
		case 'Texto':
			return { tipo: 'Texto', texto: 'nada de nada', panico: false };
		case 'Compila':
			return cuerpo.tipo === 'Compila' && cuerpo.motivos.length > 0
				? { tipo: 'NoCompila', motivo: 0, linea: 1 }
				: { tipo: 'Compila', salida: buena.salida === 0 ? 1 : 0 };
		case 'NoCompila':
			return { tipo: 'Compila', salida: 0 };
		case 'Huecos':
			return { tipo: 'Huecos', valores: buena.valores.map(() => 'nada') };
		case 'Orden':
			return { tipo: 'Orden', lineas: [...buena.lineas].reverse() };
		case 'Preguntas':
			return { tipo: 'Preguntas', por_pregunta: buena.por_pregunta.map((i) => (i === 0 ? 1 : 0)) };
		case 'Lineas':
			return { tipo: 'Lineas', lineas: [buena.lineas[0] === 1 ? 2 : 1] };
		default:
			throw new Error(`No sé fallar ${id}`);
	}
}

function todasLasCombinaciones(): number[][] {
	const cifras = Array.from({ length: 10 }, (_, i) => i);
	return cifras.flatMap((a) =>
		cifras.flatMap((b) => cifras.flatMap((c) => (a !== b && b !== c && a !== c ? [[a, b, c]] : [])))
	);
}

/** Lo que contestaría la cerradura a `prueba` si se abriera con `combinacion`. */
const loQueDiria = (combinacion: number[], prueba: number[]): string =>
	prueba
		.map((cifra, i) => {
			if (combinacion[i] === cifra) return 'EnSuSitio';
			return combinacion.includes(cifra) ? 'EnOtroSitio' : 'NoEsta';
		})
		.join();

/** La prueba que más reparte lo que aún es posible: así la taquilla se abre siempre a tiempo. */
function laQueMasDice(todas: number[][], posibles: number[][]): number[] {
	if (posibles.length <= 2) return posibles[0] ?? [];
	let mejor = { prueba: posibles[0] ?? [], quedan: Infinity };
	for (const prueba of [...posibles, ...todas]) {
		const grupos = new Map<string, number>();
		for (const c of posibles) {
			const dice = loQueDiria(c, prueba);
			grupos.set(dice, (grupos.get(dice) ?? 0) + 1);
		}
		const quedan = Math.max(...grupos.values());
		if (quedan < mejor.quedan) mejor = { prueba, quedan };
	}
	return mejor.prueba;
}
