// Las mismas simulaciones de teclado de `test/e2e/editor.spec.ts`, pero dentro de WebView2, el
// navegador de la app de escritorio (spike S4).
//
// Playwright no sabe abrir WebView2, pero sí conectarse a él por el protocolo de DevTools si la
// app se arranca con el puerto de depuración abierto. Solo en desarrollo: la app publicada nunca
// abre ese puerto (criterio de S9). Pasos, en PowerShell, desde la raíz del repositorio:
//
//   $env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9223"
//   app\node_modules\.bin\tauri dev
//
// y, con la ventana abierta, en otra terminal:
//
//   node app/scripts/probar-webview2.mjs
//
// Como en los demás navegadores, esto no sustituye a la prueba con el teclado físico.

import { chromium } from '@playwright/test';

const PUERTO = 9223;
const BASE = 'http://localhost:5173';

let navegador;
for (let intento = 0; intento < 60 && !navegador; intento++) {
	try {
		navegador = await chromium.connectOverCDP(`http://localhost:${PUERTO}`);
	} catch {
		await new Promise((r) => setTimeout(r, 1000));
	}
}
if (!navegador) {
	console.error(`No hay ningún WebView2 escuchando en el puerto ${PUERTO}. Mira los pasos arriba.`);
	process.exit(1);
}

const contexto = navegador.contexts()[0];
const pagina = contexto.pages()[0];
const resultados = [];
const anotar = (nombre, bien, detalle = '') => {
	resultados.push(bien);
	console.log(`${bien ? 'BIEN ' : 'FALLO'}  ${nombre}${detalle ? `: ${detalle}` : ''}`);
};
const banco = () => pagina.evaluate(() => window.bancoS4);
const esperar = (ms) => pagina.waitForTimeout(ms);
const vaciar = async () => {
	await pagina.keyboard.press('Control+a');
	await pagina.keyboard.press('Delete');
};

console.log(`Navegador: ${await pagina.evaluate(() => navigator.userAgent)}\n`);
await pagina.goto(`${BASE}/dev/editor`);
const libre = pagina.locator('[data-editor="libre"] .cm-content');
await libre.waitFor({ timeout: 60_000 });
await libre.focus();

// AltGr: keydown con Ctrl + Alt y después el carácter.
const altgr = ['{', '}', '[', ']', '|', '\\', '#', '~', '@'];
for (const [i, c] of altgr.entries()) {
	if (i > 0) await pagina.keyboard.insertText(' ');
	await pagina.keyboard.down('Control');
	await pagina.keyboard.down('Alt');
	await pagina.keyboard.press(c);
	await pagina.keyboard.up('Alt');
	await pagina.keyboard.up('Control');
	await pagina.keyboard.insertText(c);
}
await esperar(300);
let estado = await banco();
anotar('AltGr', estado.textoLibre === '{ } [ ] | \\ # ~ @', JSON.stringify(estado.textoLibre));
const detenidos = estado.registro.filter(
	(r) => r.evento === 'keydown' && altgr.includes(r.key) && r.detenido
);
anotar('Ningún keydown con AltGr detenido', detenidos.length === 0);

// Teclas muertas al estilo de Windows.
await vaciar();
const muertas = [
	['BracketLeft', 'â'],
	['BracketLeft', 'à'],
	['Quote', 'é'],
	['Quote', 'ü'],
	['BracketLeft', '^'],
	['BracketLeft', '`'],
	['Quote', '´'],
	['Quote', '¨']
];
for (const [code, resultado] of muertas) {
	await pagina.evaluate((code) => {
		const d = document.activeElement;
		const o = { key: 'Dead', code, bubbles: true, cancelable: true };
		d.dispatchEvent(new KeyboardEvent('keydown', o));
		d.dispatchEvent(new KeyboardEvent('keyup', o));
	}, code);
	await pagina.keyboard.insertText(resultado);
}
await esperar(300);
estado = await banco();
anotar('Teclas muertas (Windows)', estado.textoLibre === 'âàéü^`´¨', JSON.stringify(estado.textoLibre));

// Composición real (como un IME o las teclas muertas de macOS).
await vaciar();
const cdp = await contexto.newCDPSession(pagina);
for (const [provisional, final] of [
	['´', 'é'],
	['¨', 'ü'],
	['^', '^'],
	['~', 'ñ']
]) {
	await cdp.send('Input.imeSetComposition', { text: provisional, selectionStart: 1, selectionEnd: 1 });
	await cdp.send('Input.insertText', { text: final });
}
await esperar(300);
estado = await banco();
anotar('Composición', estado.textoLibre === 'éü^ñ', JSON.stringify(estado.textoLibre));

// Diagnóstico en la línea con tildes.
const subrayado = (
	await pagina.locator('[data-editor="zona"] .cm-lintRange-error').allTextContents()
).join('');
anotar('Subrayado sobre `monedass`', subrayado === 'monedass', JSON.stringify(subrayado));

// Escape y Tab, pasados 2,5 s.
await vaciar();
await libre.focus();
await pagina.keyboard.press('Escape');
await esperar(2500);
await pagina.keyboard.press('Tab');
const salio = await libre.evaluate((e) => !e.contains(document.activeElement));
anotar('Escape y Tab salen del editor', salio);

// Control: con los atajos originales de CodeMirror, AltGr + º (\) queda detenido.
await pagina.goto(`${BASE}/dev/editor?atajos=originales`);
await pagina.locator('[data-editor="libre"] .cm-content').focus();
await pagina.keyboard.down('Control');
await pagina.keyboard.down('Alt');
await pagina.keyboard.press('\\');
await pagina.keyboard.up('Alt');
await pagina.keyboard.up('Control');
await esperar(300);
estado = await banco();
anotar(
	'Control: los atajos originales detienen AltGr + º',
	estado.registro.some((r) => r.evento === 'keydown' && r.key === '\\' && r.detenido)
);

await pagina.goto(`${BASE}/`);
await navegador.close();
process.exit(resultados.every(Boolean) ? 0 : 1);
