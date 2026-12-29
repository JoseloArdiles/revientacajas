// La cola de los avisos breves (`lib/interfaz/cola-avisos.ts`, plan 4.12.4). La hora la ponen las pruebas.
import { expect, test } from '@playwright/test';
import {
	avanzar,
	duracion,
	MAXIMO,
	parar,
	poner,
	proximo,
	quitar,
	seguir,
	VACIA,
	type Cola,
	type NuevoAviso
} from '../../src/lib/interfaz/cola-avisos.ts';

/** Dos palabras: dura 6200 ms. */
const breve = (titulo: string): NuevoAviso => ({ tipo: 'exito', titulo: `Aviso ${titulo}` });
const conAccion = (titulo: string): NuevoAviso => ({
	...breve(titulo),
	accion: { texto: 'Ver', hacer: () => {} }
});
const ponerVarios = (avisos: NuevoAviso[], ahora = 0) =>
	avisos.reduce<Cola>((cola, aviso) => poner(cola, aviso, ahora), VACIA);
const vistos = (cola: Cola) => cola.visibles.map(({ aviso }) => aviso.titulo.replace('Aviso ', ''));

test('un aviso dura 6 segundos, y uno más por cada diez palabras', () => {
	expect(duracion(breve('uno'))).toBe(6200);
	expect(duracion({ ...breve('uno'), texto: 'con ocho palabras más se llega a diez' })).toBe(7000);
	expect(duracion(breve('uno'), 'larga')).toBe(12_400);
	expect(duracion(breve('uno'), 'hasta-cerrar')).toBeNull();
	expect(duracion(conAccion('uno'))).toBeNull();
});

test('se ven tres como mucho, y el cuarto sale cuando se va uno', () => {
	let cola = ponerVarios(['a', 'b', 'c', 'd'].map(breve));
	expect(MAXIMO).toBe(3);
	expect(vistos(cola)).toEqual(['a', 'b', 'c']);
	expect(cola.esperan).toHaveLength(1);

	cola = quitar(cola, cola.visibles[1]!.aviso.id, 1000);
	expect(vistos(cola)).toEqual(['a', 'c', 'd']);
	// El que esperaba empieza su tiempo al salir, no al llegar.
	expect(cola.visibles.map(({ queda }) => queda)).toEqual([5200, 5200, 6200]);
});

test('cada uno se va a su hora', () => {
	let cola = poner(VACIA, breve('a'), 100);
	expect(proximo(cola)).toBe(6200);
	cola = poner(cola, breve('b'), 3100);
	expect(proximo(cola)).toBe(3200);

	expect(vistos(avanzar(cola, 6299))).toEqual(['a', 'b']);
	cola = avanzar(cola, 6300);
	expect(vistos(cola)).toEqual(['b']);
	expect(proximo(cola)).toBe(3000);
	cola = avanzar(cola, 9300);
	expect(vistos(cola)).toEqual([]);
	expect(proximo(cola)).toBeUndefined();
});

test('con el puntero o el foco dentro, el tiempo no corre', () => {
	let cola = parar(poner(VACIA, breve('a'), 0), 2000);
	expect(proximo(cola)).toBeUndefined();
	cola = avanzar(cola, 60_000);
	expect(vistos(cola)).toEqual(['a']);

	cola = seguir(cola, 60_000);
	expect(proximo(cola)).toBe(4200);
	expect(vistos(avanzar(cola, 64_200))).toEqual([]);
});

test('al cerrar el último con la cola parada, el siguiente vuelve a correr', () => {
	let cola = parar(poner(VACIA, breve('a'), 0), 1000);
	cola = quitar(cola, cola.visibles[0]!.aviso.id, 2000);
	expect(cola.parada).toBe(false);
	expect(proximo(poner(cola, breve('b'), 3000))).toBe(6200);
});

test('los que tienen un botón no se van solos', () => {
	const cola = avanzar(ponerVarios([conAccion('a'), breve('b')]), 3_600_000);
	expect(vistos(cola)).toEqual(['a']);
	expect(proximo(cola)).toBeUndefined();
});

test('si ninguno se va a ir solo, el más antiguo deja su sitio y queda en los recientes', () => {
	const cola = ponerVarios(['a', 'b', 'c', 'd'].map(conAccion));
	expect(vistos(cola)).toEqual(['b', 'c', 'd']);
	expect(cola.esperan).toHaveLength(0);
	expect(cola.recientes.map(({ titulo }) => titulo)).toEqual([
		'Aviso d',
		'Aviso c',
		'Aviso b',
		'Aviso a'
	]);
});

test('el mismo aviso dos veces no se repite: vuelve a empezar su tiempo', () => {
	const cola = poner(poner(VACIA, breve('a'), 0), breve('a'), 5000);
	expect(vistos(cola)).toEqual(['a']);
	expect(proximo(cola)).toBe(6200);
	expect(cola.recientes).toHaveLength(1);

	const llena = ponerVarios(['a', 'b', 'c', 'd', 'd'].map(breve));
	expect(llena.esperan).toHaveLength(1);
});

test('los recientes no crecen sin fin, y la cola de antes no cambia', () => {
	const muchos = ponerVarios(Array.from({ length: 50 }, (_, i) => conAccion(String(i))));
	expect(muchos.recientes).toHaveLength(30);
	expect(muchos.recientes[0]?.titulo).toBe('Aviso 49');
	expect(VACIA.visibles).toEqual([]);
	expect(VACIA.recientes).toEqual([]);
});
