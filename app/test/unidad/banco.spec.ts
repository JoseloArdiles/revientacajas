// El final del juego, visto desde la interfaz: las seis fases del Banco Central, la cámara y las noches libres.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { initSync, Motor, type VistaPartida } from '../../src/lib/nucleo/generado/nucleo.js';
import { paraEstaNoche } from '../../src/lib/plano/noches.ts';
import { dondeSeguir, finalSuperado } from '../../src/lib/rutas.ts';
import * as textos from '../../src/lib/textos.ts';
import { abrir, BANCO, BARRIO, INDICE } from './banco-de-ejemplo.ts';

test.beforeAll(() => {
	const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);
	initSync({ module: readFileSync(wasm) });
});

function empezado() {
	const motor = new Motor(JSON.stringify(INDICE), undefined, 7n);
	motor.cargar_distrito(JSON.stringify(BARRIO));
	motor.cargar_distrito(JSON.stringify(BANCO));
	motor.despachar({ tipo: 'Entrar' }, 1000);
	return motor;
}
const banco = (motor: Motor) => motor.vista().paradas.find((p) => p.parada === 'banco')!;

test('las fases se abren en orden: con la quinta, la cámara, y con la sexta, el final', () => {
	const motor = empezado();
	expect(banco(motor).estado).toBe('bloqueada');
	const faltan = textos.sinRetirar(motor.vista());
	expect(faltan.map((p) => p.nombre)).toEqual(['Barrio de los Casilleros']);

	abrir(motor, '01-barrio/unica', 1010);
	expect(textos.sinRetirar(motor.vista())).toEqual([]);
	expect(dondeSeguir(motor.vista())).toEqual({ ruta: '/distrito/banco', lugar: 'Banco Central de Herrumbre' });

	const pasa = [1, 2, 3, 4, 5, 6].map((n) => {
		const tipos = abrir(motor, `PF${n}`, 1020 + n).map((e) => e.tipo);
		return tipos.filter((t) => ['CajaAbierta', 'CamaraAbierta', 'CajaDistritoAbierta', 'FinalSuperado'].includes(t));
	});
	expect(pasa.slice(0, 4)).toEqual([['CajaAbierta'], ['CajaAbierta'], ['CajaAbierta'], ['CajaAbierta']]);
	expect(pasa[4]).toEqual(['CajaAbierta', 'CamaraAbierta']);
	expect(pasa[5]).toEqual(['CajaDistritoAbierta', 'FinalSuperado']);
	expect(banco(motor).estado).toBe('terminada');
	motor.free();
});

test('cada escena sale en su momento', () => {
	const motor = empezado();
	const ver = (escena: string) =>
		motor.despachar({ tipo: 'RegistrarExploracion', exploracion: { tipo: 'Escena', escena } }, 1100);
	abrir(motor, '01-barrio/unica', 1010);
	expect(banco(motor).escena_pendiente).toBe('alllegar');
	ver('alllegar');
	for (const n of [1, 2, 3, 4]) abrir(motor, `PF${n}`, 1020);
	expect(banco(motor).escena_pendiente).toBeNull();
	abrir(motor, 'PF5', 1030);
	expect(banco(motor).escena_pendiente).toBe('giro');
	ver('giro');
	expect(banco(motor).escena_pendiente).toBeNull();
	abrir(motor, 'PF6', 1040);
	expect(banco(motor).escena_pendiente).toBe('epilogo');
	motor.free();
});

test('en el Banco no hay cajas, hay fases', () => {
	const motor = empezado();
	const cajas = motor.vista().cajas;
	const fases = cajas.filter((c) => c.parada === 'banco');
	expect(textos.nombreDeCaja(fases[1]!)).toBe('Fase 2 de 6: Las pistas');
	expect(textos.nombreDeCaja(fases[5]!)).toBe('Fase 6 de 6: El gran golpe');
	expect(textos.nombreDeCaja(cajas[0]!)).toBe('Caja del distrito 1 de 1: La única');

	abrir(motor, '01-barrio/unica', 1010);
	abrir(motor, 'PF1', 1020);
	expect(dondeSeguir(motor.vista())).toEqual({
		ruta: '/distrito/banco/caja/PF2/rueda/1',
		lugar: 'Banco Central de Herrumbre, fase 2 de 6'
	});
	motor.free();
});

test('con el golpe del siglo hecho, las noches son libres', () => {
	const motor = empezado();
	abrir(motor, '01-barrio/unica', 1010);
	expect(finalSuperado(motor.vista())).toBe(false);
	for (const n of [1, 2, 3, 4, 5]) abrir(motor, `PF${n}`, 1020 + n);
	expect(finalSuperado(motor.vista())).toBe(false);
	abrir(motor, 'PF6', 1030);
	const vista = motor.vista();
	motor.free();
	expect(finalSuperado(vista)).toBe(true);
	expect(dondeSeguir(vista)).toBeUndefined();

	const titulos = (v: VistaPartida, enEscritorio = false) => paraEstaNoche(v, enEscritorio).map((e) => e.titulo);
	const noche = (cambios: Partial<VistaPartida['hoy']>): VistaPartida => ({ ...vista, hoy: { ...vista.hoy, ...cambios } });
	// Lo primero es repasar, y se dice cuántas llaves lo piden.
	const piden = noche({ llaves_por_repasar: 3, llaves_del_repaso: 3, minutos_del_repaso: 4, golpe_del_dia: 'disponible' });
	expect(paraEstaNoche(piden, false)[0]).toMatchObject({
		href: '/repaso',
		nota: '3 llaves piden repaso. Unos 4 minutos.'
	});
	expect(titulos(piden).slice(1)).toEqual(['Empezar el golpe del día', 'Practicar una llave', 'Repetir una caja']);
	// Si no lo pide ninguna, manda el golpe del día, y con él hecho, practicar.
	const nada = { llaves_por_repasar: 0, llaves_del_repaso: 0, minutos_del_repaso: 0 };
	expect(titulos(noche({ ...nada, golpe_del_dia: 'disponible' })).slice(0, 2)).toEqual([
		'Empezar el golpe del día',
		'Repasar ahora'
	]);
	expect(titulos(noche({ ...nada, golpe_del_dia: 'hecho' }), true)).toEqual([
		'Practicar una llave',
		'Repasar ahora',
		'Repetir una caja',
		'Taller'
	]);
	// La ronda del sereno, solo si está encendida y hay llaves pulidas para jugarla.
	const conRonda = (llaves_que_faltan: number) => titulos(noche({ contrarreloj: { llaves_que_faltan, marcas: [] } }));
	expect(conRonda(0)).toContain('La ronda del sereno');
	expect(conRonda(2)).not.toContain('La ronda del sereno');
	// Una caja que se dejó a medias sale en la lista, con su sitio.
	const aMedias = { ...piden, cajas: vista.cajas.map((c) => (c.id === 'PF2' ? { ...c, acceso: 'AMedias' as const } : c)) };
	expect(paraEstaNoche(aMedias, false)).toContainEqual({
		href: '/distrito/banco/caja/PF2/rueda/1',
		icono: 'candado',
		titulo: 'Cajas pendientes: 1',
		nota: 'Banco Central de Herrumbre, fase 2 de 6.'
	});
});
