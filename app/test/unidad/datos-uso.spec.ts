// Del diario de sesión a los datos de uso, con el motor de verdad y sin navegador (plan 6.11.6): qué se
// cuenta, qué no sale nunca y qué pasa cuando el servidor no contesta.
import { readFileSync, writeFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import type { Cajon, Enviada } from '../../src/lib/datos-uso/cajon.ts';
import { DE_TODOS, DEL_ENVIO, HECHOS } from '../../src/lib/datos-uso/campos.ts';
import { DatosDeUso } from '../../src/lib/datos-uso/compartir.ts';
import type { Contestacion, Destino } from '../../src/lib/datos-uso/destino.ts';
import { entender } from '../../src/lib/datos-uso/destino.ts';
import { cortar, Envio } from '../../src/lib/datos-uso/envio.ts';
import { borrarPendientes, olvidarHuerfanas } from '../../src/lib/datos-uso/enviado.ts';
import { LINTS, Proyeccion } from '../../src/lib/datos-uso/proyeccion.ts';
import type { Apunte, Entrada, Foto } from '../../src/lib/diario/apuntes.ts';
import { Diario, guardarSesiones } from '../../src/lib/diario/diario.ts';
import { archivoDelDiario } from '../../src/lib/diario/exportar.ts';
import { RetoDelTaller } from '../../src/lib/diario/mirado.ts';
import type { Hecho, HechoEnSesion, Lote } from '../../src/lib/nucleo/generado/hechos.d.ts';
import {
	initSync,
	Motor,
	type Accion,
	type Respuesta,
	type VistaReto
} from '../../src/lib/nucleo/generado/nucleo.js';
import type { InformeReto } from '../../src/lib/nucleo/generado/taller.d.ts';
import { minutosAhora } from '../../src/lib/nucleo/reloj.ts';

const MINUTO = 60_000;
const DIA = 24 * 60 * MINUTO;
const EQUIPO = { plataforma: 'web', juego: '0.1.0', contenido: '0123456789ab' } as const;

test.beforeAll(() => {
	const wasm = new URL('../../src/lib/nucleo/generado/nucleo_bg.wasm', import.meta.url);
	initSync({ module: readFileSync(wasm) });
});

let ajustes: Map<string, string>;
test.beforeEach(() => {
	ajustes = new Map();
	const value = {
		getItem: (clave: string) => ajustes.get(clave) ?? null,
		setItem: (clave: string, texto: string) => ajustes.set(clave, texto)
	};
	Object.defineProperty(globalThis, 'localStorage', { value, configurable: true });
});

/** Una partida que se juega sola, con un reloj que solo avanza cuando se le dice. */
class Jugada {
	ahora = new Date(2027, 4, 10, 20).getTime();
	readonly motor: Motor;
	readonly diario: Diario;

	constructor(
		readonly indice?: string,
		readonly distritos: string[] = []
	) {
		this.motor = this.otroMotor();
		this.diario = new Diario(this.motor, EQUIPO, () => this.ahora);
	}

	otroMotor(guardada?: string): Motor {
		const motor = new Motor(this.indice, guardada, 7n);
		for (const distrito of this.distritos) motor.cargar_distrito(distrito);
		return motor;
	}

	hacer(accion: Accion, tarda = 1000) {
		this.ahora += tarda;
		this.diario.seguir();
		const minuto = minutosAhora(new Date(this.ahora));
		return this.diario.hecha(accion, minuto, this.motor.despachar(accion, minuto));
	}

	get reto(): VistaReto {
		const cerradura = this.motor.vista().en_juego?.cerradura;
		if (cerradura?.tipo !== 'Ruedas' || !cerradura.reto) throw new Error('No hay ningún reto.');
		return cerradura.reto;
	}

	empezar(caja: string) {
		const { parada } = this.motor.vista().cajas.find((c) => c.id === caja)!;
		this.hacer({ tipo: 'EmpezarCaja', parada, caja });
	}

	/** La respuesta buena, preguntada a una copia de la partida. */
	solucion(): Respuesta {
		const copia = this.otroMotor(this.motor.exportar());
		const minuto = minutosAhora(new Date(this.ahora));
		const { eventos } = copia.despachar({ tipo: 'NoLoSe', reto: this.reto.id }, minuto);
		const lista = eventos.find((e) => e.tipo === 'ExplicacionLista')!;
		return lista.explicacion.soluciones[0]!.respuesta;
	}

	responder(respuesta: Respuesta, tarda = 40_000) {
		const { id: reto } = this.reto;
		const seguridad = 'creo_que_si';
		this.hacer({ tipo: 'Responder', reto, respuesta, seguridad, tiempo_ms: tarda }, tarda);
		return reto;
	}

	/** Juega la caja hasta abrirla. */
	abrir() {
		for (let i = 0; i < 20 && !this.motor.vista().en_juego?.abierta; i++) {
			const reto = this.responder(this.solucion());
			const cerradura = this.motor.vista().en_juego?.cerradura;
			if (cerradura?.tipo === 'Ruedas' && cerradura.turno.porque) {
				this.hacer({ tipo: 'ResponderPorque', reto, razon: 0 });
			}
		}
		expect(this.motor.vista().en_juego?.abierta).toBe(true);
	}
}

const proyectar = (entradas: readonly Entrada[]): HechoEnSesion[] => {
	const proyeccion = new Proyeccion();
	return entradas.flatMap((e) => proyeccion.tras(e)).concat(proyeccion.terminar());
};
const deTipo = <T extends Hecho['tipo']>(hechos: readonly HechoEnSesion[], tipo: T) =>
	hechos.filter((h): h is HechoEnSesion & Extract<Hecho, { tipo: T }> => h.tipo === tipo);

const HUCHA = '00-ejemplo/hucha';

/** Una caja con un tropiezo, y después todo lo que apunta la interfaz, con números sin medida. */
function deTodo(): Jugada {
	const jugada = new Jugada();
	const { diario } = jugada;
	diario.apuntar({ que: 'arranque', ms: 1180 });
	jugada.empezar(HUCHA);
	diario.apuntar({
		que: 'lamina',
		guion: 'G05-mover-string',
		origen: 'reto',
		pasos_vistos: 3,
		pasos_total: 9,
		hasta_el_final: false,
		tiempo_ms: 21_000
	});
	const reto = jugada.reto.id;
	jugada.hacer({ tipo: 'NoLoSe', reto });
	diario.apuntar({
		que: 'explicacion',
		reto,
		ficha: 'leida',
		ficha_ms: 9_999_999,
		pasos_vistos: 0,
		pasos_total: 0,
		mensaje_original: true,
		inspectora: false
	});
	jugada.abrir();
	jugada.hacer({ tipo: 'Dejar' });
	const { ajustes } = jugada.motor.vista();
	jugada.hacer({
		tipo: 'CambiarAjustesDeJuego',
		ajustes: { ...ajustes, dificultad: 'maestro', limite_repaso: 15, contrarreloj: true }
	});
	diario.apuntar({
		que: 'plan',
		parada: '5',
		pantallas_vistas: 6,
		pantallas_total: 8,
		micro_acertadas: 2,
		micro_total: 3,
		sin_chuleta_acertadas: 1,
		saltado: false,
		tiempo_ms: 99 * 60 * MINUTO
	});
	diario.apuntar({ que: 'pista_ofrecida', aceptada: false });
	diario.apuntar({
		que: 'taller',
		reto: 'J05',
		compilaciones: 500,
		errores: ['E0382', 'E0382', 'unused_mut'],
		pruebas_pasan: 3,
		pruebas_total: 4,
		resultado: 'dejado',
		tiempo_ms: 1
	});
	diario.apuntar({ que: 'error', error: 'P28-5', pantalla: 'P14' });
	loQueTardaEnLlegar(jugada);
	return jugada;
}

/** Lo que solo pasa con la partida avanzada, apuntado a mano: un repaso, el pestillo, una compra... */
function loQueTardaEnLlegar({ diario }: Jugada) {
	const de = diario.sesion.entradas.findLast((e) => e.que === 'accion')!.foto;
	const accion = (
		accion: Accion,
		eventos: Extract<Entrada, { que: 'accion' }>['eventos'],
		foto: Partial<Foto> = {}
	) => {
		diario.apuntar({
			que: 'accion',
			accion,
			minuto: 0,
			eventos,
			medida: null,
			foto: { ...de, sitio: null, ...foto }
		});
	};
	const sitio = {
		caja: null,
		clase: null,
		ronda: { tipo: 'PuestaAlDia' },
		repetida: false,
		terminada: false,
		alineadas: 0,
		total: 6,
		pilotos: null,
		marcha_baja: false
	} as const;
	accion({ tipo: 'Entrar' }, [], { llaves_del_repaso: 6 });
	accion({ tipo: 'EmpezarRonda', asunto: sitio.ronda }, [], { sitio });
	accion({ tipo: 'Dejar' }, [{ tipo: 'RondaTerminada', aciertos: 0, total: 6 }]);

	const sala = { ...sitio, caja: '05-el-puerto/sala-1', clase: 'Sala', ronda: null } as const;
	const conPilotos = { ...sala, pilotos: 3, marcha_baja: true };
	accion({ tipo: 'EmpezarCaja', parada: 5, caja: sala.caja }, [], { sitio: conPilotos });
	accion(
		{ tipo: 'ResponderPorque', reto: 'R05.51', razon: 0 },
		[
			{ tipo: 'PilotoEncendido', pilotos: 3 },
			{ tipo: 'AlarmaGeneral', bolsa_perdida: 40 },
			{ tipo: 'RefuerzoOfrecido', concepto: 'C05.4', guion: null, ejemplo: null, se_abre: true }
		],
		{ sitio: conPilotos }
	);
	accion({ tipo: 'BajarMarcha', caja: sala.caja, aceptar: true }, [], { sitio: conPilotos });
	accion(
		{ tipo: 'ResponderPorque', reto: 'R05.51', razon: 0 },
		[
			{ tipo: 'BotinCobrado', monedas: 150, prima: 60 },
			{ tipo: 'CajaDistritoAbierta', parada: 5 },
			{ tipo: 'PestilloRetirado', parada: 5, dorado: true },
			{ tipo: 'InsigniaConseguida', logro: 'primer_clac' }
		],
		{ sitio: conPilotos, blindadas: [5], monedas: 5000 }
	);
	accion({ tipo: 'Comprar', cosmetico: 'panuelo_rojo' }, [], { monedas: 1200 });
}

// `crates/datos-uso` lee este mismo archivo con el validador del servidor: si aquí cambia algo, allí se
// comprueba que lo siga admitiendo. Para volver a escribirlo: ACTUALIZAR=1.
test('lo que sale de una sesión es lo que espera el servidor', () => {
	const hechos = proyectar(deTodo().diario.sesion.entradas);
	const { contenido, ...equipo } = EQUIPO;
	const sesion = '0123456789abcdef0123456789abcdef';
	const sobre = { esquema: 1, consentimiento: 1, sesion, ...equipo, contenido };
	const { cuerpo, cuantos } = cortar({ sobre, empieza: '', siguiente: 1, hechos });
	expect(cuantos).toBe(hechos.length);
	expect(hechos.map((h) => h.n)).toEqual(hechos.map((_, i) => i + 1));

	const archivo = new URL(
		'../../../crates/datos-uso/tests/lote-de-la-interfaz.json',
		import.meta.url
	);
	const texto = `${JSON.stringify(JSON.parse(cuerpo), null, '\t')}\n`;
	if (process.env.ACTUALIZAR) writeFileSync(archivo, texto);
	expect(texto).toBe(readFileSync(archivo, 'utf8').replaceAll('\r\n', '\n'));
});

test('cada rueda se cuenta una vez, con lo que se hizo en ella', () => {
	const hechos = proyectar(deTodo().diario.sesion.entradas);
	const [primera, ...demas] = deTipo(hechos, 'rueda');
	expect(primera).toMatchObject({
		tipo_reto: 'T03',
		caja: HUCHA,
		vez: 1,
		visto_hace: 'nunca',
		resultado: 'no_lo_se',
		pista: 0,
		lamina_antes: true
	});
	expect(demas.at(-1)).toMatchObject({ resultado: 'acierto', seguridad: 'creo_que_si' });
	expect(demas.at(-1)).toMatchObject({ tiempo_s: 40, lamina_antes: false });
	// La explicación apunta a la suya, y «una eternidad» se queda en el tope.
	expect(deTipo(hechos, 'explicacion')).toMatchObject([{ rueda: primera!.n, ficha_s: 600 }]);
	expect(deTipo(hechos, 'caja_termina')).toMatchObject([
		{ caja: HUCHA, abierta: true, alineadas: 2, total: 2, ruedas_con_pista: 0 },
		{ caja: undefined, total: 6 },
		{ alarmas: 3, marcha_baja: true, botin: '200_mas' }
	]);
	// El refuerzo de Reme que no se quiso, antes de cerrar la caja.
	expect(deTipo(hechos, 'ayuda')).toMatchObject([
		{ clase: 'pista_ofrecida', aceptada: false },
		{ clase: 'bajar_marcha', aceptada: true },
		{ clase: 'refuerzo_reme', aceptada: false }
	]);
	expect(deTipo(hechos, 'distrito_termina')).toMatchObject([{ blindada: true }]);
	expect(deTipo(hechos, 'compra')).toMatchObject([{ precio: 3800, monedas_tras: '1000-2999' }]);
	expect(deTipo(hechos, 'ajuste_de_juego')).toMatchObject([
		{ clave: 'dificultad', valor: 'maestro' },
		{ clave: 'limite_repaso', valor: 15 },
		{ clave: 'contrarreloj', valor: true }
	]);
});

type LaminaApuntada = Extract<Apunte, { que: 'lamina' }>;
const lamina = (guion: string, origen: LaminaApuntada['origen'], de_la_llave?: boolean): LaminaApuntada => ({
	que: 'lamina',
	guion,
	origen,
	pasos_vistos: 2,
	pasos_total: 9,
	hasta_el_final: false,
	tiempo_ms: 8000,
	...(de_la_llave !== undefined && { de_la_llave })
});

// Con esto se mide si ver la lámina ayuda (plan 6.11.6): solo cuenta la que explica lo que se está preguntando.
test('«lámina antes» es cierto si se vio la del reto o la de su llave con la rueda delante', () => {
	const SUYA = 'G05-mover-string';
	/** Qué dice de la primera rueda y de la segunda si en la primera se mira eso. */
	const antes = (que: { alLlegar?: LaminaApuntada; delante?: LaminaApuntada }) => {
		const jugada = new Jugada();
		if (que.alLlegar) jugada.diario.apuntar(que.alLlegar);
		jugada.empezar(HUCHA);
		if (que.delante) jugada.diario.apuntar(que.delante);
		jugada.abrir();
		// Los retos de ejemplo no tienen lámina: se les pone una, como a los de verdad.
		const entradas = structuredClone(jugada.diario.sesion.entradas);
		for (const e of entradas) {
			if (e.que !== 'accion') continue;
			for (const evento of e.eventos) if (evento.tipo === 'ExplicacionLista') evento.guion = SUYA;
		}
		return deTipo(proyectar(entradas), 'rueda').map((r) => r.lamina_antes);
	};
	expect(antes({})).toEqual([false, false]);
	expect(antes({ delante: lamina(SUYA, 'reto') })).toEqual([true, false]);
	expect(antes({ delante: lamina(SUYA, 'rayos_x') })).toEqual([true, false]);
	// En el Cuaderno se puede abrir cualquiera: la del reto, la de su llave o una que no tiene que ver.
	expect(antes({ delante: lamina(SUYA, 'cuaderno', false) })).toEqual([true, false]);
	expect(antes({ delante: lamina('G05-la-de-la-llave', 'cuaderno', true) })).toEqual([true, false]);
	expect(antes({ delante: lamina('G05-otra', 'cuaderno', false) })).toEqual([false, false]);
	// La del plan se ve antes de llegar a la caja: no es mirarla para esta rueda.
	expect(antes({ alLlegar: lamina(SUYA, 'plan') })).toEqual([false, false]);
	expect(antes({ alLlegar: lamina(SUYA, 'cuaderno', false) })).toEqual([false, false]);
});

test('si la lámina era la de la llave se sabe en el diario, pero no sale', () => {
	const jugada = new Jugada();
	jugada.diario.apuntar(lamina('G05-mover-string', 'cuaderno', true));
	const [hecho] = deTipo(proyectar(jugada.diario.sesion.entradas), 'lamina');
	expect(hecho).toMatchObject({ guion: 'G05-mover-string', origen: 'cuaderno', tiempo_s: 10 });
	expect(hecho).not.toHaveProperty('de_la_llave');
});

test('una caja que se deja a medias se cuenta como dejada, y al volver la sesión se entiende sola', () => {
	const jugada = new Jugada();
	jugada.empezar(HUCHA);
	jugada.responder(jugada.solucion());
	const antes = proyectar(jugada.diario.sesion.entradas);
	expect(deTipo(antes, 'caja_termina')).toMatchObject([{ abierta: false, alineadas: 1 }]);

	// Pasa más de media hora: la siguiente acción ya es de otra sesión.
	const { sesion } = jugada.diario;
	jugada.ahora += 31 * MINUTO;
	jugada.abrir();
	expect(jugada.diario.sesion).not.toBe(sesion);
	const despues = proyectar(jugada.diario.sesion.entradas);
	expect(despues.slice(0, 2).map((h) => h.tipo)).toEqual(['inicio', 'caja_empieza']);
	expect(deTipo(despues, 'inicio')).toMatchObject([
		{ antiguedad: 'hoy', ausencia: '0', noches: '1' }
	]);
	expect(deTipo(despues, 'caja_termina')).toMatchObject([{ abierta: true }]);
});

// Lo que se teclea se queda en el diario. La marca lleva mayúsculas y un espacio: en minúsculas tendría la
// forma de un id y no se vería la diferencia (spike S12).
test('nada de lo que se escribe llega a los hechos', () => {
	const MARCA = 'ZZ marca única';
	const contenido = new URL('../../static/contenido/', import.meta.url);
	const texto = (ruta: string) => readFileSync(new URL(ruta, contenido), 'utf8');
	const real = JSON.parse(texto('indice.json')) as {
		cajas: { id: string; parada: number; ranuras?: { variantes: string[] }[] }[];
		distritos: { parada: number; tras?: number[]; archivos: { ruta: string }[] }[];
	};
	const puerto = real.distritos.find((d) => d.parada === 5)!;
	const distrito = texto(puerto.archivos[0]!.ruta);
	const { retos } = JSON.parse(distrito) as {
		retos: {
			id: string;
			nivel: string;
			conceptos: string[];
			cuerpo: { Hueco?: { modo: string; huecos: object[] } };
		}[];
	};
	const reto = retos.find((r) => r.cuerpo.Hueco?.modo === 'Escribir')!;
	delete puerto.tras;
	const caja = real.cajas.find((c) => c.ranuras?.some((r) => r.variantes.includes(reto.id)))!;
	caja.ranuras = caja.ranuras!.filter((r) => r.variantes.includes(reto.id));
	caja.ranuras[0]!.variantes = [reto.id];
	real.cajas = [caja, ...real.cajas.filter((c) => c !== caja)];

	const jugada = new Jugada(JSON.stringify(real), [distrito]);
	const { perfil } = jugada.motor.vista();
	jugada.hacer({ tipo: 'CambiarPerfil', perfil: { ...perfil, alias: MARCA } });
	jugada.empezar(caja.id);
	jugada.hacer({ tipo: 'PedirPista', reto: jugada.reto.id });
	jugada.responder({ tipo: 'Huecos', valores: reto.cuerpo.Hueco!.huecos.map(() => MARCA) });
	const { sesion } = jugada.diario;
	jugada.diario.rechazada({ tipo: 'Dejar' }, 0, new Error(MARCA));

	const hechos = proyectar(sesion.entradas);
	expect(deTipo(hechos, 'rueda')).toMatchObject([{ reto: reto.id, pista: 1, eleccion: undefined }]);
	expect(deTipo(hechos, 'caja_termina')).toMatchObject([{ abierta: false, ruedas_con_pista: 1 }]);
	expect(JSON.stringify(hechos)).not.toMatch(/ZZ|marca/);
	// En el diario sí está: es para estudiar la sesión en este equipo.
	expect(JSON.stringify(sesion.entradas)).toContain(MARCA);

	const { sesiones } = JSON.parse(archivoDelDiario([sesion])) as {
		sesiones: { datos: { inicio: object; hechos: HechoEnSesion[] } }[];
	};
	expect(sesiones[0]!.datos.inicio).not.toHaveProperty('n');
	expect(sesiones[0]!.datos.hechos).toEqual(hechos.slice(1));
});

// Un aviso con otro nombre haría que el servidor tirara el lote entero.
test('los avisos de `rustc` que se envían son los que admite el servidor', () => {
	const ids = readFileSync(new URL('../../../crates/datos-uso/src/ids.rs', import.meta.url), 'utf8');
	const lista = /const LINTS: &\[&str\] = &\[([^\]]*)\]/.exec(ids)![1]!;
	expect([...LINTS]).toEqual([...lista.matchAll(/"(\w+)"/g)].map(([, nombre]) => nombre));
});

