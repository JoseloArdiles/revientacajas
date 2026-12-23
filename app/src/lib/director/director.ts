// El director de escena (plan 6.5.4): la cola que pone en marcha los pasos de `puesta.ts`, uno detrás de otro.
//
// La pantalla le da los pasos y él le va diciendo cuál toca; del anuncio, el sonido y la música se ocupa él:
//
//     const director = new Director({ anunciador: anunciador(), alPaso: (paso) => ... });
//     const { eventos, vista } = motor.despachar(accion, minutosAhora());
//     director.encolar(puesta({ eventos, antes, despues: vista, ... }));
//
// Pase lo que pase (que se salte la animación, que se cambie de pestaña, que llegue otra cosa), todos los
// pasos llegan a la pantalla y todos los anuncios se dicen. Lo único que se pierde son los adornos.
//
// El sonido entra por una interfaz pequeña y se conecta cuando esté: así la primera pantalla no lo descarga.
import type { MomentoDelJuego } from '#lib/audio/musica.ts';
import type { IdEfecto } from '#lib/audio/tipos.ts';
import type { Paso } from './puesta.ts';

/** Lo que el director usa del `MotorDeSonido`. */
export interface Sonido {
	tocar(id: IdEfecto, cual?: number): void;
	momento(momento: MomentoDelJuego): void;
	fallo(): void;
	leyendo(si: boolean): void;
}

/** Los temporizadores. En las pruebas son de mentira. */
export interface Reloj {
	poner(hacer: () => void, ms: number): unknown;
	quitar(id: unknown): void;
}

export interface OpcionesDelDirector {
	/** Quien le habla al lector de pantalla: `anunciador()`. */
	anunciador: { decir(texto: string): void };
	/** Toca enseñar este paso. Con `duracion` 0 hay que ponerlo como queda al final, sin animarlo. */
	alPaso?: (paso: Paso) => void;
	/** La animación que esté en marcha tiene que ponerse ya como queda al final. */
	alSaltar?: () => void;
	/** Falta que se pulse «Girar la manivela»: al hacerlo hay que llamar a `girarLaManivela`. */
	alEsperar?: () => void;
	/** Se ha enseñado todo lo que había. */
	alAcabar?: () => void;
	sonido?: Sonido;
	reloj?: Reloj;
	/** De quien se mira si la pestaña está a la vista. */
	documento?: Pick<Document, 'visibilityState' | 'addEventListener' | 'removeEventListener'>;
}

const RELOJ: Reloj = {
	poner: (hacer, ms) => setTimeout(hacer, ms),
	quitar: (id) => clearTimeout(id as ReturnType<typeof setTimeout>)
};

/** Un paso que se enseña de golpe: sin animación ni sonido y, sin el «clac», sin la música de la apertura. */
function sinAdornos(paso: Paso): Paso {
	const { momento, ...musica } = paso.musica;
	return {
		...paso,
		duracion: 0,
		sonidos: [],
		musica: momento?.tipo === 'apertura' ? musica : paso.musica
	};
}

export class Director {
	private opciones: OpcionesDelDirector;
	private sonido?: Sonido;
	private reloj: Reloj;
	private documento: OpcionesDelDirector['documento'];

	private cola: Paso[] = [];
	private situacion: 'quieto' | 'en marcha' | 'esperando' = 'quieto';
	/** Hasta dónde hay que ir sin parar en ningún paso, si se ha pedido. */
	private prisa: 'hasta la manivela' | 'hasta el final' | undefined;
	/** Se están enseñando pasos ahora mismo: quien llame desde un aviso no puede empezar otra vez. */
	private dentro = false;
	/** Lo que falta del paso que se está viendo: sus sonidos y su final. */
	private pendientes: { id: unknown; alSaltar?: () => void }[] = [];

	/** Lo último que se le ha dicho a la música, por si el sonido se conecta después. */
	private musica: { momento?: MomentoDelJuego; leyendo: boolean } = { leyendo: false };

	constructor(opciones: OpcionesDelDirector) {
		this.opciones = opciones;
		this.sonido = opciones.sonido;
		this.reloj = opciones.reloj ?? RELOJ;
		this.documento = opciones.documento ?? globalThis.document;
		this.documento?.addEventListener('visibilitychange', this.alCambiarDePestana);
	}

	/** La pantalla se va: se dice lo que falte y no se vuelve a mirar la pestaña. */
	cerrar(): void {
		this.terminar();
		this.documento?.removeEventListener('visibilitychange', this.alCambiarDePestana);
	}

	/** El sonido ya está cargado. Se pone al día: puede que se haya entrado en una caja mientras tanto. */
	conectarSonido(sonido: Sonido): void {
		this.sonido = sonido;
		if (this.musica.momento) sonido.momento(this.musica.momento);
		if (this.musica.leyendo) sonido.leyendo(true);
	}

	// --- La cola --------------------------------------------------------------------------------------

	/** Añade los pasos de un golpe detrás de los que haya. Aunque no traiga ninguno, avisa al acabar. */
	encolar(pasos: readonly Paso[]): void {
		// Una explicación no espera a que acaben los adornos de antes: esos se enseñan ya, de golpe.
		if (pasos.some((p) => p.urge)) this.terminar();
		this.cola.push(...pasos);
		if (this.situacion === 'quieto') this.seguir();
	}

