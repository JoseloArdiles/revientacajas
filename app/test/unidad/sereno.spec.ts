// La ronda del sereno (P08.17) sin pantalla: sus palabras, que los tiempos sean los del núcleo y que sus dos insignias se
// consigan. Jugarla de verdad está en `e2e/sereno.spec.ts`.
import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { importar_partida, initSync, Motor } from '../../src/lib/nucleo/generado/nucleo.js';
import type { Evento, Resultado } from '../../src/lib/nucleo/motor.ts';
import {
	comparar,
	conQueTiempo,
	deCuantoACuanto,
	duracion,
	enOrden,
	laMarca,
	porCuanto,
	RUEDAS,
	type MarcaContrarreloj,
	type Tiempo
} from '../../src/routes/(juego)/contrarreloj/farol.ts';
import { partidaParaElSereno } from '../e2e/llaves-pulidas.ts';

const contenido = (ruta: string) => readFileSync(new URL(`../../static/contenido/${ruta}`, import.meta.url), 'utf8');
/** Un minuto cualquiera, de día. */
const AHORA = 29_700_000;
const EMPEZAR = { tipo: 'EmpezarRonda', asunto: { tipo: 'Contrarreloj' } } as const;
const SUYAS = ['la_ronda_del_sereno', 'sereno_de_oficio'];

test.beforeAll(() => {
	initSync({ module: readFileSync(new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url)) });
});

/** El juego con las dos primeras paradas y las insignias cargadas. */
function motorCon(guardada: string): Motor {
	const texto = contenido('indice.json');
	const indice = JSON.parse(texto) as {
		coleccion: string;
		distritos: { parada: number | 'banco'; archivos?: { ruta: string }[] }[];
	};
	const motor = new Motor(texto, guardada, 1n);
	motor.cargar_coleccion(contenido(indice.coleccion));
	const suyos = indice.distritos.filter((d) => d.parada === 0 || d.parada === 1);
	for (const { ruta } of suyos.flatMap((d) => d.archivos ?? [])) motor.cargar_distrito(contenido(ruta));
	return motor;
}
const conAjustes = (como: Parameters<typeof partidaParaElSereno>[0]) =>
	motorCon(importar_partida(partidaParaElSereno(como), null).partida);

const ruedasDe = ({ vista }: Resultado) => {
	const cerradura = vista.en_juego?.cerradura;
	if (cerradura?.tipo !== 'Ruedas') throw new Error('No hay ninguna ronda en juego');
	return cerradura;
};

/** Contesta bien las diez. En las primeras `tarde`, con el farol ya apagado. */
function jugar(motor: Motor, tarde = 0) {
	let va = motor.despachar(EMPEZAR, AHORA);
	const eventos: Evento[] = [];
	for (let i = 0; i < RUEDAS; i++) {
		const { reto, tiempo_ms } = ruedasDe(va);
		// La respuesta buena la dice una copia de la partida que se rinde.
		const copia = motorCon(motor.exportar());
		const dicho = copia.despachar({ tipo: 'NoLoSe', reto: reto!.id }, AHORA).eventos;
		copia.free();
		const explicada = dicho.find((e) => e.tipo === 'ExplicacionLista');
		const respuesta = explicada!.explicacion.soluciones[0]!.respuesta;
		const tardado = i < tarde ? tiempo_ms! + 1 : 20_000;
		va = motor.despachar({ tipo: 'Responder', reto: reto!.id, respuesta, tiempo_ms: tardado }, AHORA);
		eventos.push(...va.eventos);
	}
	const ganadas = eventos.flatMap((e) => (e.tipo === 'InsigniaConseguida' ? [e.logro] : []));
	return { ganadas, resumen: ruedasDe(va).resumen, marcas: va.vista.hoy.contrarreloj?.marcas };
}

test('cuánto dura una rueda, con palabras y sin prometer de más', () => {
	expect(duracion(30_000)).toBe('30 segundos');
	expect(duracion(60_000)).toBe('1 minuto');
	expect(duracion(61_999)).toBe('1 minuto y 1 segundo');
	expect(duracion(67_500)).toBe('1 minuto y 7 segundos');
	expect(duracion(252_000)).toBe('4 minutos y 12 segundos');
	expect(duracion(0)).toBe('0 segundos');
	expect(deCuantoACuanto('justo')).toBe('de 30 segundos a 45 segundos');
	expect(deCuantoACuanto('triple')).toBe('de 1 minuto y 30 segundos a 2 minutos y 15 segundos');
	expect(porCuanto('vez_y_media')).toBe('×1,5');
});

