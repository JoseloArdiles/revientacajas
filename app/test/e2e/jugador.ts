// Quien juega en las pruebas: mira la pantalla y contesta, bien o mal a propósito.
//
// No lleva las respuestas escritas: las pregunta al mismo núcleo que usa el juego, con el contenido que se
// acaba de generar. Así, cambiar un reto no rompe estas pruebas; dejar uno que no se pueda contestar, sí.
import { readFileSync } from 'node:fs';
import { expect, type Locator, type Page } from '@playwright/test';
import {
	type Accion,
	archivo_de_partida,
	initSync,
	Motor,
	type Respuesta,
	type Salida,
	type VistaPartida,
	type VistaReto
} from '../../src/lib/nucleo/generado/nucleo.js';
import { minutosAhora } from '../../src/lib/nucleo/reloj.ts';
import { sinMarcas } from '../../src/lib/textos.ts';

const contenido = new URL('../../static/contenido/', import.meta.url);
const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);

interface DistritoDelIndice {
	parada: number | 'banco';
	/** Los que solo están apuntados no traen ninguno. */
	archivos?: { ruta: string }[];
}

interface RetoDelArchivo {
	id: string;
	titulo: string;
	/** Una sola clave: el tipo de reto. */
	cuerpo: object;
}

/** Lo mismo escrito igual: sin marcas y con un solo espacio entre palabras. */
const limpio = (texto: string) => sinMarcas(texto).replace(/\s+/g, ' ').trim();

export class Jugador {
	readonly page: Page;
	private motor: Motor;
	/** El identificador de cada reto, por su título. */
	private retos = new Map<string, string>();