// Lo que se lee en «Lo que se ha enviado» (P38) tiene que explicar todo lo que sale.
test('cada campo que sale está explicado en «Qué significa cada dato»', () => {
	const archivo = new URL('../../../crates/datos-uso/tests/lote-de-la-interfaz.json', import.meta.url);
	const { hechos, ...sobre } = JSON.parse(readFileSync(archivo, 'utf8')) as Lote;
	expect(Object.keys({ ...sobre, hechos }).sort()).toEqual(Object.keys(DEL_ENVIO).sort());
	// Están todos los hechos que puede haber, así que no falta ninguno por mirar.
	expect([...new Set(hechos.map((h) => h.tipo))].sort()).toEqual(Object.keys(HECHOS).sort());
	const sinExplicar = hechos.flatMap((hecho) =>
		Object.keys(hecho)
			.filter((campo) => !(campo in DE_TODOS) && !(campo in HECHOS[hecho.tipo].campos))
			.map((campo) => `${hecho.tipo}.${campo}`)
	);
	expect(sinExplicar).toEqual([]);
	const textos = Object.values(HECHOS).flatMap(({ campos }) => Object.values<string>(campos));
	expect(textos.filter((texto) => !/^[A-ZÁÉÍÓÚÑ¿].*\.$/.test(texto))).toEqual([]);
});

