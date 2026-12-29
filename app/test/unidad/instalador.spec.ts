// La descarga de la versión de escritorio (ES06, plan 4.10.4): con sus dos datos se ofrece; si falta algo, no.
import { expect, test } from '@playwright/test';
import { descargaDe, HUELLA, INSTALADOR } from '../../src/lib/instalador/instalador.ts';

const URL_BUENA =
	'https://github.com/JoseloArdiles/revientacajas/releases/download/v0.2.0/Revientacajas_0.2.0_x64-setup.exe';
const HUELLA_BUENA = 'AB12'.repeat(16);

test('de la dirección salen el nombre, la página de la versión y la orden que compara la huella', () => {
	expect(descargaDe(URL_BUENA, HUELLA_BUENA)).toEqual({
		url: URL_BUENA,
		archivo: 'Revientacajas_0.2.0_x64-setup.exe',
		version: 'https://github.com/JoseloArdiles/revientacajas/releases/tag/v0.2.0',
		huella: 'ab12'.repeat(16),
		orden: `(Get-FileHash "$HOME\\Downloads\\Revientacajas_0.2.0_x64-setup.exe").Hash -eq "${'ab12'.repeat(16)}"`
	});
});

test('sin instalador, sin huella o con uno de los dos mal escrito no se ofrece nada', () => {
	for (const [url, huella] of [
		['', ''],
		[URL_BUENA, ''],
		['', HUELLA_BUENA],
		[URL_BUENA, HUELLA_BUENA.slice(1)],
		[URL_BUENA, `${HUELLA_BUENA.slice(1)}g`],
		// La última versión cambia de archivo, y su huella no sería esta.
		['https://github.com/JoseloArdiles/revientacajas/releases/latest', HUELLA_BUENA],
		['https://otra.example/releases/download/v0.2.0/Revientacajas_0.2.0_x64-setup.exe', HUELLA_BUENA]
	] as const) {
		expect(descargaDe(url, huella), `${url} ${huella}`).toBeUndefined();
	}
});

test('las dos constantes están vacías o bien rellenas, nunca a medias', () => {
	const vacias = INSTALADOR === '' && HUELLA === '';
	expect(vacias || descargaDe() !== undefined).toBe(true);
});