	/** Conoce los retos de esas paradas: las rondas mezclan los de varias. */
	constructor(page: Page, ...paradas: DistritoDelIndice['parada'][]) {
		this.page = page;
		initSync({ module: readFileSync(wasm) });
		const indice = readFileSync(new URL('indice.json', contenido), 'utf8');
		this.motor = new Motor(indice, undefined, 1n);
		const { distritos } = JSON.parse(indice) as { distritos: DistritoDelIndice[] };
		const suyos = distritos.filter((d) => (paradas.length ? paradas : [0]).some((p) => p === d.parada));
		for (const { ruta } of suyos.flatMap((d) => d.archivos ?? [])) {
			const texto = readFileSync(new URL(ruta, contenido), 'utf8');
			this.motor.cargar_distrito(texto);
			const { retos } = JSON.parse(texto) as { retos: RetoDelArchivo[] };
			for (const { id, titulo, cuerpo } of retos) {
				// El título de un montaje no se ve al jugar, solo los de sus pasos: puede repetir el de una rueda.
				if ('Montaje' in cuerpo) continue;
				// En el Archivo, los que pregunta el plan van en los archivos de las dos salas.
				if ((this.retos.get(titulo) ?? id) !== id) throw new Error(`Dos retos se titulan igual: ${titulo}`);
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
			// Por su texto: en pantalla van en otro orden que aquí.
			if (respuesta.mensaje !== undefined && cuerpo.tipo === 'PredecirSalida') {
				const cual = cuerpo.mensajes[respuesta.mensaje]!;
				await page.getByRole('group', { name: '¿Con qué mensaje?' }).getByRole('radio', { name: cual, exact: true }).check();
			}
		} else if (respuesta.tipo === 'Compila' && cuerpo.tipo === 'Compila') {
			await this.elegirSalida(cuerpo.salidas[respuesta.salida]!);
		} else if (respuesta.tipo === 'NoCompila' && cuerpo.tipo === 'Compila') {
			await this.elegir(cuerpo.motivos[respuesta.motivo]!);
			if (cuerpo.pide_linea) await linea(respuesta.linea ?? 1).check();
		} else if (respuesta.tipo === 'Huecos' && (await page.locator('.codigo .hueco[readonly]').count()) > 0) {
			// Con fichas: siempre en el nivel 1 y, en una pantalla táctil, también en los demás. Cada una va al primer hueco que
			// siga vacío.
			const fichas = page.getByRole('group', { name: 'Fichas' });
			for (const valor of respuesta.valores) {
				await fichas.getByRole('button', { name: valor, exact: true }).click();
			}
		} else if (respuesta.tipo === 'Huecos') {
			for (const [i, valor] of respuesta.valores.entries()) {
				await page.locator('.codigo .hueco').nth(i).fill(valor);
			}
		} else if (respuesta.tipo === 'Orden' && cuerpo.tipo === 'Ordenar') {
			for (const cual of respuesta.lineas) {
				const texto = cuerpo.lineas[cual]!.map((f) => f.texto).join('');
				// El nombre entero: `botin % ladrones` también está dentro de la trampa `botin % ladrones;`.
				const ficha = { name: `Añadir al programa: ${texto}`, exact: true };
				await page.locator('.bandeja').getByRole('button', ficha).first().click();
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
		} else if (respuesta.tipo === 'Opcion' && cuerpo.tipo === 'Arreglar') {
			const queda = limpio(cuerpo.arreglos[respuesta.indice]!.join(' '));
			// En la pantalla, cada trozo va en su renglón, detrás del número de su línea.
			await this.marcar(
				page.locator('.respuesta .opciones label'),
				(visto) => visto.replace(/Línea \d+: /g, '') === queda,
				queda
			);
		} else if (respuesta.tipo === 'Zonas') {
			for (const [i, valor] of respuesta.valores.entries()) {
				await page.locator('.codigo .hueco').nth(i).fill(valor);
			}
		} else if (respuesta.tipo === 'Bug' && cuerpo.tipo === 'EncontrarBug') {
			await linea(respuesta.linea).check();
			if (cuerpo.modo === 'Elegir') await this.elegir(`\`${respuesta.arreglo.trim()}\``);
			else await page.locator('.respuesta input[type="text"]').fill(respuesta.arreglo);
		} else if (respuesta.tipo === 'Brazos' && cuerpo.tipo === 'CompletarMatch') {
			for (const [i, patron] of respuesta.patrones.entries()) {
				if (cuerpo.modo === 'Escribir') await page.locator('.codigo .hueco').nth(i).fill(patron);
				else {
					const patrones = page.getByRole('group', { name: 'Patrones' });
					await patrones.getByRole('button', { name: patron, exact: true }).click();
				}
			}
		} else if (respuesta.tipo === 'Casillas' && cuerpo.tipo === 'Traza' && cuerpo.estados.length > 0) {
			// En la traza de propiedad se elige cómo está cada variable.
			for (const [i, estado] of respuesta.valores.flat().entries()) {
				await page.locator('.respuesta table select').nth(i).selectOption(estado);
			}
		} else if (respuesta.tipo === 'Casillas') {
			// Con el teclado: Intro pasa a la casilla siguiente.
			await page.locator('.respuesta table input').first().focus();
			for (const valor of respuesta.valores.flat()) {
				await page.keyboard.type(valor === '—' ? '-' : valor);
				await page.keyboard.press('Enter');
			}
		} else if (respuesta.tipo === 'Tipos') {
			for (const [i, tipo] of respuesta.por_fila.entries()) {
				await page.locator('.respuesta table select').nth(i).selectOption(tipo);
			}
		} else if (respuesta.tipo === 'Programa') {
			await page.locator('.cm-content').fill(respuesta.texto.replace(/\n$/, ''));
		} else {
			throw new Error(`No sé contestar ${respuesta.tipo} en un reto de ${cuerpo.tipo}`);
		}
	}

	/** Marca la opción con ese texto. */
	private async elegir(texto: string, donde: Locator = this.page.locator('.respuesta .opciones')) {
		await this.marcar(donde.locator('label'), (visto) => visto === limpio(texto), texto);
	}

	private async elegirSalida({ texto, panico = false }: Salida) {
		// Tal cual: las comillas de `left == right` son de la salida, y no marcas.
		const dentro = texto.replace(/\s+/g, ' ').trim() || 'nada';
		await this.marcar(
			this.page.locator('.respuesta .opciones label:has(.salida)'),
			(visto) => visto.replace(/^No (imprime|dice) nada/, 'nada').replace(/ ?y se detiene.*$/, '') === dentro && /se detiene/.test(visto) === panico,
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
			// Al abrirse, pasa sola al resumen, y puede que la última fila ya no esté.
			const abierta = page.getByRole('heading', { name: 'Caja abierta', level: 1 });
			await expect(fila.or(abierta).first()).toBeVisible();
			if (await abierta.isVisible()) return true;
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
		for (let i = 0; i < 40 && (await escena.isVisible()); i++) {
			const opcion = escena.getByRole('radio').first();
			if (await opcion.isVisible()) await opcion.check();
			await escena.getByRole('button', { name: /^(Siguiente|Contestar|Terminar)$/ }).click();
			// El último botón cierra la escena, y puede tardar un momento.
			await this.page.waitForTimeout(20);
		}
		await expect(escena).toBeHidden();
	}
}

/**
 * Una partida con las paradas anteriores ya terminadas, como la guarda «Exportar progreso». La juega el núcleo
 * aquí mismo, sin navegador: así la prueba de una parada no repite las de antes. `haceDias`: cuándo se jugó, para
 * las pruebas en las que importa si las llaves tienen óxido. Sin decirlo, no lo tienen. `sinLaUltima`: queda por
 * abrir la caja del distrito de la parada anterior. `antesDe`: quedan por abrir esa caja y las que van detrás.
 */
export function partidaEnLaParada(
	parada: number,
	alias: string,
	{
		haceDias,
		sinLaUltima = false,
		antesDe,
		fases = 0
	}: { haceDias?: number; sinLaUltima?: boolean; antesDe?: string; fases?: number } = {}
): string {
	initSync({ module: readFileSync(wasm) });
	const indice = readFileSync(new URL('indice.json', contenido), 'utf8');
	const { distritos } = JSON.parse(indice) as { distritos: DistritoDelIndice[] };
	const anteriores = distritos.filter((d) => (d.parada === 'banco' ? fases > 0 : d.parada < parada));
	const textos = anteriores
		.flatMap((d) => d.archivos ?? [])
		.map(({ ruta }) => readFileSync(new URL(ruta, contenido), 'utf8'));
	/** Los archivos de la parada de cada reto. Todos: una llave puede tener ruedas en la caja blindada, que va aparte. */
	const donde = new Map<string, string[]>();
	for (const { archivos = [] } of anteriores) {
		const suyos = archivos.map(({ ruta }) => readFileSync(new URL(ruta, contenido), 'utf8'));
		for (const { id } of suyos.flatMap((texto) => (JSON.parse(texto) as { retos: RetoDelArchivo[] }).retos)) {
			donde.set(id, suyos);
		}
	}
	const nuevo = (suyos: string[], guardada?: string) => {
		const motor = new Motor(indice, guardada, 7n);
		for (const texto of suyos) motor.cargar_distrito(texto);
		return motor;
	};

	const motor = nuevo(textos);
	let minuto = haceDias === undefined ? 29_000_000 : minutosAhora() - haceDias * 24 * 60;
	const hacer = (accion: Accion): VistaPartida => motor.despachar(accion, minuto++).vista;
	let vista = hacer({ tipo: 'Entrar' });
	vista = hacer({ tipo: 'CambiarPerfil', perfil: { ...vista.perfil, alias } });

	/**
	 * Contesta bien la rueda que toca: la respuesta buena la dice una copia de la partida que se rinde. La copia solo
	 * carga la parada del reto: con todas, llegar al final costaba 20 segundos.
	 */
	const contestar = (reto: string) => {
		const copia = nuevo(donde.get(reto) ?? [], motor.exportar());
		const { eventos } = copia.despachar({ tipo: 'NoLoSe', reto }, minuto);
		copia.free();
		const dicho = eventos.find((e) => e.tipo === 'ExplicacionLista');
		const respuesta = dicho?.explicacion.soluciones[0]?.respuesta;
		if (!respuesta) throw new Error(`El reto ${reto} no tiene solución`);
		return hacer({ tipo: 'Responder', reto, respuesta, tiempo_ms: 20_000 });
	};

	const enElBanco = vista.cajas.filter((c) => c.parada === 'banco').slice(0, fases);
	const suyas = vista.cajas
		.filter((c) => c.parada !== 'banco' && anteriores.some((d) => d.parada === c.parada))
		.concat(enElBanco);
	const hasta = antesDe ? suyas.findIndex((c) => c.id === antesDe) : suyas.length - Number(sinLaUltima);
	if (hasta < 0) throw new Error(`No hay ninguna caja ${antesDe}`);
	for (const { id: caja, parada: suya } of suyas.slice(0, hasta)) {
		vista = hacer({ tipo: 'EmpezarCaja', parada: suya, caja });
		let posibles = todasLasCombinaciones();
		for (let i = 0; i < 40; i++) {
			const cerradura = vista.en_juego?.cerradura;
			if (cerradura?.tipo === 'Taquilla') {
				if (cerradura.situacion !== 'EnJuego') break;
				const ultimo = cerradura.intentos.at(-1);
				if (ultimo) {
					posibles = posibles.filter((c) => loQueDiria(c, ultimo.cifras) === ultimo.pistas.join());
				}
				const prueba = ultimo ? laQueMasDice(todasLasCombinaciones(), posibles) : [0, 1, 2];
				vista = hacer({ tipo: 'ProbarCombinacion', caja, combinacion: prueba.join('') });
			} else if (cerradura?.tipo === 'Ruedas' && cerradura.reto && !cerradura.resumen) {
				const reto = cerradura.reto.id;
				vista = cerradura.turno.porque
					? hacer({ tipo: 'ResponderPorque', reto, razon: 0 })
					: contestar(reto);
			} else break;
		}
	}
	const guardada = motor.exportar();
	motor.free();
	return archivo_de_partida(guardada);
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
			return {
				tipo: 'Huecos',
				valores: cuerpo.huecos.map(() => (cuerpo.modo === 'Elegir' && cuerpo.fichas[0]) || 'nada')
			};
		case 'Ordenar':
			return { tipo: 'Orden', lineas: [0] };
		case 'LeerFicha':
			return { tipo: 'Preguntas', por_pregunta: cuerpo.preguntas.map(() => 0) };
		case 'Senalar':
			return { tipo: 'Lineas', lineas: [1] };
		case 'Arreglar':
			return cuerpo.modo === 'Elegir'
				? { tipo: 'Opcion', indice: 0 }
				: { tipo: 'Zonas', valores: cuerpo.zonas.map(() => ')') };
		case 'EncontrarBug':
			return { tipo: 'Bug', linea: 1, arreglo: cuerpo.arreglos[0] ?? ')' };
		case 'CompletarMatch':
			return { tipo: 'Brazos', patrones: cuerpo.brazos.map(() => cuerpo.paleta[0] ?? '_') };
		case 'Traza':
			return { tipo: 'Casillas', valores: cuerpo.lineas.map(() => cuerpo.columnas.map(() => '—')) };
		case 'ElegirTipo':
			return { tipo: 'Tipos', por_fila: cuerpo.filas.map(() => cuerpo.opciones[0]!) };
		case 'Escribir':
			return { tipo: 'Programa', texto: 'fn main() {}\n' };
		default:
			throw new Error(`No sé contestar ${reto?.id}`);
	}
}

/** Una respuesta que no es la buena. */
function otra({ cuerpo, id, fichas }: VistaReto, buena: Respuesta): Respuesta {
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
			// Con fichas, otra de las que hay. Escribiendo, algo que no vale nunca.
			return {
				tipo: 'Huecos',
				valores: buena.valores.map(
					(buen) =>
						(cuerpo.tipo === 'Hueco' &&
							cuerpo.modo === 'Elegir' &&
							cuerpo.fichas.find((f) => f !== buen)) ||
						'nada'
				)
			};
		case 'Orden':
			return { tipo: 'Orden', lineas: [...buena.lineas].reverse() };
		case 'Preguntas':
			return { tipo: 'Preguntas', por_pregunta: buena.por_pregunta.map((i) => (i === 0 ? 1 : 0)) };
		case 'Lineas': {
			// La primera que no sea la buena. Las líneas en blanco no se pueden tocar.
			const lineas = fichas.map((f) => f.texto).join('').split('\n');
			return { tipo: 'Lineas', lineas: [lineas.findIndex((l, i) => l.trim() && i + 1 !== buena.lineas[0]) + 1] };
		}
		case 'Zonas':
			return { tipo: 'Zonas', valores: buena.valores.map(() => ')') };
		case 'Bug': {
			const arreglo = cuerpo.tipo === 'EncontrarBug' && cuerpo.arreglos.find((a) => a !== buena.arreglo);
			return { tipo: 'Bug', linea: buena.linea === 1 ? 2 : 1, arreglo: arreglo || ')' };
		}
		case 'Brazos':
			return {
				tipo: 'Brazos',
				patrones: buena.patrones.map(
					(buen) => (cuerpo.tipo === 'CompletarMatch' && cuerpo.paleta.find((p) => p !== buen)) || '_'
				)
			};
		case 'Casillas':
			// Un número que no sale nunca o, si se elige de una lista, otro estado.
			return {
				tipo: 'Casillas',
				valores: buena.valores.map((fila) =>
					fila.map(
						(buen) => (cuerpo.tipo === 'Traza' && cuerpo.estados.find((e) => e !== buen)) || '777'
					)
				)
			};
		case 'Tipos':
			// En cada fila, otro de los que se ofrecen.
			return {
				tipo: 'Tipos',
				por_fila: buena.por_fila.map(
					(buen) => (cuerpo.tipo === 'ElegirTipo' && cuerpo.opciones.find((t) => t !== buen)) || buen
				)
			};
		case 'Programa':
			return { tipo: 'Programa', texto: 'fn main() {\n    let sin_cerrar = (;\n}' };
		default:
			throw new Error(`No sé fallar ${id}`);
	}
}

export function todasLasCombinaciones(): number[][] {
	const cifras = Array.from({ length: 10 }, (_, i) => i);
	return cifras.flatMap((a) =>
		cifras.flatMap((b) => cifras.flatMap((c) => (a !== b && b !== c && a !== c ? [[a, b, c]] : [])))
	);
}

/** Lo que contestaría la cerradura a `prueba` si se abriera con `combinacion`. */
export const loQueDiria = (combinacion: number[], prueba: number[]): string =>
	prueba
		.map((cifra, i) => {
			if (combinacion[i] === cifra) return 'EnSuSitio';
			return combinacion.includes(cifra) ? 'EnOtroSitio' : 'NoEsta';
		})
		.join();

/** La prueba que más reparte lo que aún es posible: así la taquilla se abre siempre a tiempo. */
export function laQueMasDice(todas: number[][], posibles: number[][]): number[] {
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