// -------------------------------------------------------------------------------------------------
// La cola y el envío
// -------------------------------------------------------------------------------------------------

/** El almacén del equipo, en memoria. Guarda copias, como el de verdad. */
class CajonDePrueba implements Cajon {
	readonly dentro = new Map<string, unknown>();
	async todas<T>(prefijo: string) {
		const suyas = [...this.dentro].filter(([clave]) => clave.startsWith(prefijo));
		return suyas.map(
			([clave, valor]) => [clave.slice(prefijo.length), structuredClone(valor)] as [string, T]
		);
	}
	async poner(clave: string, valor: unknown) {
		this.dentro.set(clave, structuredClone(valor));
	}
	async cambiar<T>(clave: string, cambio: (valor: T) => unknown) {
		if (this.dentro.has(clave)) cambio(this.dentro.get(clave) as T);
	}
	async quitar(clave: string) {
		for (const suya of [...this.dentro.keys()]) {
			if (suya === clave || (clave.endsWith('/') && suya.startsWith(clave))) {
				this.dentro.delete(suya);
			}
		}
	}
	cola = () => [...this.dentro.keys()].filter((c) => c.startsWith('datos-uso/cola/'));
	enviadas = async () => (await this.todas<Enviada>('datos-uso/enviados/')).map(([, e]) => e);
}

