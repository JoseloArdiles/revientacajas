// La partida que se está jugando, para todas las pantallas: `juego.vista` es lo último que ha dicho el núcleo,
// y `juego.jugar(accion)` es la única forma de cambiarla.
//
// Sigue abierta al pasar de una pantalla a otra. Si se recarga la página, o se llega por un enlace directo,
// `juego.seguir()` abre la última que se jugó.
import {
	cargarColeccion,
	cargarDistrito,
	type Accion,
	type Motor,
	type Parada,
	type Resultado,
	type Termino,
	type VistaPartida
} from '#lib/nucleo/motor.ts';
import { leerIndice, type Indice } from '#lib/nucleo/indice.ts';
import { arranqueListo } from '#lib/diario/arranque.ts';
import { almacen } from '#lib/partidas/almacen.ts';
import { abrirPartida, nuevaPartida, type PartidaAbierta } from '#lib/partidas/partida.ts';
import { cuandoHayaUnRato } from '#lib/rato.ts';
import { ajustes } from './ajustes.svelte.ts';

class Juego {
	abierta = $state.raw<PartidaAbierta | undefined>();
	vista = $state.raw<VistaPartida | undefined>();
	/** Los nombres de las llaves y los enlaces al Libro. */
	indice = $state.raw<Indice | undefined>();
	/** Ya están los nombres de las insignias y el glosario, que se descargan aparte. */
	conColeccion = $state(false);
	/** Termina cuando ya están, o cuando no se ha podido: para quien los necesite y pueda esperar. */
	coleccion: Promise<void> = Promise.resolve();

	/** Cuándo se guardó por última vez, en milisegundos. `undefined`: aún no ha hecho falta. */
	guardadaEl = $state<number | undefined>();
	/** Por qué no se ha podido guardar, en español. Se vuelve a intentar solo. */
	sinGuardar = $state<string | undefined>();

	/** Los términos del glosario, por su identificador. */
	readonly terminos: ReadonlyMap<string, Termino> = $derived(
		new Map(this.conColeccion ? this.motor.glosario().map((t) => [t.id, t]) : [])
	);

	/** El rango que se ha ganado en esta caja. */
	rangoNuevo = $state<number | undefined>();

	/** Lo que se está abriendo: si dos pantallas lo piden a la vez, esperan a lo mismo. */
	private abriendo: Promise<unknown> | undefined;

	/** El motor de la partida abierta. Falla si no hay ninguna: las pantallas la abren al entrar. */
	get motor(): Motor {
		if (!this.abierta) throw new Error('No hay ninguna partida abierta.');
		return this.abierta.motor;
	}

	/** Una partida nueva. No se guarda hasta que se hace algo con ella. */
	async nueva(): Promise<void> {
		await this.abrirCon(nuevaPartida);
	}

	async abrir(id: string): Promise<void> {
		if (this.abierta?.motor.id === id) return;
		await this.abrirCon(() => abrirPartida(id));
	}

	/** Abre la última que se jugó, si no hay ya una abierta. Devuelve `false` si no hay ninguna guardada. */
	async seguir(): Promise<boolean> {
		await this.abriendo?.catch(() => {});
		if (this.abierta) return true;
		const id = await ultimaPartida();
		if (id === undefined) return false;
		await this.abrir(id);
		arranqueListo(this);
		return true;
	}

	async jugar(accion: Accion): Promise<Resultado> {
		if (!this.abierta) throw new Error('No hay ninguna partida abierta.');
		const puesta = this.vista?.en_juego;
		const resultado = await this.abierta.jugar(accion);
		// Lo cuenta el resumen de la caja en la que se ha ganado, y la siguiente empieza sin él. Volver a una que está a
		// medias no es empezarla.
		const sigue = accion.tipo === 'EmpezarCaja' && puesta?.caja?.id === accion.caja && !puesta.abierta;
		if (!sigue && (accion.tipo === 'EmpezarCaja' || accion.tipo === 'EmpezarRonda')) this.rangoNuevo = undefined;
		// Empezar la primera caja de fuera de la estación sin haber contestado cuenta como «Ahora no» (4.11.8).
		if (accion.tipo === 'EmpezarCaja' && accion.parada !== 0) {
			const { datosDeUso } = this.abierta;
			if (datosDeUso?.estado.preguntar) datosDeUso.ahoraNo(false);
		}
		for (const e of resultado.eventos) if (e.tipo === 'RangoNuevo') this.rangoNuevo = e.rango;
		this.vista = resultado.vista;
		return resultado;
	}

