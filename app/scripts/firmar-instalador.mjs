// Firma el instalador de Windows y prepara lo que el juego lee para actualizarse solo (plan 6.11.3).
//
// Deja al lado del instalador:
//   - `latest.json`: qué versión es, dónde está y su firma. Es lo que mira «Buscar actualizaciones».
//   - `<instalador>.sha256`: la huella, para quien quiera comprobar a mano lo que ha descargado.
//
// La clave privada llega en TAURI_SIGNING_PRIVATE_KEY, y su contraseña en
// TAURI_SIGNING_PRIVATE_KEY_PASSWORD: las lee el programa que firma, no este. La firma lleva dentro el
// número de versión: el juego rechaza una versión vieja que se anuncie como nueva.
//
// Uso, desde app/:
//   node scripts/firmar-instalador.mjs <instalador.exe> <versión> <carpeta de la descarga> [notas.md]
// Por ejemplo, con `https://github.com/JoseloArdiles/revientacajas/releases/download/v0.2.0` de carpeta.

import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const TAURI = path.join(AQUI, '../node_modules/@tauri-apps/cli/tauri.js');
const CONFIGURACION = path.join(AQUI, '../../escritorio/tauri.conf.json');

/** La clave pública que lleva dentro el juego. */
const clavePublicaDelJuego = () =>
	JSON.parse(readFileSync(CONFIGURACION, 'utf8')).plugins.updater.pubkey;

/**
 * De qué clave es una firma, o qué clave es una clave pública: el número que las empareja. Son el mismo
 * formato (minisign): un comentario y una línea con 2 bytes del algoritmo, 8 del número y el resto.
 *
 * @param {string} enBase64
 */
function numeroDeClave(enBase64) {
	const linea = Buffer.from(enBase64, 'base64').toString('utf8').split('\n')[1] ?? '';
	return Buffer.from(linea, 'base64').subarray(2, 10).toString('hex');
}

/**
 * @param {{
 *   instalador: string,
 *   version: string,
 *   carpeta: string,
 *   notas?: string,
 *   clavePublica: string
 * }} datos
 */
export function firmarInstalador({ instalador, version, carpeta, notas = '', clavePublica }) {
	if (!clavePublica) {
		throw new Error(
			'Falta la clave pública (`plugins.updater.pubkey`) en escritorio/tauri.conf.json. Cómo se crea: ' +
				'escritorio/ACTUALIZACIONES.md'
		);
	}
	execFileSync(process.execPath, [TAURI, 'signer', 'sign', '--app-version', version, instalador], {
		stdio: ['ignore', 'ignore', 'inherit']
	});
	const firma = readFileSync(`${instalador}.sig`, 'utf8').trim();
	// Ya va dentro de `latest.json`.
	rmSync(`${instalador}.sig`);
	// Con otra clave, el juego rechazaría la actualización, y no habría forma de avisar a quien ya lo tiene.
	if (numeroDeClave(firma) !== numeroDeClave(clavePublica)) {
		throw new Error('La clave privada no es la pareja de la clave pública que lleva el juego');
	}

	const nombre = path.basename(instalador);
	const avisos = {
		version,
		notes: notas,
		pub_date: new Date().toISOString(),
		platforms: {
			'windows-x86_64': { signature: firma, url: `${carpeta}/${encodeURIComponent(nombre)}` }
		}
	};
	const huella = createHash('sha256').update(readFileSync(instalador)).digest('hex');
	const latest = path.join(path.dirname(instalador), 'latest.json');
	writeFileSync(latest, `${JSON.stringify(avisos, null, 2)}\n`);
	writeFileSync(`${instalador}.sha256`, `${huella}  ${nombre}\n`);
	return { latest, huella };
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
	const [instalador, version, carpeta, notas] = process.argv.slice(2);
	if (!instalador || !version || !carpeta) {
		console.error(
			'Uso: node scripts/firmar-instalador.mjs <instalador.exe> <versión> <carpeta de la descarga> [notas.md]'
		);
		process.exit(2);
	}
	try {
		const { huella } = firmarInstalador({
			instalador: path.resolve(instalador),
			version,
			carpeta,
			notas: notas ? readFileSync(notas, 'utf8') : '',
			clavePublica: clavePublicaDelJuego()
		});
		console.log(`Firmado ${path.basename(instalador)}\nSHA-256: ${huella}`);
	} catch (e) {
		console.error(`No se ha podido preparar la versión: ${e instanceof Error ? e.message : e}`);
		process.exit(1);
	}
}
