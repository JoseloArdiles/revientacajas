// Lo que se dicen la pantalla de la cerradura y cada tipo de reto.
//
// Cada tipo de reto es un componente que recibe su `cuerpo` y va avisando de por dónde va la respuesta con
// `alCambiar(borrador)`. La pantalla no sabe nada de tipos: tiene el botón «Probar combinación», y lo que
// prueba es `borrador.respuesta`. Si aún falta algo, enseña `borrador.falta` en vez de un botón apagado que
// no dice por qué.
import type { Dictamen, Explicacion, Respuesta, VistaCuerpo } from '#lib/nucleo/motor.ts';

/** Un cuerpo de reto de un tipo: `Cuerpo<'Compila'>`. */
export type Cuerpo<T extends VistaCuerpo['tipo']> = Extract<VistaCuerpo, { tipo: T }>;

/** Lo que enseña el dial, que solo repite lo que se elige en las opciones. */
export interface DialDelReto {
	posiciones: number;
	elegida?: number;
	/** En «¿Compila?», cuántas de las primeras son de «compila»: el dial tiene dos sectores. */
	deCompila?: number;
	/** Las diez cifras de una combinación, del 0 al 9, repartidas por todo el borde. */
	cifras?: boolean;
}

export interface Borrador {
	/** Lista para probar. Mientras falte algo, no está. */
	respuesta?: Respuesta;
	/** Qué falta: «Elige una opción antes de probar». */
	falta: string;
	/** Se ha empezado a contestar: al salir se avisa de que se pierde. */
	empezada: boolean;
	dial?: DialDelReto;
	/** Las líneas del código se pueden tocar: hace falta señalar una, o varias. */
	pideLineas?: 'una' | 'varias';
}

/** Ya se ha probado: el reto queda en solo lectura, con lo elegido y lo bueno marcados. */
export interface Resuelto {
	/** `null`: «No lo sé todavía». */
	respuesta: Respuesta | null;
	explicacion: Explicacion;
}

/** Abre una lámina debajo de la mesa y va hasta ella, salvo que se diga que no. */
export type VerLamina = (id: string, enfocar?: boolean) => Promise<void>;

/** Lo que recibe el componente de cada tipo de reto. */
export interface PropsDeReto<T extends VistaCuerpo['tipo']> {
	cuerpo: Cuerpo<T>;
	resuelto?: Resuelto;
	alCambiar: (borrador: Borrador) => void;
}

/** Lo que hace el programa con la propuesta elegida o con lo que se ha escrito, si se compiló al preparar el reto. */
export const conElCambio = ({ conjunto, partes }: Explicacion): Dictamen | null =>
	conjunto?.dictamen ?? partes[0]?.dictamen ?? null;

/**
 * Lo que dice `rustc` del programa que hay que explicar. Casi siempre es el del reto. Al arreglar un error es el
 * que ha quedado después del cambio: si aún no compila, ese es el error que hay que mirar ahora. En un `match` que
 * no encaja, el de los patrones que se han puesto.
 */
export function loQuePasa(cuerpo: VistaCuerpo, explicacion: Explicacion): Dictamen | null {
	const bien = explicacion.veredicto.startsWith('Abierta');
	if (cuerpo.tipo === 'Arreglar') {
		const conLoPuesto = conElCambio(explicacion);
		if (bien || conLoPuesto) return bien ? null : conLoPuesto;
		// Es un cambio que nadie había previsto, y no se sabe qué hace. Se recuerda el error que había. Si compilaba, su
		// salida ya se ha visto en el enunciado, y no es la del cambio.
		return explicacion.dictamen?.tipo === 'Compila' ? null : explicacion.dictamen;
	}
	// Primero va la línea y después el arreglo. Lo que hacía el programa ya se ha visto en el enunciado.
	if (cuerpo.tipo === 'EncontrarBug') return bien ? null : (explicacion.partes[1]?.dictamen ?? null);
	if (cuerpo.tipo === 'CompletarMatch') return explicacion.conjunto?.dictamen ?? null;
	return explicacion.dictamen;
}

/** Los tipos en los que se cambia un programa y se cuenta qué pasa con el cambio. */
export const cambiaElPrograma = ({ tipo }: VistaCuerpo): boolean =>
	tipo === 'Arreglar' || tipo === 'EncontrarBug' || tipo === 'CompletarMatch';