	/**
	 * Descarga el distrito de una parada, si no está: hace falta para sus escenas, su plan y sus cajas. Las que
	 * no están en esta versión no tienen nada que cargar.
	 *
	 * Los retos de la caja blindada van aparte y los pide ella al empezar. Con `todo` también se traen: el Cuaderno
	 * y el expediente cuentan lo que se ha visto en ella.
	 */
	async cargarParada(parada: Parada, { todo = false } = {}): Promise<void> {
		// La taquilla no tiene retos y no pide nada: se pregunta por todas sus cajas.
		const cajas =
			this.vista?.cajas.filter((c) => c.parada === parada && (todo || c.clase !== 'CajaBlindada')) ?? [];
		const rutas = new Set(cajas.flatMap((c) => this.motor.por_cargar(c.id) ?? []));
		if (rutas.size === 0) return;
		for (const ruta of rutas) await cargarDistrito(this.motor, ruta);
		this.vista = this.motor.vista();
	}

	/** La escena que toca ahora en una parada. Solo se sabe con su distrito cargado. */
	escenaPendiente(parada: Parada): string | undefined {
		return this.vista?.paradas.find((p) => p.parada === parada)?.escena_pendiente ?? undefined;
	}

	/** Una escena secreta que ya se puede encontrar en esa parada. No sale sola. */
	escenaEscondida(parada: Parada): string | undefined {
		return this.vista?.paradas.find((p) => p.parada === parada)?.escena_escondida ?? undefined;
	}

	/** Guarda y suelta la partida. */
	async cerrar(): Promise<void> {
		const abierta = this.abierta;
		this.abierta = undefined;
		this.vista = undefined;
		this.conColeccion = false;
		await abierta?.cerrar();
	}

	private async abrirCon(abrir: () => Promise<PartidaAbierta>): Promise<void> {
		await this.abriendo?.catch(() => {});
		const trabajo = (async () => {
			await this.cerrar();
			const [abierta, indice] = await Promise.all([abrir(), leerIndice()]);
			this.indice = indice;
			this.guardadaEl = undefined;
			this.sinGuardar = undefined;
			abierta.guardado.alCambiar = () => {
				const { estado, problema } = abierta.guardado;
				if (estado === 'guardado') this.guardadaEl = Date.now();
				this.sinGuardar = estado === 'error' ? problema : undefined;
			};
			// Abrir el juego también es una acción: el núcleo no tiene reloj, y así sabe qué día es.
			const { vista } = await abierta.jugar({ tipo: 'Entrar' });
			// Las dos a la vez: con una partida abierta, las pantallas dan por hecho que ya hay vista.
			this.vista = vista;
			this.abierta = abierta;
			this.coleccion = cuandoHayaUnRato()
				.then(() => cargarColeccion(abierta.motor))
				.then(
					() => {
						if (this.abierta === abierta) this.conColeccion = true;
					},
					(e) => console.error('No se ha podido cargar la colección:', e)
				);
		})();
		this.abriendo = trabajo;
		try {
			await trabajo;
		} finally {
			if (this.abriendo === trabajo) this.abriendo = undefined;
		}
	}
}

/** La partida con la que se sigue: la última abierta o, si ya no está, la última que se jugó. */
export async function ultimaPartida(): Promise<string | undefined> {
	const partidas = await almacen();
	if (!(await partidas.hayAlguna())) return undefined;
	const lista = await partidas.lista();
	return (lista.find((p) => p.id === ajustes.activa) ?? lista[0])?.id;
}

export const juego = new Juego();