	/** Se ha pulsado «Girar la manivela». */
	girarLaManivela(): void {
		const [primero] = this.cola;
		if (this.situacion !== 'esperando' || !primero) return;
		this.cola[0] = { ...primero, espera: false };
		this.seguir();
	}

	/**
	 * «Saltar la animación»: va al final de golpe, sin dejarse ningún paso ni ningún anuncio. Si queda «Girar
	 * la manivela», se para allí: abrir la caja no es una animación, es cosa de quien juega.
	 */
	saltar(): void {
		if (this.situacion === 'en marcha') this.correr('hasta la manivela');
	}

	/** Lo enseña todo de golpe, también lo que hay detrás de la manivela: al irse a otra pantalla. */
	terminar(): void {
		if (this.situacion !== 'quieto') this.correr('hasta el final');
	}

	/** «Siguiente rueda»: se cierra la explicación, y la música deja de apartarse. */
	cerrarExplicacion(): void {
		this.saltar();
		this.cambiarMusica({ leyendo: false });
	}

	/** Se ha entrado en otra pantalla: en una caja, `momentoDe(vista)`; en las demás, `{ tipo: 'plano' }`. */
	cambiarDeSitio(momento: MomentoDelJuego): void {
		this.terminar();
		this.cambiarMusica({ momento, leyendo: false });
	}

	// --- Por dentro ----------------------------------------------------------------------------------

	private correr(hasta: 'hasta la manivela' | 'hasta el final') {
		this.prisa = hasta;
		if (!this.dentro) this.seguir(); // si ya se está en ello, lo verá al acabar este paso
	}

	/** Corta el paso que se está viendo: la pantalla lo pone como queda y se callan sus sonidos. */
	private saltarEste() {
		const cortados = this.soltar();
		this.opciones.alSaltar?.();
		for (const { alSaltar } of cortados) alSaltar?.();
	}

	private soltar() {
		const sueltos = this.pendientes;
		this.pendientes = [];
		for (const { id } of sueltos) this.reloj.quitar(id);
		return sueltos;
	}

	/** Enseña los pasos que tocan. Se para en uno que dure algo, en la manivela o al acabar. */
	private seguir() {
		this.situacion = 'en marcha';
		this.dentro = true;
		if (this.pendientes.length > 0) this.saltarEste();
		while (this.situacion === 'en marcha') {
			const [paso] = this.cola;
			if (!paso) this.situacion = 'quieto';
			else if (paso.espera && this.prisa !== 'hasta el final') this.situacion = 'esperando';
			else {
				this.cola.shift();
				const entero = !this.sinParar;
				this.ensenar(entero ? paso : sinAdornos(paso));
				if (!entero || paso.duracion === 0) continue;
				if (!this.sinParar) {
					this.esperar(paso.duracion);
					break;
				}
				// La pantalla ha pedido saltar al ver este mismo paso.
				this.saltarEste();
			}
		}
		this.dentro = false;
		if (this.situacion === 'en marcha') return;
		this.prisa = undefined;
		if (this.situacion === 'quieto') this.opciones.alAcabar?.();
		else this.opciones.alEsperar?.();
	}

	/** Con la pestaña oculta nadie ve la animación, y el navegador casi para los temporizadores. */
	private get sinParar(): boolean {
		return this.prisa !== undefined || this.documento?.visibilityState === 'hidden';
	}

	private esperar(ms: number) {
		const fin = () => {
			this.soltar();
			this.seguir();
		};
		this.pendientes.push({ id: this.reloj.poner(fin, ms) });
	}

	private ensenar(paso: Paso) {
		// La música va primero: el «clac» de la apertura es el que hace entrar el remate.
		this.cambiarMusica(paso.musica);
		if (paso.anuncio) this.opciones.anunciador.decir(paso.anuncio);
		this.opciones.alPaso?.(paso);
		for (const { id, cual, en, siempre } of paso.sonidos) {
			const tocar = () => this.sonido?.tocar(id, cual);
			if (en > 0) this.programar(tocar, en, siempre);
			else tocar();
		}
	}

	private programar(tocar: () => void, en: number, siempre = false) {
		const pendiente = {
			id: this.reloj.poner(() => {
				this.pendientes = this.pendientes.filter((p) => p !== pendiente);
				tocar();
			}, en),
			alSaltar: siempre ? tocar : undefined
		};
		this.pendientes.push(pendiente);
	}

	private cambiarMusica({ momento, fallo, leyendo }: Paso['musica']) {
		if (momento) {
			this.musica.momento = momento;
			this.sonido?.momento(momento);
		}
		if (fallo) this.sonido?.fallo();
		if (leyendo !== undefined && leyendo !== this.musica.leyendo) {
			this.musica.leyendo = leyendo;
			this.sonido?.leyendo(leyendo);
		}
	}

	private alCambiarDePestana = () => {
		if (this.documento?.visibilityState === 'hidden') this.saltar();
	};
}
