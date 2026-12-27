// Los personajes fuera de su busto (plan 5.6.2 y 5.12): lo que pesan sus dibujos y cuándo cambian.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { conGuantes, type PasoDeEscena } from '../../src/lib/escena/escena.ts';

const leer = (ruta: string) => readFileSync(new URL(`../../${ruta}`, import.meta.url), 'utf8');
const KB = 1024;

for (const [recurso, archivos, tope] of [
	['ART-P01, el Jefe de cuerpo entero', ['personajes/ElJefeEntero', 'personajes/CabezaDelJefe'], 14 * KB],
	['ART-P03, el carrito del Tuerto', ['personajes/Carrito'], 16 * KB],
	['ART-P04, las posturas del Escribano', ['personajes/Escribano', 'personajes/CabezaDelEscribano'], 10 * KB],
	['ART-A04, la pantalla de carga', ['interfaz/Cargando'], 3 * KB],
	['ART-U18, el fileteado', ['interfaz/Fileteado'], 6 * KB]
] as const) {
	test(`${recurso}: cabe en su peso`, () => {
		const fuente = archivos.map((a) => leer(`src/lib/${a}.svelte`)).join('');
		expect(fuente.length).toBeLessThanOrEqual(tope);
		// Son de adorno: quien no los ve no tiene que oírlos.
		expect(leer(`src/lib/${archivos[0]}.svelte`)).toContain('aria-hidden="true"');
	});
}

test('una acotación cambia al personaje desde ese paso, no antes', () => {
	const paso = (tipo: string, texto: string) => ({ bloque: { tipo, texto } }) as PasoDeEscena;
	const pasos = [
		paso('Dialogo', 'Buenas noches.'),
		paso('Acotacion', 'Se quita los guantes.'),
		paso('Dialogo', 'Siéntate.')
	];
	expect(pasos.map((_, i) => conGuantes(pasos, i))).toEqual([true, false, false]);
	// El guion lo dice con esas palabras: si se cambiaran, el dibujo no se enteraría.
	expect(leer('../contenido/distritos/banco-central/escenas/la_camara.md')).toMatch(/\bse quita los guantes\b/i);
});