/** Un servidor que contesta lo que se le diga. */
class DestinoDePrueba implements Destino {
	readonly prueba = false;
	contesta: Contestacion | Error = { que: 'recibido' };
	borra = true;
	readonly lotes: Lote[] = [];
	readonly borrados: string[][] = [];
	async lote(cuerpo: string) {
		this.lotes.push(JSON.parse(cuerpo) as Lote);
		if (this.contesta instanceof Error) throw this.contesta;
		return this.contesta;
	}
	async borrar(cuerpo: string) {
		this.borrados.push((JSON.parse(cuerpo) as { sesiones: string[] }).sesiones);
		return this.borra;
	}
}

/** Deja que terminen las promesas que haya en marcha. */
const respirar = () => new Promise((listo) => setTimeout(listo, 5));

async function compartiendo() {
	const jugada = new Jugada();
	const cajon = new CajonDePrueba();
	const destino = new DestinoDePrueba();
	const envio = await Envio.empezar(jugada.diario, cajon, destino, () => jugada.ahora);
	return { jugada, cajon, destino, envio };
}

test('sin aceptarlo no hay cola ni envíos, y sin marcar la edad no se enciende', async () => {
	const jugada = new Jugada();
	const cajon = new CajonDePrueba();
	const destino = new DestinoDePrueba();
	const datos = (await DatosDeUso.de(jugada.diario, cajon, destino))!;
	expect(datos.estado).toMatchObject({ comparte: false, preguntar: true, cerrada: false });
	jugada.empezar(HUCHA);
	jugada.abrir();
	datos.alIrse();
	expect(await datos.compartir(false)).toBe(false);
	await respirar();
	expect([...cajon.dentro.keys(), ...destino.lotes]).toEqual([]);

	expect(await datos.compartir(true)).toBe(true);
	expect(datos.estado).toMatchObject({ comparte: true, preguntar: false, pendientes: 1 });
	const guardado = JSON.parse(ajustes.get('rc.ajustes.v1')!);
	expect(guardado.partidas[jugada.motor.id].datos).toMatchObject({
		compartir_uso: 'si',
		consentimiento: { version: 1, edad: '16_o_mas_marcada' }
	});
	// Solo lo de después: la caja que ya estaba abierta no cuenta.
	await datos.apagar();
	expect(cajon.cola()).toEqual([]);
	expect(datos.estado).toMatchObject({ comparte: false, preguntar: false, pendientes: 0 });
	expect(destino.lotes).toEqual([]);
});

