// ¿Cabe el juego de escritorio en su presupuesto? (plan 6.11.3 y 7.6.9)
//
// El programa lleva la web dentro, con su arte y su audio, que tienen presupuesto aparte: se descuentan.
//
// Uso, desde app/:  node scripts/medir-programa.mjs <Revientacajas.exe> [<instalador.exe>]

import { existsSync, readdirSync, statSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const MB = 1024 * 1024;
const WEB = path.join(path.dirname(fileURLToPath(import.meta.url)), '../build');

const [programa, instalador] = process.argv.slice(2);
if (!programa) {
	console.error('Uso: node scripts/medir-programa.mjs <Revientacajas.exe> [<instalador.exe>]');
	process.exit(2);
}

const pesa = (carpeta) =>
	existsSync(carpeta)
		? readdirSync(carpeta, { recursive: true, withFileTypes: true })
				.filter((e) => e.isFile())
				.reduce((suma, e) => suma + statSync(path.join(e.parentPath, e.name)).size, 0)
		: 0;

const recursos = pesa(path.join(WEB, 'arte')) + pesa(path.join(WEB, 'audio'));
const medidas = [
	['Programa, sin arte ni audio', statSync(programa).size - recursos, 25],
	['Arte y audio', recursos, 32]
];
if (instalador) medidas.push(['Instalador', statSync(instalador).size, 60]);

for (const [que, bytes, tope] of medidas) {
	const cabe = bytes <= tope * MB;
	console.log(`- ${que}: ${(bytes / MB).toFixed(1)} MB de ${tope}${cabe ? '' : ' (NO CABE)'}`);
	if (!cabe) process.exitCode = 1;
}
