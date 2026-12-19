// Rendimiento de la lámina (criterio de S3: «60 fps en un portátil modesto»). Solo en Chromium,
// que deja frenar la CPU con el protocolo de DevTools.
//
// Cómo se mide:
// 1. Se frena la CPU 4 veces (`Emulation.setCPUThrottlingRate`), que es la forma habitual de
//    simular un portátil modesto en un equipo de desarrollo.
// 2. Se recorre el guion con «Paso adelante». En cada paso se cuentan los fotogramas con
//    `requestAnimationFrame` durante 500 ms: la animación (320 ms) y un poco más.
// 3. Se calcula la media de fotogramas por segundo y el peor fotograma.
//
// Los resultados salen en la consola y en las anotaciones del informe de Playwright. La
// comprobación es mucho más suave que el criterio (más de 30 fps de media) porque `npm run e2e`
// lanza varias pruebas a la vez y las máquinas de la CI son compartidas: sirve para cazar un
// desastre, no para medir. La medida de verdad se toma sola:
//
//     npx playwright test test/e2e/lamina-rendimiento --project=chromium --workers=1
//
// y se apunta en el informe de S3.

import { expect, test } from '@playwright/test';

interface Medida {
	respuesta: number;
	fotogramas: number;
	ms: number;
	peor: number;
	lentos: number;
}

test('la animación de la lámina va a 60 fps con la CPU frenada 4 veces', async ({
	page,
	browserName
}, info) => {
	test.skip(browserName !== 'chromium', 'Frenar la CPU solo se puede en Chromium (CDP)');
	const cdp = await page.context().newCDPSession(page);
	await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });

	const resultados: string[] = [];
	for (const guion of ['G05-mover-string', 'G06-dos-pases-de-obra']) {
		await page.goto(`/dev/lamina?guion=${guion}`);
		const adelante = page.getByRole('button', { name: 'Paso adelante' });
		await expect(adelante).toBeVisible();
		const total = Number(
			(await page.locator('.contador').textContent())?.match(/de (\d+)/)?.[1] ?? 0
		);
		const medidas: Medida[] = [];
		for (let i = 1; i < total; i++) {
			// El clic y la medida empiezan en el mismo fotograma, dentro de la página.
			const medida = await page.evaluate(async () => {
				const boton = [...document.querySelectorAll('button')].find(
					(b) => b.textContent?.trim() === 'Paso adelante'
				);
				const tiempos: number[] = [];
				const inicio = await new Promise<number>((r) => requestAnimationFrame(r));
				boton?.click();
				await new Promise<void>((fin) => {
					const contar = (t: number) => {
						tiempos.push(t);
						if (t - inicio < 500) requestAnimationFrame(contar);
						else fin();
					};
					requestAnimationFrame(contar);
				});
				// El primer hueco es la respuesta al clic (Svelte pinta el paso nuevo); los demás, la
				// animación. Se miden por separado.
				const huecos = tiempos.map((t, j) => t - (j === 0 ? inicio : tiempos[j - 1]!));
				const animacion = huecos.slice(1);
				return {
					respuesta: huecos[0] ?? 0,
					fotogramas: animacion.length,
					ms: tiempos[tiempos.length - 1]! - tiempos[0]!,
					peor: Math.max(...animacion),
					lentos: animacion.filter((h) => h > 1000 / 50).length
				};
			});
			medidas.push(medida);
		}
		const fotogramas = medidas.reduce((s, m) => s + m.fotogramas, 0);
		const ms = medidas.reduce((s, m) => s + m.ms, 0);
		const fps = (fotogramas * 1000) / ms;
		const peor = Math.max(...medidas.map((m) => m.peor));
		const lentos = medidas.reduce((s, m) => s + m.lentos, 0);
		const respuesta = Math.max(...medidas.map((m) => m.respuesta));
		const linea = `${guion}: animación a ${fps.toFixed(1)} fps de media en ${medidas.length} pasos, peor fotograma ${peor.toFixed(1)} ms, ${lentos} de ${fotogramas} fotogramas por encima de 20 ms; respuesta al clic, ${respuesta.toFixed(0)} ms como mucho (CPU frenada 4×)`;
		resultados.push(linea);
		console.log(linea);
		info.annotations.push({ type: 'rendimiento', description: linea });
		expect(fps).toBeGreaterThan(30);
	}
	await cdp.send('Emulation.setCPUThrottlingRate', { rate: 1 });
	expect(resultados).toHaveLength(2);
});