test('la marca se compara con la que había con el mismo tiempo', () => {
	const marca = (tiempo: Tiempo, aciertos: number, tardado_ms: number): MarcaContrarreloj => ({ tiempo, aciertos, tardado_ms });
	const deAntes = marca('justo', 8, 200_000);
	expect(laMarca(deAntes)).toBe('8 de 10, en 3 minutos y 20 segundos');
	expect(comparar({ tiempo: 'doble' }, marca('doble', 9, 252_000))).toBe(
		'Es tu primera marca con el tiempo ×2: 9 de 10, en 4 minutos y 12 segundos.'
	);
	expect(comparar({ tiempo: 'justo', deAntes }, deAntes)).toBe(
		'Tu marca con el tiempo ×1 sigue siendo 8 de 10, en 3 minutos y 20 segundos.'
	);
	expect(comparar({ tiempo: 'justo', deAntes, tardado_ms: 230_000 }, deAntes)).toMatch(/^Has tardado 3 minutos y 50 segundos\. Tu marca /);
	expect(comparar({ tiempo: 'justo', deAntes }, marca('justo', 9, 260_000))).toMatch(
		/^Marca nueva con el tiempo ×1: 9 de 10, .+\. La de antes: 8 de 10, /
	);
	// Rendirse en todas no deja ninguna marca que enseñar.
	expect(enOrden([marca('triple', 9, 1), marca('doble', 0, 0), marca('justo', 7, 1)]).map((m) => m.tiempo)).toEqual(['justo', 'triple']);
});

for (const tiempo of ['justo', 'vez_y_media', 'doble', 'triple'] as const) {
	test(`con el tiempo ${porCuanto(tiempo)}, las ruedas duran lo que dice la pantalla`, () => {
		const motor = conAjustes({ tiempo });
		let va = motor.despachar(EMPEZAR, AHORA);
		for (let i = 0; i < RUEDAS; i++) {
			const { reto, tiempo_ms } = ruedasDe(va);
			expect(conQueTiempo(reto!.cuerpo.tipo, tiempo_ms!), reto!.cuerpo.tipo).toBe(tiempo);
			va = motor.despachar({ tipo: 'NoLoSe', reto: reto!.id }, AHORA);
		}
		// Rendirse en todas también termina la ronda, y no quita nada.
		expect(ruedasDe(va).resumen).toMatchObject({ aciertos: 0, cobro: { bolsa: 0 }, oficio: 0 });
		motor.free();
	});
}

test('de serie está apagada: ni se puede empezar ni se habla de sus insignias', () => {
	const motor = conAjustes({ encendida: false });
	expect(motor.vista().hoy.contrarreloj ?? null).toBeNull();
	expect(() => motor.despachar(EMPEZAR, AHORA)).toThrow();
	const ids = () => motor.estuche().map((i) => i.id);
	expect(ids()).not.toEqual(expect.arrayContaining([SUYAS[0]]));
	expect(ids()).not.toEqual(expect.arrayContaining([SUYAS[1]]));
	const { ajustes } = motor.vista();
	motor.despachar({ tipo: 'CambiarAjustesDeJuego', ajustes: { ...ajustes, contrarreloj: true } }, AHORA);
	expect(ids()).toEqual(expect.arrayContaining(SUYAS));
	motor.free();
});

test('sus dos insignias se consiguen: una por terminarla y la otra con 9 de 10 en el tiempo ×1', () => {
	const redonda = conAjustes({ tiempo: 'justo' });
	const una = jugar(redonda, 1);
	expect(una.resumen).toMatchObject({ aciertos: 9 });
	expect(una.ganadas.sort()).toEqual(SUYAS);
	expect(una.marcas).toEqual([expect.objectContaining({ tiempo: 'justo', aciertos: 9 })]);
	redonda.free();

	// Con más tiempo, o con dos ruedas fuera de tiempo, solo la de terminarla.
	for (const [como, tarde] of [['vez_y_media', 0], ['justo', 2]] as const) {
		const motor = conAjustes({ tiempo: como });
		const otra = jugar(motor, tarde);
		expect(otra.ganadas).toEqual([SUYAS[0]]);
		expect(otra.resumen).toMatchObject({ aciertos: RUEDAS - tarde });
		motor.free();
	}
});
