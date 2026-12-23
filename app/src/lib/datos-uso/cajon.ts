// Lo que los datos de uso dejan en este equipo: la cola y la copia de lo enviado (plan 6.11.6).
import { bajo, pedir, transaccion } from '#lib/base.ts';

/** `datos-uso/cola/<partida>/<sesión>` */
export const COLA = 'datos-uso/cola/';
/** `datos-uso/enviados/<partida>/<sesión>` */
export const ENVIADOS = 'datos-uso/enviados/';

/** Una sesión de la que ha podido salir algo. */
export interface Enviada {
	/** El número al azar con el que se envió: lo único que la distingue en el servidor. */
	sesion: string;
	/** Cuándo empezó. Se queda aquí: al servidor no va. */
	empieza: string;
	/** No ha salido del equipo: se jugaba fuera de la web del juego. */
	prueba: boolean;
	/** `por_borrar`: se ha pedido y todavía no ha contestado el servidor. */
	estado: 'enviada' | 'por_borrar' | 'borrada';
	/** Cada lote, letra por letra como salió. */
	lotes: string[];
	/** Los hechos que el servidor no quiso, por un fallo del juego. */
	perdidos: number;
	/** La partida se borró: cuando se borre también lo enviado, aquí no queda nada. */
	huerfana?: boolean;
}

/** Dónde se guarda. En las pruebas, un `Map`. */
export interface Cajon {
	/** Lo que hay bajo un prefijo, con el resto de cada clave. */
	todas<T>(prefijo: string): Promise<[string, T][]>;
	poner(clave: string, valor: unknown): Promise<void>;
	/** Cambia lo que haya en esa clave. Si no hay nada, no hace nada. */
	cambiar<T>(clave: string, cambio: (valor: T) => unknown): Promise<void>;
	/** Borra esa clave o, si termina en `/`, todo lo que haya debajo. */
	quitar(clave: string): Promise<void>;
}

export const enElEquipo: Cajon = {
	todas: (prefijo) => transaccion('readonly', (cajon) => bajo(cajon, prefijo)),
	poner: (clave, valor) =>
		transaccion('readwrite', (cajon) => {
			cajon.put(valor, clave);
		}),
	cambiar: <T>(clave: string, cambio: (valor: T) => unknown) =>
		transaccion('readwrite', async (cajon) => {
			const valor = await pedir<T | undefined>(cajon.get(clave));
			if (valor === undefined) return;
			cambio(valor);
			cajon.put(valor, clave);
		}),
	quitar: (clave) =>
		transaccion('readwrite', (cajon) => {
			cajon.delete(clave.endsWith('/') ? IDBKeyRange.bound(clave, `${clave}\uffff`) : clave);
		})
};
