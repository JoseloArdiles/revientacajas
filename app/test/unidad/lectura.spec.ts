// Las cuentas de los ajustes de lectura: letra a letra, avance solo, términos en inglés, fichas sin número y zoom (plan 3.12).
import { expect, test } from '@playwright/test';
import { sinNumero } from '../../src/lib/cerradura/articulos.ts';
import { espera, momentos } from '../../src/lib/escena/letras.ts';
import { enIngles } from '../../src/lib/texto/ingles.ts';
import { bloques, enLinea } from '../../src/lib/texto/marcas.ts';
import { otroNivel, queZoom } from '../../src/lib/zoom.ts';

test('letra a letra: van en orden, con un respiro en la puntuación, y pausado tarda más', () => {
	const frase = '«Llegas tarde, Gato. Son 1.100.»';
	const rapido = momentos(frase, 'rapido');
	expect(rapido).toHaveLength(frase.length);
	expect(rapido.every((m, i) => i === 0 || m > rapido[i - 1]!)).toBe(true);
	const paso = (i: number) => Math.round((rapido[i]! - rapido[i - 1]!) * 0.06);
	// El respiro está en el espacio de detrás del signo: corto en la coma y largo en el punto.
	expect(paso(frase.indexOf(',') + 1)).toBe(5);
	expect(paso(frase.indexOf('. Son') + 1)).toBe(10);
	// En «1.100» no se para.
	expect(paso(frase.indexOf('100'))).toBe(1);
	expect(momentos(frase, 'pausado').at(-1)!).toBeGreaterThan(rapido.at(-1)! * 2);
	expect(momentos('', 'rapido')).toEqual([]);
});

test('la espera del avance solo depende de lo que hay que leer y de lo que ya se ha leído', () => {
	expect(espera(10, 0)).toBe(2500);
	expect(espera(200, 0)).toBe(11_000);
	// Si ha salido letra a letra, se ha ido leyendo; aun así queda un momento.
	expect(espera(200, 4000)).toBe(7000);
	expect(espera(200, 60_000)).toBe(1500);
});

test('el término en inglés va una vez por texto, y no donde ya está escrito', () => {
	const originales: Record<string, string> = { prestar: 'borrow', copy: 'Copy', mover: 'move', vuelta: 'iteration' };
	const con = (texto: string, largo = false) => [
		...enIngles(largo ? bloques(texto) : enLinea(texto), texto, (id) => originales[id]).values()
	];
	expect(con('Se puede [[prestar]] una vez, y [[prestar|prestarlo]] otra.')).toEqual(['borrow']);
	expect(con('Los números son [[copy|`Copy`]].')).toEqual([]);
	expect(con('La palabra `move` no es [[mover]].')).toEqual([]);
	// «remove» no es «move».
	expect(con('`remove` no es [[mover]].')).toEqual(['move']);
	expect(con('Esto no es un [[inventado]].')).toEqual([]);
	expect(con('- **[[prestar]]**\n- [[vuelta]]\n\nY otra [[vuelta]].', true)).toEqual(['borrow', 'iteration']);
});

test('sin el número de artículo, la ficha dice lo mismo', () => {
	expect(sinNumero('Artículo E0046: sin el examen completo no hay insignia.')).toBe('Sin el examen completo no hay insignia.');
	expect(sinNumero('Artículo E0382: `botin` ya se entregó.')).toBe('`botin` ya se entregó.');
	expect(sinNumero('Norma `unused_mut`: sobra el permiso.')).toBe('Norma `unused_mut`: sobra el permiso.');
	expect(sinNumero('Este error no lleva número de artículo.')).toBe('Este error no lleva número de artículo.');
});

test('el zoom de la ventana: qué teclas son y a dónde llevan', () => {
	const con = (key: string, mas = {}) => queZoom({ key, ctrlKey: true, altKey: false, metaKey: false, ...mas });
	expect([con('+'), con('='), con('-'), con('0')]).toEqual([1, 1, -1, 0]);
	expect([con('n'), con('+', { ctrlKey: false }), con('+', { altKey: true })]).toEqual([undefined, undefined, undefined]);
	expect(otroNivel(1, 1)).toBe(1.1);
	expect(otroNivel(1, -1)).toBe(0.9);
	expect(otroNivel(2, 1)).toBe(2);
	expect(otroNivel(0.8, -1)).toBe(0.8);
	expect(otroNivel(1.75, 0)).toBe(1);
});