test('con el diario y los datos de uso apagados no se guarda ni se calcula nada', async () => {
	let abierta = 0;
	const value = {
		open() {
			abierta++;
			throw new Error('Aquí no hay navegador.');
		}
	};
	Object.defineProperty(globalThis, 'indexedDB', { value, configurable: true });
	let calculos = 0;
	const { tras } = Proyeccion.prototype;
	Proyeccion.prototype.tras = function (entrada) {
		calculos++;
		return tras.call(this, entrada);
	};
	try {
		const { diario } = deTodo();
		const cajon = new CajonDePrueba();
		const destino = new DestinoDePrueba();
		const datos = (await DatosDeUso.de(diario, cajon, destino))!;
		diario.apuntar({ que: 'pista_ofrecida', aceptada: true });
		await diario.guardar();
		diario.otraSesion();
		datos.alIrse();
		await respirar();
		expect({ abierta, calculos, guardado: cajon.dentro.size, enviado: destino.lotes.length }).toEqual({
			abierta: 0,
			calculos: 0,
			guardado: 0,
			enviado: 0
		});

		// Encendidos, sí: lo de antes era cero por estar apagados, y no por mirar donde no es.
		await guardarSesiones(diario.partida, true);
		await diario.guardar().catch(() => {});
		expect(abierta).toBe(1);
		await datos.compartir(true);
		expect(calculos).toBeGreaterThan(0);
		datos.soltar();
	} finally {
		Proyeccion.prototype.tras = tras;
		Reflect.deleteProperty(globalThis, 'indexedDB');
	}
});

