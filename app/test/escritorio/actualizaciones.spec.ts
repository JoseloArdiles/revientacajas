// Buscar una versión nueva, descargarla e instalarla al cerrar (plan 6.11.3,
// `escritorio/src/actualizaciones.rs`), con todo de verdad menos GitHub y el instalador: aquí la versión
// la sirve la prueba y el «instalador» es un programa que solo apunta con qué opciones lo han abierto.
//
// Las claves son de usar y tirar: se crean para la prueba y se borran con su carpeta. Lo firma el mismo
// guion que al publicar, así que también se prueba él.

import { execFileSync } from 'node:child_process';
import {
	copyFileSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync
} from 'node:fs';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { firmarInstalador } from '../../scripts/firmar-instalador.mjs';
import { expect, invocar, pedir, RAIZ, test as base } from './app.ts';

const TAURI = path.join(RAIZ, 'app/node_modules/@tauri-apps/cli/tauri.js');

type Clave = { privada: string; publica: string };
type Version = { instalador: string; latest: string };
type Tienda = {
	/** La dirección donde el juego mira si hay una versión nueva. */
	direccion: string;
	/** La clave que lleva el juego, y otra que no es la suya. */
	clave: Clave;
	otraClave: Clave;
	/** Prepara una versión firmada, como al publicar. */
	preparar: (version: string, clave: Clave) => Version;
	/** Lo que se sirve: nada, si es `undefined`. */
	publicada?: Version;
};

