// Criterio de S9: la compilación de publicación NO abre el puerto de depuración de WebView2.
//
// Arranca el ejecutable con las dos formas de pedir el puerto puestas a propósito:
//   - REVIENTACAJAS_PUERTO_CDP, la nuestra (solo existe en depuración o con `depuracion-remota`);
//   - WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=N, la de WebView2, que vale
//     para cualquier programa que use WebView2 si nadie la quita.
// Y comprueba, con la ventana ya cargada, tres cosas:
//   1. nadie responde al protocolo de DevTools en esos dos puertos;
//   2. ningún proceso de WebView2 de la app lleva `--remote-debugging-port` en su línea de órdenes;
//   3. ni la app ni sus procesos de WebView2 escuchan en ningún puerto TCP.
//
// Con `--debe-abrir` hace lo contrario: es el control con el ejecutable de las pruebas, para
// saber que estas comprobaciones sí detectan un puerto abierto (si no, «no lo veo» no valdría).
//
// Uso, desde app/:  node scripts/comprobar-puerto-publicacion.mjs ..\target\escritorio\Revientacajas.exe [--debe-abrir]

import { execFileSync, spawn } from 'node:child_process';
import { createServer } from 'node:net';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ejecutable = process.argv[2] && path.resolve(process.argv[2]);
const debeAbrir = process.argv.includes('--debe-abrir');
if (!ejecutable) {
	console.error('Uso: node scripts/comprobar-puerto-publicacion.mjs <Revientacajas.exe> [--debe-abrir]');
	process.exit(2);
}
const raiz = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const esperar = (ms) => new Promise((r) => setTimeout(r, ms));

function puertoLibre() {
	return new Promise((resolver, fallar) => {
		const s = createServer();
		s.on('error', fallar);
		s.listen(0, '127.0.0.1', () => {
			const { port } = s.address();
			s.close(() => resolver(port));
		});
	});
}

function powershell(orden) {
	const texto = execFileSync('powershell', ['-NoProfile', '-Command', orden], {
		encoding: 'utf8',
		maxBuffer: 64 * 1024 * 1024
	}).trim();
	if (!texto) return [];
	const datos = JSON.parse(texto);
	return Array.isArray(datos) ? datos : [datos];
}

/** La app y todos sus descendientes (los procesos de WebView2 cuelgan de ella). */
function arbolDe(pid) {
	const todos = powershell(
		'Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,Name,CommandLine | ConvertTo-Json -Compress'
	);
	const arbol = todos.filter((p) => p.ProcessId === pid);
	for (let i = 0; i < arbol.length; i++) {
		for (const hijo of todos) {
			if (hijo.ParentProcessId === arbol[i].ProcessId && !arbol.includes(hijo)) arbol.push(hijo);
		}
	}
	return arbol;
}

async function responde(puerto) {
	try {
		const r = await fetch(`http://127.0.0.1:${puerto}/json/version`, {
			signal: AbortSignal.timeout(2000)
		});
		return r.ok;
	} catch {
		return false;
	}
}

const puertoNuestro = await puertoLibre();
const puertoWebView2 = await puertoLibre();
const entorno = {
	...process.env,
	REVIENTACAJAS_PUERTO_CDP: String(puertoNuestro),
	WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${puertoWebView2}`
};
// En el control, solo la nuestra: la de WebView2 manda sobre los argumentos que pone la app (los
// sustituye enteros), y entonces el puerto abierto sería el suyo y no el nuestro.
if (debeAbrir) delete entorno.WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS;
const app = spawn(ejecutable, [], { cwd: raiz, env: entorno, stdio: 'ignore' });
let codigo = 1;
try {
	// Esperar a que WebView2 esté de verdad en marcha: un proceso de dibujo (`renderer`) de la app.
	let arbol = [];
	for (let i = 0; i < 60; i++) {
		if (app.exitCode !== null) throw new Error(`La app terminó al arrancar (código ${app.exitCode})`);
		arbol = arbolDe(app.pid);
		if (arbol.some((p) => /msedgewebview2/i.test(p.Name) && /--type=renderer/.test(p.CommandLine ?? '')))
			break;
		await esperar(500);
	}
	if (!arbol.some((p) => /msedgewebview2/i.test(p.Name))) {
		throw new Error('WebView2 no ha arrancado: no se puede comprobar nada');
	}
	// Un margen para que la página cargue (el puerto se abre al crear el navegador, antes).
	await esperar(3000);
	arbol = arbolDe(app.pid);

	const pids = arbol.map((p) => p.ProcessId).join(',');
	const escuchando = powershell(
		`Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue | Where-Object { @(${pids}) -contains $_.OwningProcess } | Select-Object LocalAddress,LocalPort,OwningProcess | ConvertTo-Json -Compress`
	);
	const conDepuracion = arbol.filter((p) => /remote-debugging/.test(p.CommandLine ?? ''));
	const resultados = {
		[`CDP en ${puertoNuestro} (REVIENTACAJAS_PUERTO_CDP)`]: await responde(puertoNuestro),
		[`CDP en ${puertoWebView2} (WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS)`]: await responde(puertoWebView2),
		'Procesos con --remote-debugging-port': conDepuracion.length > 0,
		'Puertos TCP escuchando': escuchando.length > 0
	};

	console.log(`Ejecutable: ${ejecutable}`);
	console.log(`Procesos de la app: ${arbol.length} (${arbol.filter((p) => /msedgewebview2/i.test(p.Name)).length} de WebView2)`);
	for (const [que, abierto] of Object.entries(resultados)) {
		console.log(`  ${abierto ? 'ABIERTO' : 'cerrado'}  ${que}`);
	}
	for (const e of escuchando) console.log(`    escucha ${e.LocalAddress}:${e.LocalPort} (pid ${e.OwningProcess})`);

	if (debeAbrir) {
		// El control: con la feature de pruebas, nuestro puerto tiene que verse por las tres vías.
		const visto =
			resultados[`CDP en ${puertoNuestro} (REVIENTACAJAS_PUERTO_CDP)`] &&
			resultados['Procesos con --remote-debugging-port'] &&
			resultados['Puertos TCP escuchando'];
		console.log(visto ? 'BIEN: el control detecta el puerto abierto.' : 'FALLO: el control no ve el puerto.');
		codigo = visto ? 0 : 1;
	} else {
		const algunoAbierto = Object.values(resultados).some(Boolean);
		console.log(algunoAbierto ? 'FALLO: la compilación abre un puerto.' : 'BIEN: ningún puerto abierto.');
		codigo = algunoAbierto ? 1 : 0;
	}
} catch (e) {
	console.error(String(e));
	codigo = 1;
} finally {
	try {
		execFileSync('taskkill', ['/PID', String(app.pid), '/T', '/F'], { stdio: 'ignore' });
	} catch {
		// Ya había terminado.
	}
}
process.exit(codigo);