// ES07: en el taller se escribe lo que se quiera. Ni eso ni lo que dice `rustc` de ello sale del equipo.
test('nada de un programa del taller llega al diario ni a ningún lote', async () => {
	const marcas = {
		codigo: 'zz_marca_del_codigo',
		nombre: 'ZzMarcaDelNombre',
		texto: 'ZZ marca del texto',
		panico: 'ZZ marca del pánico'
	};
	const { codigo, nombre, texto, panico } = marcas;
	const programa = `struct ${nombre};\nfn main() {\n    let ${codigo} = "${texto}";\n    panic!("${panico}");\n}\n`;
	const partes = [
		{ clase: 'Mensaje', original: `unused variable: \`${codigo}\``, traduccion: `La variable \`${codigo}\` no se usa.`, en: 0 }
	] as const;
	const aviso = {
		nivel: 'warning',
		codigo: 'unused_variables',
		mensaje: `unused variable: \`${codigo}\``,
		archivo: `src/${codigo}.rs`,
		linea: 3,
		columna: 9,
		texto: programa,
		partes: [...partes]
	};
	const informe: InformeReto = {
		reto: 'J05',
		superado: false,
		parado: false,
		error: `No se ha podido leer ${codigo}.`,
		rechazo: `${nombre} no se puede usar aquí.`,
		compila: true,
		diagnosticos: [aviso, { ...aviso, nivel: 'error', codigo: 'E0308' }, { ...aviso, codigo: 'unused_labels' }],
		firmas: [],
		nota: texto,
		pruebas: [
			{ nombre: 'Con 3', visible: true, resultado: { tipo: 'Pasa', ms: 1 }, explicacion: texto, distinto: null },
			{
				nombre: 'Con 4',
				visible: true,
				resultado: { tipo: 'Falla', obtenido: texto, esperado: '40' },
				explicacion: texto,
				distinto: null
			},
			{
				nombre: 'Con 5',
				visible: false,
				resultado: { tipo: 'Panico', mensaje: panico, linea: 4, archivo: `src/${codigo}.rs` },
				explicacion: panico,
				distinto: null
			}
		],
		propias: [],
		chapuzas: [{ nombre: texto, descubierta: true, por: `tests::${codigo}` }],
		atraco: null,
		solucion: [{ ruta: 'src/main.rs', codigo: programa }],
		ms_compilacion: 500,
		ms_total: 700,
		apunte: null
	};
	// La prueba solo vale si las cuatro marcas están en lo que llega del taller.
	for (const marca of Object.values(marcas)) expect(JSON.stringify(informe)).toContain(marca);

	const { jugada, destino, envio } = await compartiendo();
	const reto = new RetoDelTaller(jugada.diario, informe.reto, informe.pruebas.length);
	reto.compilado(informe);
	reto.compilado({ ...informe, superado: true });
	reto.cerrar();
	await envio.mandar(true);
	envio.soltar();

	const deLosLotes = destino.lotes.flatMap((l) => l.hechos);
	expect(deTipo(deLosLotes, 'taller')).toMatchObject([
		{
			reto: 'J05',
			compilaciones: 2,
			// Un aviso que el servidor no conoce se queda en el diario.
			errores: ['unused_variables', 'E0308'],
			pruebas_pasan: 1,
			pruebas_total: 3,
			resultado: 'resuelto'
		}
	]);
	const MARCA = /zz[_ ]?marca/i;
	for (const marca of Object.values(marcas)) expect(marca).toMatch(MARCA);
	expect(JSON.stringify(destino.lotes)).not.toMatch(MARCA);
	expect(archivoDelDiario([jugada.diario.sesion])).not.toMatch(MARCA);
});