const test = base.extend<object, { tienda: Tienda }>({
	tienda: [
		async ({}, usar) => {
			const taller = mkdtempSync(path.join(tmpdir(), 'revientacajas-tienda-'));
			const crearClave = (nombre: string): Clave => {
				const archivo = path.join(taller, nombre);
				execFileSync(process.execPath, [TAURI, 'signer', 'generate', '--ci', '-w', archivo], {
					stdio: 'ignore'
				});
				const leer = (ruta: string) => readFileSync(ruta, 'utf8').trim();
				return { privada: leer(archivo), publica: leer(`${archivo}.pub`) };
			};

			const programa = path.join(taller, 'instalador.exe');
			writeFileSync(
				path.join(taller, 'instalador.rs'),
				`#![windows_subsystem = "windows"]
				fn main() {
					let opciones: Vec<String> = std::env::args().skip(1).collect();
					let apuntes = std::env::var("REVIENTACAJAS_DATOS").unwrap() + "/instalado.txt";
					std::fs::write(apuntes, opciones.join(" ")).unwrap();
				}`
			);
			execFileSync('rustc', ['-o', programa, path.join(taller, 'instalador.rs')], { cwd: RAIZ });

			const servidor = createServer((peticion, respuesta) => {
				const { publicada } = tienda;
				const archivo =
					publicada && (peticion.url === '/latest.json' ? publicada.latest : publicada.instalador);
				if (!archivo) return void respuesta.writeHead(404).end();
				respuesta.end(readFileSync(archivo));
			});
			await new Promise<void>((listo) => servidor.listen(0, '127.0.0.1', listo));
			const direccion = `http://127.0.0.1:${(servidor.address() as AddressInfo).port}`;

			let cuantas = 0;
			const tienda: Tienda = {
				direccion,
				clave: crearClave('del-juego'),
				otraClave: crearClave('otra'),
				preparar(version, clave) {
					const carpeta = path.join(taller, `version-${cuantas++}`);
					mkdirSync(carpeta);
					const instalador = path.join(carpeta, `Revientacajas_${version}_x64-setup.exe`);
					copyFileSync(programa, instalador);
					process.env.TAURI_SIGNING_PRIVATE_KEY = clave.privada;
					process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD = '';
					const { latest } = firmarInstalador({
						instalador,
						version,
						carpeta: direccion,
						notas: 'Tres cajas nuevas.',
						clavePublica: clave.publica
					});
					return { instalador, latest };
				}
			};
			await usar(tienda);
			servidor.close();
			rmSync(taller, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
		},
		{ scope: 'worker' }
	],
	entorno: async ({ tienda }, usar) => {
		tienda.publicada = undefined;
		await usar({
			REVIENTACAJAS_ACTUALIZACIONES: JSON.stringify({
				endpoints: [`${tienda.direccion}/latest.json`],
				pubkey: tienda.clave.publica,
				requireSignedVersion: true,
				// Solo aquí, que es este mismo equipo: la dirección de verdad es `https`.
				dangerousInsecureTransportProtocol: true
			})
		});
	}
});

/** Lo que apunta el «instalador» cuando lo abren. */
const apuntes = (carpeta: string) => path.join(carpeta, 'instalado.txt');

test('la versión nueva se instala al cerrar el juego, y no lo vuelve a abrir', async ({
	app,
	tienda
}) => {
	tienda.publicada = tienda.preparar('99.0.0', tienda.clave);
	expect(await pedir(app.pagina, 'buscar_actualizacion')).toEqual({
		version: '99.0.0',
		notas: 'Tres cajas nuevas.'
	});
	expect(await invocar(app.pagina, 'instalar_al_cerrar', {})).toBe('bien');

	// Mientras se juega, no pasa nada.
	expect(app.proceso.exitCode).toBeNull();
	expect(existsSync(apuntes(app.carpeta))).toBe(false);

	await app.cerrarConLaX();
	await expect.poll(() => existsSync(apuntes(app.carpeta))).toBe(true);
	// Antes de instalar, la ventana ya había apuntado su sitio.
	expect(existsSync(path.join(app.carpeta, 'del-equipo', 'ventana.json'))).toBe(true);
	// `/P`: solo una barra de progreso, sin preguntas. `/R` volvería a abrir el juego.
	const opciones = readFileSync(apuntes(app.carpeta), 'utf8').split(' ');
	expect(opciones).toEqual(['/P', '/UPDATE']);
});

test('lo que no ha firmado quien publica el juego no se instala', async ({ app, tienda }) => {
	const intentar = async (publicada: Version) => {
		tienda.publicada = publicada;
		expect(await pedir(app.pagina, 'buscar_actualizacion')).toMatchObject({ version: '99.0.0' });
		return invocar(app.pagina, 'instalar_al_cerrar', {});
	};
	const noSePuede = /No se ha podido descargar la actualización\. Seguirás con la versión \d/;

	// Lo ha firmado otra persona.
	expect(await intentar(tienda.preparar('99.0.0', tienda.otraClave))).toMatch(noSePuede);

	// El instalador no es el que se firmó.
	const cambiado = tienda.preparar('99.0.0', tienda.clave);
	writeFileSync(cambiado.instalador, 'MZ, pero de otro sitio');
	expect(await intentar(cambiado)).toMatch(noSePuede);

	// Es uno de verdad, pero de una versión vieja que se anuncia como nueva.
	const vieja = tienda.preparar('0.0.0', tienda.clave);
	const anuncio = JSON.parse(readFileSync(vieja.latest, 'utf8'));
	writeFileSync(vieja.latest, JSON.stringify({ ...anuncio, version: '99.0.0' }));
	expect(await intentar(vieja)).toMatch(noSePuede);

	await app.cerrarConLaX();
	// Un momento por si acaso: el «instalador» tarda mucho menos en apuntarlo.
	await new Promise((r) => setTimeout(r, 1500));
	expect(existsSync(apuntes(app.carpeta))).toBe(false);
});

test('sin versión nueva o sin conexión, se sigue jugando', async ({ app, tienda }) => {
	expect(await invocar(app.pagina, 'instalar_al_cerrar', {})).toMatch(/Primero hay que buscar/);
	// No hay nada publicado.
	expect(await invocar(app.pagina, 'buscar_actualizacion', {})).toMatch(/No se ha podido mirar/);
	// Lo publicado es más viejo que esto.
	tienda.publicada = tienda.preparar('0.0.0', tienda.clave);
	expect(await pedir(app.pagina, 'buscar_actualizacion')).toBeNull();
	// La interfaz no llega a las órdenes del complemento, que instalan sin esperar a cerrar.
	expect(await invocar(app.pagina, 'plugin:updater|check', {})).toMatch(/not allowed/);
});
