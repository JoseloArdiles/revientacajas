// Adónde van los datos de uso. Solo al servidor del juego, y solo desde su dirección o desde la app de
// escritorio: en cualquier otro sitio se hace como que se envían, para poder probar las pantallas
// (plan 6.11.6, «Banderas»).
import { esEscritorio, llamar } from '#lib/plataforma.ts';

/** Lo que hay que hacer con lo que se acaba de enviar. */
export type Contestacion =
	/** Está guardado. */
	| { que: 'recibido' }
	/** Ya no se recoge nada: hay que parar. */
	| { que: 'cerrada' }
	/** Este no lo va a querer nunca: es un fallo del juego. */
	| { que: 'no_vale' }
	/** Ahora no puede ser. `esperar`, en segundos, es lo que pide el servidor. */
	| { que: 'luego'; esperar: number };

export interface Destino {
	/** No sale del equipo. */
	readonly prueba: boolean;
	/** `alCerrar`: la página se está yendo, y el envío tiene que sobrevivirla. */
	lote(cuerpo: string, alCerrar: boolean): Promise<Contestacion>;
	/** `false` si no se ha podido. */
	borrar(cuerpo: string): Promise<boolean>;
}

const PRINCIPAL = 'https://revientacajas.joseardiles.online';
const RUTA = '/datos/v1/';

const enviar = (que: string, cuerpo: string, keepalive: boolean) =>
	fetch(RUTA + que, {
		method: 'POST',
		headers: { 'Content-Type': 'application/json' },
		body: cuerpo,
		keepalive,
		credentials: 'omit',
		redirect: 'error'
	});

const web: Destino = {
	prueba: false,
	async lote(cuerpo, alCerrar) {
		const respuesta = await enviar('lotes', cuerpo, alCerrar);
		const { status, headers } = respuesta;
		if (status !== 202) return entender(status, Number(headers.get('retry-after')));
		// Un 202 que no lleve lo que tiene que llevar no es de nuestro servidor.
		const { recibidos } = (await respuesta.json()) as { recibidos?: unknown };
		return typeof recibidos === 'number' ? { que: 'recibido' } : { que: 'luego', esperar: 0 };
	},
	async borrar(cuerpo) {
		const respuesta = await enviar('borrar', cuerpo, false);
		if (respuesta.status !== 200) return false;
		const { borradas } = (await respuesta.json()) as { borradas?: unknown };
		return typeof borradas === 'number';
	}
};

/** Lo envía el programa, que vuelve a revisar cada lote y no deja elegir la dirección. */
const escritorio: Destino = {
	prueba: false,
	async lote(lote) {
		const { codigo, esperar } = await llamar<Respuesta>('datos_uso_enviar', { lote });
		return entender(codigo, esperar ?? 0);
	},
	async borrar(peticion) {
		return (await llamar<Respuesta>('datos_uso_borrar', { peticion })).codigo === 200;
	}
};

/** `Contestacion` en `escritorio/src/datos_uso.rs`. */
interface Respuesta {
	codigo: number;
	esperar: number | null;
}

const simulado: Destino = {
	prueba: true,
	lote: async () => ({ que: 'recibido' }),
	borrar: async () => true
};

export function entender(codigo: number, esperar: number): Contestacion {
	if (codigo === 202) return { que: 'recibido' };
	if (codigo === 410) return { que: 'cerrada' };
	// 429 es «demasiadas seguidas»; los demás de su familia dicen que el lote está mal.
	if (codigo >= 400 && codigo < 500 && codigo !== 429) return { que: 'no_vale' };
	return { que: 'luego', esperar: Number.isFinite(esperar) ? esperar : 0 };
}

export function destino(): Destino {
	if (esEscritorio()) return escritorio;
	if (location.origin === PRINCIPAL) return web;
	// La prueba de extremo a extremo (A17) envía a un servidor de este mismo equipo.
	const deLaPrueba = import.meta.env.PUBLIC_DATOS_USO === 'pruebas';
	return deLaPrueba && location.hostname === 'localhost' ? web : simulado;
}