test('al terminar una caja sale un lote, y queda su copia', async () => {
	const { jugada, cajon, destino, envio } = await compartiendo();
	jugada.empezar(HUCHA);
	jugada.abrir();
	await respirar();
	expect(destino.lotes).toHaveLength(1);
	const [lote] = destino.lotes;
	expect(lote).toMatchObject({ esquema: 1, consentimiento: 1, lote: 1, ...EQUIPO });
	expect(lote!.sesion).toMatch(/^[0-9a-f]{32}$/);
	expect(lote!.hechos[0]).toMatchObject({ tipo: 'inicio', n: 1 });
	expect(lote!.hechos.at(-1)).toMatchObject({ tipo: 'caja_termina' });
	expect(envio.pendientes).toBe(0);
	const [enviada] = await cajon.enviadas();
	expect(enviada).toMatchObject({ sesion: lote!.sesion, estado: 'enviada' });
	expect(enviada!.lotes.map((l) => JSON.parse(l))).toEqual([lote]);

	// Otra caja enseguida: espera a que pase un minuto. Al irse la página, no.
	jugada.empezar(HUCHA);
	jugada.hacer({ tipo: 'Dejar' });
	await respirar();
	expect(destino.lotes).toHaveLength(1);
	await envio.mandar(true);
	expect(destino.lotes.map((l) => l.lote)).toEqual([1, 2]);
	envio.soltar();
});

test('sin conexión se espera cada vez más, y con otra sesión se vuelve a intentar', async () => {
	const { jugada, cajon, destino, envio } = await compartiendo();
	destino.contesta = new Error('Failed to fetch');
	const intentar = async (minutos: number) => {
		jugada.ahora += minutos * MINUTO;
		await envio.mandar();
		return destino.lotes.length;
	};
	expect(await intentar(0)).toBe(1);
	expect(await intentar(0.9)).toBe(1);
	expect(await intentar(0.2)).toBe(2);
	expect(await intentar(4.9)).toBe(2);
	expect(await intentar(0.2)).toBe(3);
	expect(await intentar(31)).toBe(4);
	expect(await intentar(600)).toBe(4);
	// El mismo lote, con el mismo número: si alguno llegó, el servidor no lo cuenta dos veces.
	expect(new Set(destino.lotes.map((l) => `${l.sesion}/${l.lote}`)).size).toBe(1);

	destino.contesta = { que: 'recibido' };
	jugada.diario.otraSesion();
	expect(await intentar(1.1)).toBe(5);
	expect(cajon.cola()).toHaveLength(1);
	envio.soltar();

	// Lo pendiente sale al volver a abrir la partida.
	const otra = await Envio.empezar(jugada.diario, cajon, destino, () => jugada.ahora);
	await respirar();
	expect(destino.lotes).toHaveLength(6);
	expect(new Set(destino.lotes.map((l) => l.sesion)).size).toBe(2);
	otra.soltar();
});

