// Compartir datos de uso en un navegador de verdad (criterio A17): qué peticiones salen, cuándo y con qué.
import { expect, test, type Page, type Route } from '@playwright/test';
import type { Lote } from '../../src/lib/nucleo/generado/hechos.d.ts';
import type * as Partida from '../../src/lib/partidas/partida.ts';

declare const partidas: typeof Partida;
declare global {
	interface Window {
		abierta: Partida.PartidaAbierta;
	}
}

/** Con mayúsculas y un espacio: así no puede pasar por el id de nada. */
const MARCA = 'ZZ marca única';
const WORKER = process.env.DATOS_WORKER;

interface Peticion {
	ruta: string;
	cuerpo: string;
}

/** Hace de servidor o le pasa la petición al de verdad. Con `cortada`, no hay conexión. */
class Servidor {
	readonly peticiones: Peticion[] = [];
	readonly codigos: number[] = [];
	cortada = false;

	constructor(pagina: Page) {
		void pagina.route('**/datos/**', (ruta) => this.atender(ruta));
	}

	async atender(ruta: Route) {
		const peticion = ruta.request();
		const { pathname } = new URL(peticion.url());
		if (this.cortada) return ruta.abort('internetdisconnected');
		const cuerpo = peticion.postData() ?? '';
		this.peticiones.push({ ruta: `${peticion.method()} ${pathname}`, cuerpo });
		if (WORKER) {
			// El servidor solo admite la dirección del juego: vale la que pone el navegador.
			const origin = (await peticion.headerValue('origin')) ?? '';
			const headers = { 'content-type': 'application/json', origin };
			const respuesta = await fetch(WORKER + pathname, { method: 'POST', headers, body: cuerpo });
			this.codigos.push(respuesta.status);
			return ruta.fulfill({ status: respuesta.status, json: await respuesta.json() });
		}
		const { hechos, sesiones } = JSON.parse(cuerpo) as { hechos?: object[]; sesiones?: string[] };
		return hechos
			? ruta.fulfill({ status: 202, json: { recibidos: hechos.length } })
			: ruta.fulfill({ status: 200, json: { borradas: sesiones!.length } });
	}

	get lotes(): Lote[] {
		const suyas = this.peticiones.filter((p) => p.ruta === 'POST /datos/v1/lotes');
		return suyas.map((p) => JSON.parse(p.cuerpo) as Lote);
	}
}

async function abrir(pagina: Page) {
	const servidor = new Servidor(pagina);
	await pagina.goto('/dev/partidas');
	await pagina.waitForFunction(() => 'partidas' in window);
	return servidor;
}

/** Una partida nueva, con la marca en el alias, en `window.abierta`. */
const nueva = (pagina: Page) =>
	pagina.evaluate(async (alias) => {
		window.abierta = await partidas.nuevaPartida();
		const { perfil } = window.abierta.motor.vista();
		await window.abierta.jugar({ tipo: 'CambiarPerfil', perfil: { ...perfil, alias } });
		return window.abierta.motor.id;
	}, MARCA);

const compartir = (pagina: Page, conLaEdad = true) =>
	pagina.evaluate((edad) => window.abierta.datosDeUso!.compartir(edad), conLaEdad);

test('antes de aceptar no sale nada, y después solo hechos', async ({ page }) => {
	const servidor = await abrir(page);
	await nueva(page);
	expect(await page.evaluate(() => window.abierta.datosDeUso!.estado)).toMatchObject({
		comparte: false,
		preguntar: true,
		prueba: false
	});
	expect(await compartir(page, false)).toBe(false);
	await page.evaluate(() => window.abierta.datosDeUso!.alIrse());
	expect(servidor.peticiones).toEqual([]);

	expect(await compartir(page)).toBe(true);
	await page.evaluate(async (marca) => {
		const { diario } = window.abierta;
		diario.apuntar({ que: 'error', error: 'P28-5', pantalla: 'P14' });
		diario.rechazada({ tipo: 'Dejar' }, 0, new Error(marca));
		await window.abierta.cerrar();
	}, MARCA);
	await expect.poll(() => servidor.lotes.length).toBe(1);
	expect(servidor.lotes[0]!.hechos.map((h) => h.tipo)).toEqual(['inicio', 'error']);
	expect(servidor.peticiones.map((p) => p.ruta)).toEqual(['POST /datos/v1/lotes']);
	expect(JSON.stringify(servidor.peticiones)).not.toMatch(/ZZ|marca/);
	if (WORKER) await expect.poll(() => servidor.codigos).toEqual([202]);
});

test('sin conexión espera en el equipo, y sale al volver a abrir la partida', async ({ page }) => {
	const servidor = await abrir(page);
	const id = await nueva(page);
	await compartir(page);
	servidor.cortada = true;
	await page.evaluate(() => window.abierta.cerrar());
	await page.reload();
	await page.waitForFunction(() => 'partidas' in window);

	servidor.cortada = false;
	await page.evaluate(async (id) => {
		window.abierta = await partidas.abrirPartida(id);
	}, id);
	await expect.poll(() => servidor.lotes.length).toBe(1);
	expect(servidor.lotes[0]!.hechos).toMatchObject([{ tipo: 'inicio', ausencia: 'primera' }]);
});

test('lo enviado se ve y se borra', async ({ page }) => {
	const servidor = await abrir(page);
	await nueva(page);
	await compartir(page);
	// La página se va: es el último momento para enviar.
	await page.evaluate(() => {
		Object.defineProperty(document, 'visibilityState', { value: 'hidden' });
		document.dispatchEvent(new Event('visibilitychange'));
	});
	const enviado = () => page.evaluate(() => window.abierta.datosDeUso!.enviado());
	await expect.poll(async () => (await enviado()).length).toBe(1);
	const [sesion] = await enviado();
	expect(sesion).toMatchObject({ prueba: false, estado: 'enviada' });
	expect(sesion!.lotes).toEqual([servidor.peticiones[0]!.cuerpo]);

	expect(await page.evaluate(() => window.abierta.datosDeUso!.borrarEnviado())).toBe(1);
	expect(servidor.peticiones[1]!.ruta).toBe('POST /datos/v1/borrar');
	expect(servidor.peticiones[1]!.cuerpo).toContain(sesion!.sesion);
	expect(await enviado()).toMatchObject([{ estado: 'borrada' }]);

	await page.evaluate(() => window.abierta.datosDeUso!.apagar());
	expect(await page.evaluate(() => window.abierta.datosDeUso!.estado.comparte)).toBe(false);
	if (WORKER) expect(servidor.codigos).toEqual([202, 200]);
});
