// El `Motor` de WASM desde JavaScript, sin navegador: lo que solo puede fallar en la frontera (la
// semilla de 64 bits, guardar y recuperar, cargar el contenido y los errores en español). Las reglas
// se prueban en Rust.
import { readdirSync, readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { comoEstaHecho, enGitHub } from '../../src/lib/nucleo/como-esta-hecho.ts';
import {
	type Exploracion,
	initSync,
	Motor,
	type Nivel,
	type Respuesta,
	type VistaCuerpo
} from '../../src/lib/nucleo/generado/nucleo.js';
import {
	initSync as iniciarLaminas,
	MotorLaminas
} from '../../src/lib/nucleo/generado/laminas.js';

const generado = new URL('../../src/lib/nucleo/generado/', import.meta.url);
// La mayor semilla posible: no cabe en un número normal de JavaScript, por eso es un `bigint`.
const SEMILLA = 2n ** 64n - 1n;

// Un índice como el que escribe `cargo xtask contenido`, solo con la taquilla del prólogo.
const indice = JSON.stringify({
	version: 1,
	distritos: [
		{ id: '00-estacion-del-norte', parada: 0, nombre: 'Estación del Norte', publicado: true }
	],
	cajas: [
		{
			id: '00-estacion-del-norte/taquilla',
			parada: 0,
			nombre: 'La taquilla de la estación',
			clase: 'Taquilla'
		}
	]
});
const caja = '00-estacion-del-norte/taquilla';

/** Lo que se mira aquí de un reto compilado. */
interface Reto {
	id: string;
	nivel: Nivel;
	conceptos: string[];
	cuerpo: object;
}

test.beforeAll(() => {
	initSync({ module: readFileSync(new URL('nucleo_bg.wasm', generado)) });
	iniciarLaminas({ module: readFileSync(new URL('laminas_bg.wasm', generado)) });
});

test('la taquilla se juega, se guarda y se recupera igual', () => {
	const motor = new Motor(indice, undefined, SEMILLA);
	motor.despachar({ tipo: 'EmpezarCaja', parada: 0, caja }, 600);
	const { eventos, guardar } = motor.despachar(
		{ tipo: 'ProbarCombinacion', caja, combinacion: '1 2 3' },
		600
	);
	expect(guardar).toBe(true);
	expect(eventos[0]).toMatchObject({
		tipo: 'CombinacionProbada',
		intento: { cifras: [1, 2, 3] },
		quedan: 5
	});

	const recuperado = new Motor(indice, motor.exportar(), 0n);
	expect(recuperado.vista()).toEqual(motor.vista());
	expect(recuperado.exportar()).toBe(motor.exportar());
});

// Las respuestas cruzan la frontera como objetos con `tipo`, y los índices son los de la vista.
test('se responde con lo que ofrece la vista, y lo que no encaja se dice en español', () => {
	const motor = new Motor(undefined, undefined, SEMILLA);
	const [ejemplo] = motor.vista().cajas;
	const { vista } = motor.despachar(
		{ tipo: 'EmpezarCaja', parada: ejemplo!.parada, caja: ejemplo!.id },
		600
	);
	const cerradura = vista.en_juego?.cerradura;
	const reto = cerradura?.tipo === 'Ruedas' ? cerradura.reto : undefined;
	expect(reto?.cuerpo).toMatchObject({ tipo: 'Compila', pide_linea: false });
	const { motivos } = reto!.cuerpo as Extract<VistaCuerpo, { tipo: 'Compila' }>;

	const responder = (respuesta: Respuesta) =>
		motor.despachar({ tipo: 'Responder', reto: reto!.id, respuesta, tiempo_ms: 0 }, 600);
	const antes = motor.exportar();
	expect(() => responder({ tipo: 'NoCompila', motivo: 9, linea: null })).toThrow(/respuesta/);
	expect(() => responder({ tipo: 'Huecos', valores: ['mut'] })).toThrow(/respuesta/);
	expect(motor.exportar()).toBe(antes);

	const motivo = motivos.findIndex((m) => m.startsWith('Hay dos pases de obra'));
	const { eventos } = responder({ tipo: 'NoCompila', motivo, linea: null });
	expect(eventos[0]).toMatchObject({
		tipo: 'ExplicacionLista',
		explicacion: { veredicto: 'Abierta', soluciones: [{ respuesta: { motivo } }] }
	});
});

test('una partida de una versión más nueva no se abre, y lo dice', () => {
	expect(() => new Motor(indice, '{"version":99}', 0n)).toThrow(
		'Esta partida es de una versión más nueva del juego. Actualiza el juego para abrirla.'
	);
});

// Lo que escribe `cargo xtask wasm` (y `cargo xtask contenido`) lo entiende el WASM.
test('el contenido del juego se carga distrito a distrito', () => {
	const contenido = new URL('../../static/contenido/', import.meta.url);
	const texto = (ruta: string) => readFileSync(new URL(ruta, contenido), 'utf8');
	const real = texto('indice.json');
	const motor = new Motor(real, undefined, SEMILLA);
	const laminas = new MotorLaminas();
	expect(() => laminas.guion('G05-mover-string', 480)).toThrow(
		'no está cargado el guion «G05-mover-string»'
	);

	// Cada motor coge del mismo archivo lo suyo.
	const { distritos } = JSON.parse(real) as { distritos: { archivos?: { ruta: string }[] }[] };
	for (const { ruta } of distritos.flatMap((d) => d.archivos ?? [])) {
		motor.cargar_distrito(texto(ruta));
		laminas.cargar_distrito(texto(ruta));
	}
	// Están todos los que hay escritos, de cualquier parada.
	const distritosEscritos = new URL('../../../contenido/distritos/', import.meta.url);
	const escritos = readdirSync(distritosEscritos, { recursive: true, encoding: 'utf8' })
		.map((ruta) => /guiones[\\/](.+)\.toml$/.exec(ruta)?.[1])
		.filter((nombre) => nombre !== undefined);
	expect(escritos.length).toBeGreaterThan(0);
	expect(laminas.guiones().toSorted()).toEqual(escritos.sort());
	expect(laminas.guion('G05-mover-string', 320).id).toBe('G05-mover-string');
	// Este motor no dice qué le pasa al archivo: para que pese menos, da por hecho que lo ha validado `xtask contenido`. Se
	// para, y la lámina dice que no se ha podido abrir.
	expect(() => laminas.cargar_distrito('{"laminas":{}}')).toThrow();
});

// El motor dice qué escena toca, la interfaz la enseña y avisa al terminarla o al saltarla.
test('una escena sale una vez, y luego se puede volver a ver', () => {
	const conArchivo = JSON.parse(indice) as { distritos: object[] };
	conArchivo.distritos = conArchivo.distritos.map((d) => ({ ...d, archivos: [{ ruta: 'norte' }] }));
	const motor = new Motor(JSON.stringify(conArchivo), undefined, SEMILLA);
	const estacion = () => motor.vista().paradas[0]!;
	expect(estacion()).toMatchObject({ escena_pendiente: null, escenas_vistas: [] });
	expect(motor.escena('llegada')).toBeUndefined();

	const saludo = { tipo: 'Dialogo', quien: 'Jefe', expresion: 'Serio', texto: 'Llegas tarde.' };
	const llegada = {
		id: 'llegada',
		titulo: 'Llegas tarde',
		cuando: { tipo: 'AlLlegar' },
		bloques: [saludo, { tipo: 'Detalle', pista: 1, texto: 'Ni ha mirado el número.' }]
	};
	const brindis = {
		id: 'brindis',
		titulo: 'La primera',
		cuando: { tipo: 'Tras', caja },
		bloques: [{ tipo: 'Acotacion', texto: 'Clac.' }]
	};
	const distrito = {
		version: 1,
		distrito: '00-estacion-del-norte',
		retos: [],
		malentendidos: [],
		escenas: [brindis, llegada],
		laminas: { guiones: [] }
	};
	motor.cargar_distrito(JSON.stringify(distrito));
	expect(estacion().escena_pendiente).toBe('llegada');
	expect(motor.escena('llegada')).toEqual(llegada);

	const explorar = (exploracion: Exploracion) =>
		motor.despachar({ tipo: 'RegistrarExploracion', exploracion }, 600);
	expect(() => explorar({ tipo: 'Escena', escena: 'brindis' })).toThrow('todavía no toca');
	expect(() => explorar({ tipo: 'Escena', escena: 'nada' })).toThrow('ninguna escena «nada»');
	expect(() => explorar({ tipo: 'PistaDelGiro', numero: 2 })).toThrow('a la vista');
	expect(explorar({ tipo: 'PistaDelGiro', numero: 1 }).guardar).toBe(true);
	expect(explorar({ tipo: 'Escena', escena: 'llegada' }).guardar).toBe(true);
	expect(estacion()).toMatchObject({ escena_pendiente: null, escenas_vistas: ['llegada'] });
	const otraVez = explorar({ tipo: 'Escena', escena: 'llegada' });
	expect(otraVez).toMatchObject({ eventos: [], guardar: false });
});

// La jugada va y viene entera: las piezas sin colocar son `null` en los dos sentidos.
test('un minijuego se abre y se resuelve', () => {
	const pases = [
		{ nombre: 'vistazo', sobre: 'plano', tipo: 'visita', largo: 2, fijo: 1 },
		{ nombre: 'cambio', sobre: 'plano', tipo: 'obra', largo: 2 }
	];
	const minijuego = {
		id: 'M2-prueba',
		titulo: 'El reparto',
		enunciado: 'Coloca los pases.',
		explicacion: 'La obra, a solas.',
		juego: { tipo: 'reparto', huecos: 4, duenos: ['plano'], pases }
	};
	const laminas = new MotorLaminas();
	laminas.cargar_distrito(JSON.stringify({ laminas: { guiones: [], minijuegos: [minijuego] } }));
	expect(laminas.minijuegos()).toEqual(['M2-prueba']);

	const ficha = laminas.minijuego('M2-prueba');
	expect(ficha.inicio).toEqual([1, null]);
	expect(ficha.tablero).toEqual({ tipo: 'reparto', huecos: 4, duenos: ['plano'] });
	expect(ficha.vista.piezas[1]).toMatchObject({ clase: 'obra', puesta: null, sitios: [1, 2, 3] });
	expect(ficha.vista.pega).toBe('Queda una pieza sin colocar.');

	const mal = laminas.jugar('M2-prueba', [1, 2]);
	expect(mal).toMatchObject({ resuelto: false, error: { codigo: 'E0502' } });
	const bien = laminas.jugar('M2-prueba', [1, 3]);
	expect(bien).toMatchObject({ resuelto: true, explicacion: 'La obra, a solas.' });
	expect(() => laminas.jugar('M2-prueba', [1, 9])).toThrow('ahí no cabe');
});

// Los distritos se descargan cuando hacen falta: el motor dice cuál, y con él la caja ya se puede jugar.
test('dice qué falta por descargar antes de una acción', () => {
	const contenido = new URL('../../static/contenido/', import.meta.url);
	const texto = (ruta: string) => readFileSync(new URL(ruta, contenido), 'utf8');
	const real = JSON.parse(texto('indice.json')) as {
		cajas: { id: string; parada: number; ranuras?: { variantes: string[] }[] }[];
		distritos: { parada: number; tras?: number[]; archivos: { ruta: string }[] }[];
	};
	const puerto = real.distritos.find((d) => d.parada === 5)!;
	const [archivo] = puerto.archivos;
	const reto = (JSON.parse(texto(archivo!.ruta)) as { retos: Reto[] }).retos.find(
		(r) => 'Compila' in r.cuerpo
	)!;
	// Su caja, con ese reto y nada más, es la primera de una parada abierta desde el principio.
	delete puerto.tras;
	const caja = real.cajas.find((c) => c.ranuras?.some((r) => r.variantes.includes(reto.id)))!;
	caja.ranuras = caja.ranuras!.filter((r) => r.variantes.includes(reto.id));
	caja.ranuras[0]!.variantes = [reto.id];
	real.cajas = [caja, ...real.cajas.filter((c) => c !== caja)];

	const motor = new Motor(JSON.stringify(real), undefined, SEMILLA);
	const empezar = { tipo: 'EmpezarCaja', parada: 5, caja: caja.id } as const;
	expect(motor.falta_para(empezar, 600)).toBe(archivo!.ruta);
	motor.cargar_distrito(texto(archivo!.ruta));
	expect(motor.falta_para(empezar, 600)).toBeUndefined();
	const { vista } = motor.despachar(empezar, 600);
	expect(vista.en_juego?.cerradura).toMatchObject({ tipo: 'Ruedas', reto: { id: reto.id } });
});

test('las insignias y los cosméticos llegan aparte, y cada pantalla pide lo suyo', () => {
	const contenido = new URL('../../static/contenido/', import.meta.url);
	const texto = (ruta: string) => readFileSync(new URL(ruta, contenido), 'utf8');
	const motor = new Motor(texto('indice.json'), undefined, SEMILLA);
	expect(motor.estuche()).toEqual([]);
	const ruta = motor.coleccion_por_cargar();
	expect(ruta).toMatch(/^coleccion\.\w+\.json$/);
	motor.cargar_coleccion(texto(ruta!));
	expect(motor.coleccion_por_cargar()).toBeUndefined();
	expect(() => motor.cargar_coleccion('{"version":1')).toThrow(/contenido/);

	motor.despachar({ tipo: 'Entrar' }, 600);
	expect(motor.estuche().length).toBeGreaterThan(100);
	const trastienda = motor.trastienda();
	expect(trastienda.monedas).toBe(motor.vista().monedas);
	const deSerie = trastienda.cosmeticos.filter((c) => c.cosmetico.de_serie);
	expect(deSerie.length).toBeGreaterThan(0);
	expect(deSerie.every((c) => c.tuyo)).toBe(true);
	expect(motor.llavero().every((llave) => llave.talla === 'en_bruto')).toBe(true);
	expect(motor.expediente()).toMatchObject({ llaves_talladas: 0, ruedas_jugadas: 0 });

	// Los ajustes viajan enteros en los dos sentidos.
	const { ajustes } = motor.vista();
	motor.despachar(
		{ tipo: 'CambiarAjustesDeJuego', ajustes: { ...ajustes, limite_repaso: 5 } },
		600
	);
	expect(motor.vista().ajustes).toEqual({ ...ajustes, limite_repaso: 5 });
});

test('se ve el código de verdad que corrige cada tipo de reto, con su enlace', async () => {
	const leer = async () => JSON.parse(readFileSync(new URL('como-esta-hecho.json', generado), 'utf8'));
	const [puerta, brazos] = await comoEstaHecho('completar_match', leer);
	expect(puerta!.codigo).toContain('Cuerpo::CompletarMatch');
	const archivo = readFileSync(new URL(`../../../${brazos!.archivo}`, import.meta.url), 'utf8');
	const lineas = archivo.split(/\r?\n/).slice(brazos!.desde - 1, brazos!.hasta);
	expect(brazos!.codigo).toBe(lineas.join('\n'));
	expect(enGitHub(brazos!, '0.2.0')).toMatch(/\/blob\/v0\.2\.0\/crates\/.+\/brazos\.rs#L\d+-L\d+$/);
	expect(enGitHub(brazos!, '0.0.1')).toContain('/blob/main/');
});

test('un contenido estropeado o de otra versión se dice en español', () => {
	expect(() => new Motor('{', undefined, 0n)).toThrow(/contenido/);
	const futuro = JSON.stringify({ version: 99, distritos: [], cajas: [] });
	expect(() => new Motor(futuro, undefined, 0n)).toThrow(/versión/);
});