test('si la recogida está cerrada se para, y con otra versión del juego se vuelve a mirar', async () => {
	const jugada = new Jugada();
	const cajon = new CajonDePrueba();
	const destino = new DestinoDePrueba();
	const datos = (await DatosDeUso.de(jugada.diario, cajon, destino))!;
	await datos.compartir(true);
	destino.contesta = { que: 'cerrada' };
	datos.alIrse();
	await respirar();
	expect(cajon.cola()).toEqual([]);
	expect(datos.estado).toMatchObject({ comparte: false, preguntar: false, cerrada: true });
	jugada.empezar(HUCHA);
	jugada.abrir();
	await respirar();
	expect(destino.lotes).toHaveLength(1);

	const nueva = new Diario(jugada.motor, { ...EQUIPO, juego: '0.2.0' }, () => jugada.ahora);
	const despues = (await DatosDeUso.de(nueva, cajon, destino))!;
	expect(despues.estado).toMatchObject({ comparte: true, cerrada: false });
	despues.soltar();
});

test('un lote que el servidor no entiende se descarta y se cuenta', async () => {
	const { cajon, destino, envio } = await compartiendo();
	destino.contesta = { que: 'no_vale' };
	await envio.mandar(true);
	await respirar();
	expect(envio.pendientes).toBe(0);
	expect(await cajon.enviadas()).toMatchObject([{ lotes: [], perdidos: 1 }]);
	envio.soltar();
	expect([202, 400, 403, 410, 413, 429, 503, 200, 302].map((c) => entender(c, 60).que)).toEqual([
		'recibido',
		...['no_vale', 'no_vale', 'cerrada', 'no_vale'],
		...['luego', 'luego', 'luego', 'luego']
	]);
});

test('un lote no pasa de cien hechos ni de 48 KiB', () => {
	const [rueda] = deTipo(proyectar(deTodo().diario.sesion.entradas), 'rueda');
	const sobre = { esquema: 1, consentimiento: 1, sesion: 'a'.repeat(32), ...EQUIPO };
	const muchas = (cuantas: number, hecho: HechoEnSesion) =>
		Array.from({ length: cuantas }, (_, i) => ({ ...hecho, n: i + 1 }));
	const cortado = cortar({ sobre, empieza: '', siguiente: 1, hechos: muchas(250, rueda!) });
	expect(cortado).toMatchObject({ cuantos: 100, hasta: 100 });

	const gorda = { ...rueda!, malentendido: 'x'.repeat(600) };
	const porBytes = cortar({ sobre, empieza: '', siguiente: 1, hechos: muchas(100, gorda) });
	expect(porBytes.cuantos).toBeLessThan(100);
	const bytes = Buffer.byteLength(porBytes.cuerpo);
	expect(bytes).toBeLessThanOrEqual(49_152);
	expect(bytes).toBeGreaterThan(47_000);
});

test('la cola no crece sin fin, y lo de hace dos semanas se tira', async () => {
	const { jugada, cajon, destino, envio } = await compartiendo();
	destino.contesta = new Error('Failed to fetch');
	for (let i = 0; i < 2100; i++) {
		jugada.diario.apuntar({ que: 'pista_ofrecida', aceptada: false });
	}
	expect(envio.pendientes).toBe(2000);
	envio.soltar();
	jugada.ahora += 15 * DIA;
	const despues = await Envio.empezar(jugada.diario, cajon, destino, () => jugada.ahora);
	expect(despues.pendientes).toBe(1);
	despues.soltar();
});

test('borrar lo enviado cambia de número, y sin conexión se queda pendiente', async () => {
	const jugada = new Jugada();
	const cajon = new CajonDePrueba();
	const destino = new DestinoDePrueba();
	const datos = (await DatosDeUso.de(jugada.diario, cajon, destino))!;
	await datos.compartir(true);
	datos.alIrse();
	await respirar();
	const { sesion } = destino.lotes[0]!;

	destino.borra = false;
	expect(await datos.borrarEnviado()).toBeNull();
	expect(await datos.enviado()).toMatchObject([{ sesion, estado: 'por_borrar' }]);
	destino.borra = true;
	await borrarPendientes(cajon, destino);
	expect(await datos.enviado()).toMatchObject([{ sesion, estado: 'borrada' }]);
	expect(destino.borrados.at(-1)).toContain(sesion);

	// Se sigue compartiendo, con otro número y sin nada de lo de antes.
	datos.alIrse();
	await respirar();
	expect(destino.lotes.at(-1)!.sesion).not.toBe(sesion);
	expect(destino.lotes.at(-1)!.hechos).toMatchObject([{ tipo: 'inicio', n: 1 }]);

	// La partida se va para siempre: no queda nada suyo, salvo lo que falte por borrar.
	destino.borra = false;
	await datos.borrarEnviado();
	datos.soltar();
	await olvidarHuerfanas(cajon, new Set());
	expect(cajon.cola()).toEqual([]);
	expect((await cajon.enviadas()).every((e) => e.huerfana && !e.lotes.length)).toBe(true);
	destino.borra = true;
	await borrarPendientes(cajon, destino);
	expect(cajon.dentro.size).toBe(0);
});
