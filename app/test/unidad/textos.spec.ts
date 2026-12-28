// Los textos que cambian con números y nombres (`lib/textos.ts`): plurales, listas y rangos.
import { expect, test } from '@playwright/test';
import * as textos from '../../src/lib/textos.ts';

test('los plurales y los números, en español', () => {
	expect(textos.ruedas(1)).toBe('1 rueda');
	expect(textos.ruedas(2)).toBe('2 ruedas');
	expect(textos.monedas(0)).toBe('0 monedas');
	expect(textos.monedas(12_500)).toBe('12.500 monedas');
	expect(textos.monedas(1_000_000)).toBe('1.000.000 de monedas');
	expect(textos.numero(3150)).toBe('3150');
	expect(textos.intentos(1)).toBe('1 intento');
	expect(textos.insignias(12)).toBe('12 insignias');
	expect(textos.llaves(34)).toBe('34 llaves');
});

test('las barras del juego, con las palabras del plan', () => {
	expect(textos.rueda(4, 5)).toBe('Rueda 4 de 5');
	expect(textos.ruedasAlineadas(2, 5)).toBe('Ruedas alineadas: 2 de 5');
	expect(textos.ruedaEnEspera(3, 5)).toBe('La rueda 3 vuelve después de la rueda 5');
	expect(textos.alarmas(1)).toBe('Alarmas: 1 de 3');
	expect(textos.pestillosRetirados(4)).toBe('4 de 15 pestillos retirados');
	expect(textos.pestilloRetirado(5)).toBe('Pestillo 5 retirado');
	expect(textos.pestilloRetirado(5, true)).toBe('Pestillo 5 retirado, con todas sus llaves pulidas');
	expect(textos.sello(12)).toBe('Sello 12 de 40');
	expect([1, 2, 3].map(textos.pista)).toEqual(['Estetoscopio', 'Rayos X', 'Chuleta']);
});

test('el golpe del día siguiente sale a la hora elegida en Ajustes', () => {
	expect(textos.elDeManana()).toBe('El de mañana estará a partir de las 4:00.');
	expect(textos.elDeManana(0)).toBe('El de mañana estará a partir de las 0:00.');
	expect(textos.elDeManana(1)).toBe('El de mañana estará a partir de la 1:00.');
});

test('en el Archivo, cada sala cuenta sus cajas', () => {
	type Caja = Parameters<typeof textos.nombreDeCaja>[0];
	const sala = (nombre: string, ...accesos: Caja['acceso'][]) =>
		accesos.map(
			(acceso, i) => ({ sala: nombre, acceso, contador: { numero: i + 1, total: accesos.length } }) as Caja
		);
	const empezada = [
		...sala('p06a', 'Abierta', 'Disponible', 'Bloqueada', 'Bloqueada'),
		...sala('p06b', 'Bloqueada', 'Bloqueada')
	];
	expect(textos.avanceDeSala('p06a', empezada)).toBe('Ventanillas de consulta: caja 2 de 4');
	expect(textos.avanceDeSala('p06b', empezada)).toBe('Sala de recortes: sin empezar');
	expect(textos.avanceDeSala('p06a', sala('p06a', 'AMedias', 'Bloqueada'))).toBe(
		'Ventanillas de consulta: caja 1 de 2'
	);
	expect(textos.avanceDeSala('p06a', sala('p06a', 'Abierta', 'Abierta'))).toBe(
		'Ventanillas de consulta: terminada'
	);
});

test('el Banco Central no tiene cajas ni número: tiene las fases del golpe del siglo', () => {
	const contador = { numero: 2, total: 6 };
	expect(textos.cualCaja({ parada: 'banco', clase: 'Sala', contador })).toBe('Fase 2 de 6');
	expect(textos.cualCaja({ parada: 'banco', clase: 'Distrito', contador: null })).toBe('Fase');
	expect(textos.cualCaja({ parada: 5, clase: 'CajaFuerte', contador })).toBe('Caja fuerte 2 de 6');
	expect([textos.cuantasCajas('banco', 6), textos.cuantasCajas('banco', 1)]).toEqual(['6 fases', '1 fase']);
	expect([textos.cuantasCajas(5, 4), textos.cuantasCajas(undefined, 1)]).toEqual(['4 cajas', '1 caja']);
	expect(([0, 5, 'banco'] as const).map(textos.detalleDeParada)).toEqual(['Prólogo', 'Parada 5', 'El golpe del siglo']);
	expect(textos.comoSeAbreElBanco(3)).toBe('Se abre cuando la puerta no tenga ningún pestillo: te quedan 3');
	expect(textos.comoSeAbreElBanco(1)).toBe('Se abre cuando la puerta no tenga ningún pestillo: te queda 1');
});

