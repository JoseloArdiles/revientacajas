import { defineConfig } from '@playwright/test';

// Pruebas de humo de la app de escritorio real (spike S9, plan 7.6). No usan los navegadores de
// Playwright: cada prueba arranca `Revientacajas.exe` con el puerto de depuración de WebView2 abierto
// y Playwright se conecta a esa ventana por CDP (ver `test/escritorio/app.ts`).
//
// Antes hay que compilar la app con la feature de las pruebas (la de publicación no abre el
// puerto). Desde la raíz del repositorio:
//
//   cargo xtask wasm
//   npm run build --prefix app
//   app\node_modules\.bin\tauri build --no-bundle --features depuracion-remota,datos-uso,actualizaciones -c escritorio\tauri.sin-web.conf.json
//
// `tauri build` le cambia el nombre a `escritorio.exe`: queda `target/release/Revientacajas.exe`. Ojo: el
// juego de terminal (`cargo build --release` en la raíz) se llama igual y lo pisa.
//
// Y luego, desde `app/`: `npm run e2e:escritorio` (o con `-- --repeat-each=5`, como la CI).

const enCI = !!process.env.CI;

export default defineConfig({
	testDir: 'test/escritorio',
	// Una sola app a la vez: comparten la carpeta de datos de WebView2 y el taller ya usa varios
	// núcleos para compilar.
	workers: 1,
	fullyParallel: false,
	forbidOnly: enCI,
	// Sin reintentos: el criterio de S9 es pasar 5 veces seguidas, no «a la segunda».
	retries: 0,
	timeout: 90_000,
	expect: { timeout: 15_000 },
	reporter: enCI ? [['list'], ['github']] : 'list',
	outputDir: 'test-results/escritorio'
});