test('las frases se juntan con su punto, sin repetir y sin las que faltan', () => {
	expect(textos.frases('Caja abierta', null, 'Botín: 68 monedas')).toBe(
		'Caja abierta. Botín: 68 monedas.'
	);
	expect(textos.frases('Casi.', undefined, 'Casi.', '')).toBe('Casi.');
	expect(textos.frases('Reme: «Para un momento.»', '¿Seguimos?')).toBe(
		'Reme: «Para un momento.» ¿Seguimos?'
	);
	expect(textos.frases()).toBe('');
});

test('las insignias, una o varias', () => {
	expect(textos.insigniasConseguidas([])).toBe('Insignia conseguida');
	expect(textos.insigniasConseguidas(['Esta vez sí'])).toBe('Insignia conseguida: Esta vez sí');
	expect(textos.insigniasConseguidas(['Primer clac', 'Manos limpias', 'Ojo de tasador'])).toBe(
		'Insignias conseguidas: Primer clac, Manos limpias y Ojo de tasador'
	);
});

test('un texto del contenido se dice sin sus marcas', () => {
	expect(textos.sinMarcas('¿Qué `let` hace **falta** antes?')).toBe('¿Qué let hace falta antes?');
	expect(textos.sinMarcas('Al [[mover|entregar la llave]], [[ownership]].')).toBe(
		'Al entregar la llave, ownership.'
	);
	expect(textos.sinMarcas('Mira [el Libro](https://book.rustlang-es.org/).\nY *vuelve*.')).toBe(
		'Mira el Libro. Y vuelve.'
	);
	expect(textos.sinMarcas('Con [[cfg-test|`#[cfg(test)]`]], solo al probar')).toBe('Con #[cfg(test)], solo al probar');
	expect(textos.sinMarcas('2 * 3 * 4 no es una marca')).toBe('2 * 3 * 4 no es una marca');
});

test('los 12 rangos, con el trato de cada persona', () => {
	const de = (trato: 'neutro' | 'femenino' | 'masculino') =>
		Array.from({ length: 12 }, (_, i) => textos.rango(i + 1, trato));
	expect(de('neutro')).toEqual([
		'Billete de ida',
		'Carné de la banda',
		'Mano ligera',
		'Carterista profesional',
		'Aprendiz de cerrajería',
		'Ganzúa fina',
		'Oído de estetoscopio',
		'Guante blanco',
		'Pulso de relojería',
		'Oficial de cerrajería',
		'Leyenda del hampa',
		'Llave maestra de Herrumbre'
	]);
	expect(de('femenino')[7]).toBe('Ladrona de guante blanco');
	expect(de('masculino')[11]).toBe('Maestro cerrajero de Herrumbre');
	expect(textos.rangoClasico(1, 'masculino')).toBe('Ratero de barrio');
	expect(textos.rangoClasico(4)).toBe('Leyenda del hampa');
	expect(textos.rangoCompleto({ rango: 11, estrellas: 0 })).toBe('Leyenda del hampa');
	expect(textos.rangoCompleto({ rango: 12, estrellas: 1 })).toBe('Llave maestra de Herrumbre, con 1 estrella de oficio');
	expect(textos.rangoCompleto({ rango: 12, estrellas: 3 }, 'masculino')).toBe(
		'Maestro cerrajero de Herrumbre, con 3 estrellas de oficio'
	);
});

test('lo que falta para el siguiente rango y, después del último, para la siguiente estrella', () => {
	const falta = (puntos: number, rango: number, hasta: number | null, estrellas = 0) =>
		textos.loQueFalta({ puntos, rango, desde: 0, hasta, estrellas });
	expect(falta(3150, 6, 4000)).toBe('Faltan 850 para Oído de estetoscopio');
	expect(falta(149, 1, 150)).toBe('Falta 1 para Carné de la banda');
	expect(falta(13_000, 11, null)).toBe('El último rango se gana al abrir el Banco Central');
	expect(falta(20_000, 12, 21_000)).toBe('Faltan 1000 para la primera estrella');
	expect(falta(24_000, 12, 27_000, 2)).toBe('Faltan 3000 para la siguiente estrella');
});
