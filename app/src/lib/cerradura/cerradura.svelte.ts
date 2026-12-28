// Lo que va pasando en una caja con ruedas: por dónde va la rueda, lo que se ha contestado y lo que se enseña.
//
// El núcleo va siempre por delante: al contestar ya sabe cuál es la rueda siguiente. La pantalla no la cambia
// hasta que se pulsa «Siguiente rueda», así que aquí se guarda una foto de la que se está mirando (`foto`), y
// el director va poniendo al día lo de alrededor (`visto`) a la vez que lo cuenta.
import { anunciador } from '#lib/director/anunciador.ts';
import { Director } from '#lib/director/director.ts';
import { hayQueLeerLaPuerta, momentoDe, puesta, type Paso } from '#lib/director/puesta.ts';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import { cambiarSeccion, seccion } from '#lib/estado/documento.ts';
import { juego } from '#lib/estado/juego.svelte.ts';
import { sonido } from '#lib/estado/sonido.svelte.ts';
import {
	minutosAhora,
	type Accion,
	type CajaEnJuego,
	type Evento,
	type Explicacion,
	type Respuesta,
	type Resultado,
	type Seguridad,
	type VistaCerradura,
	type VistaPartida,
	type VistaRueda
} from '#lib/nucleo/motor.ts';
import { conElTaller } from '#lib/nucleo/responder.ts';
import { enLaMesa } from '#lib/ronda/rondas.ts';
import * as textos from '#lib/textos.ts';

/** El oficio que da una rueda por sí sola. */
const DE_UNA_RUEDA: Extract<Evento, { tipo: 'OficioSube' }>['motivo'][] = ['rueda', 'rueda_de_repaso', 'rueda_de_practica'];

/** La cerradura de una caja con ruedas. La taquilla de la estación tiene la suya, y su propia pantalla. */
export type ConRuedas = Extract<VistaCerradura, { tipo: 'Ruedas' }>;

/** «Dígame por qué» va entre la respuesta y el resultado, y no sale siempre. */
export type Fase = 'pregunta' | 'porque' | 'resultado' | 'abriendo';

/** Lo que ha salido al probar. */
export interface Golpe {
	explicacion: Explicacion;
	/** `null`: «No lo sé todavía». */
	respuesta: Respuesta | null;
	eventos: Evento[];
	antes: VistaPartida;
	despues: VistaPartida;
}

/** Lo de alrededor de la pregunta: cambia a la vez que se cuenta, y no de golpe. */
interface Visto {
	ruedas: VistaRueda[];
	pilotos: number | null;
	bolsa: number;
	monedas: number;
	/** Los latidos del último piloto. */
	late: number;
}

/** Lo que se espera, en milisegundos, antes de que se oiga leer al Escribano. */
const TARDA_EN_LEER = 250;

export class ControlDeCerradura {
	foto = $state.raw() as ConRuedas;
	caja = $state.raw() as CajaEnJuego;
	fase = $state<Fase>('pregunta');
	visto = $state.raw() as Visto;
	golpe = $state.raw<Golpe | undefined>();
	/** Las razones entre las que elegir, cuando el Escribano pregunta por qué. */
	razones = $state.raw<string[]>([]);
	/** Cambia con cada pregunta: la misma rueda puede volver, y hay que empezarla en limpio. */
	vez = $state(0);
	/** El núcleo (o el taller) está contestando. */
	ocupado = $state(false);
	/** Por qué no se ha podido hacer lo último, en español. */
	error = $state('');
	/** Lo que se ofrece sin que se pida: una pista. */
	ofrecePista = $state(false);
	/** Las ruedas que han encajado desde que se entró: en la mesa de trabajo no hay un total. */
	encajadas = $state(0);
	/** La última ya no ha dado oficio: en la mesa de trabajo, lo que se practica tiene un tope al día. */
	sinOficio = $state(false);
	/** La caja ya está abierta, pero en la puerta hay algo que leer: se sigue cuando se pida. */
	esperaALeerla = $state(false);

	/** Lo que valía la rueda sin pistas: el núcleo solo dice lo que vale ahora. */
	valia: number | undefined;
	/** Lo último que se ha contestado. Si una rueda se retoma en «Dígame por qué», ya está desde el principio. */
	respuesta: Respuesta | null = null;

	private director: Director;
	private sonido = sonido.deUnaCaja();
	private alAbrirse: () => void;
	private alCambiarDeRueda: () => void;
	/** Los fallos en cada puesto, para saber cuándo ofrecer una pista. */
	private fallos = new Map<number, number>();
	private reloj: ReturnType<typeof setTimeout> | undefined;
	/** Ya se ha pedido seguir, aunque la puerta no hubiera acabado de abrirse. */
	private leida = false;
	/** Cuándo empezó a verse la pregunta y cuánto ha estado en pausa, en milisegundos. */
	private desde = 0;
	private pausada: number | undefined;

	/** `alAbrirse`: ya se ha visto abrirse la caja. `alCambiarDeRueda`: hay una pregunta nueva. */
	constructor(avisos: { alAbrirse: () => void; alCambiarDeRueda: () => void }) {
		this.alAbrirse = avisos.alAbrirse;
		this.alCambiarDeRueda = avisos.alCambiarDeRueda;
		this.director = new Director({
			anunciador: anunciador(),
			alPaso: (paso) => this.ensenar(paso),
			alAcabar: () => this.acabar(),
			sonido: this.sonido
		});
		this.empezar();
		if (juego.vista) this.director.cambiarDeSitio(momentoDe(juego.vista));
	}

	/** La pantalla se va. */
	cerrar(): void {
		clearTimeout(this.reloj);
		// Cerrar el director acaba lo que quede: si se estaba abriendo la caja, ya no hay que ir a su resumen.
		if (this.fase === 'abriendo') this.fase = 'resultado';
		this.director.cerrar();
		this.sonido.soltar();
	}

	/** Lo último que ha dicho el núcleo de esta caja: puede ir una rueda por delante de la foto. */
	private get actual(): ConRuedas | undefined {
		const cerradura = juego.vista?.en_juego?.cerradura;
		return cerradura?.tipo === 'Ruedas' ? cerradura : undefined;
	}

	/** Todas las ruedas están alineadas: queda girar la manivela. */
	get lista(): boolean {
		return juego.vista?.en_juego?.abierta ?? false;
	}

	/** Reme propone seguir con una marcha menos. */
	get ofreceMarcha(): boolean {
		return this.actual?.marcha === 'ofrecida';
	}

	/** Pone la rueda que toca, en limpio. */
	private empezar() {
		const vista = juego.vista;
		const foto = this.actual;
		if (!vista?.en_juego || !foto) return;
		this.foto = foto;
		this.caja = vista.en_juego;
		this.golpe = undefined;
		this.respuesta = foto.turno.porque && foto.reto ? loContestado(foto.reto.id) : null;
		this.error = '';
		this.razones = foto.turno.porque ?? [];
		this.fase = foto.turno.porque ? 'porque' : 'pregunta';
		this.visto = this.loQueSeVe(vista, foto);
		this.valia = foto.tuerto?.abiertas.length === 0 ? foto.tuerto.siguiente?.de : undefined;
		this.vez += 1;
		this.desde = performance.now();
		this.pausada = undefined;
		this.esperarParaOfrecer();
	}

	private loQueSeVe(vista: VistaPartida, { ruedas, pilotos, bolsa }: ConRuedas): Visto {
		return { ruedas, pilotos, bolsa, monedas: vista.monedas, late: 0 };
	}

	// --- Lo que se puede hacer ------------------------------------------------------------------------

	async probar(respuesta: Respuesta, seguridad: Seguridad | null): Promise<void> {
		const reto = this.foto.reto;
		// Compilar lo escrito tarda: lo que se pulse mientras no puede cambiar lo que ya se está probando.
		if (!reto || this.fase !== 'pregunta' || this.ocupado) return;
		this.respuesta = respuesta;
		const tiempo_ms = Math.round(performance.now() - this.desde);
		await this.hacer(() =>
			conElTaller(juego.motor, { tipo: 'Responder', reto: reto.id, respuesta, seguridad, tiempo_ms })
		);
	}

	async noLoSe(): Promise<void> {
		const reto = this.foto.reto;
		if (!reto || this.fase !== 'pregunta' || this.ocupado) return;
		this.respuesta = null;
		await this.hacer({ tipo: 'NoLoSe', reto: reto.id });
	}

	async responderPorque(razon: number): Promise<void> {
		const reto = this.foto.reto;
		if (!reto || this.fase !== 'porque') return;
		await this.hacer({ tipo: 'ResponderPorque', reto: reto.id, razon });
	}

	async pedirPista(): Promise<void> {
		const reto = this.foto.reto;
		if (!reto || this.fase !== 'pregunta') return;
		this.ofrecePista = false;
		await this.hacer({ tipo: 'PedirPista', reto: reto.id });
	}

	/** El del carrito: sale del monedero, no de lo que da la rueda. */
	async comprarSilenciador(): Promise<void> {
		await this.hacer({ tipo: 'ComprarSilenciador' });
		if (this.error || !juego.vista) return;
		this.visto = { ...this.visto, monedas: juego.vista.monedas };
		anunciador().decir('Silenciador comprado.');
	}

	/** Se pone antes de probar, y vale para esta combinación. */
	async ponerSilenciador(): Promise<void> {
		const caja = this.caja.caja;
		if (!caja || this.fase !== 'pregunta') return;
		await this.hacer({ tipo: 'PonerSilenciador', caja: caja.id });
		if (!this.error) anunciador().decir('Silenciador puesto.');
	}

	async bajarMarcha(aceptar: boolean): Promise<void> {
		const caja = this.caja.caja;
		if (caja) await this.hacer({ tipo: 'BajarMarcha', caja: caja.id, aceptar });
	}

	/** «Siguiente rueda». Si había un refuerzo de Reme, ya se ha leído. */
	async siguiente(): Promise<void> {
		if (this.fase !== 'resultado' || this.lista) return;
		const refuerzo = this.golpe?.eventos.find((e) => e.tipo === 'RefuerzoOfrecido');
		if (refuerzo) await this.hacer({ tipo: 'TerminarRefuerzo', concepto: refuerzo.concepto });
		this.director.cerrarExplicacion();
		this.empezar();
		const { rueda, ruedas } = this.foto;
		if (rueda) {
			// En la mesa de trabajo no hay un total que contar.
			const cual = enLaMesa(juego.vista?.en_juego?.ronda) ? 'Otra rueda' : textos.rueda(rueda, ruedas.length);
			anunciador().decir(`${cual}.`);
		}
		this.alCambiarDeRueda();
	}

	/** Las rondas, menos el golpe del día, acaban sin abrir ninguna caja: se pasa a su resumen. */
	terminar(): void {
		if (this.fase !== 'resultado' || !this.lista) return;
		this.director.terminar();
		this.alAbrirse();
	}

	/** «Girar la manivela». */
	girar(): void {
		if (this.fase !== 'resultado' || !this.lista) return;
		// Si aún se está contando la última rueda, se acaba de golpe.
		this.director.saltar();
		this.fase = 'abriendo';
		this.director.girarLaManivela();
	}

	saltarLaApertura(): void {
		this.leida = true;
		if (this.esperaALeerla) this.alAbrirse();
		else this.director.terminar();
	}

	/** El tiempo de pensar no corre con la pausa abierta. */
	pausar(si: boolean): void {
		if (si) this.pausada ??= performance.now();
		else if (this.pausada !== undefined) {
			this.desde += performance.now() - this.pausada;
			this.pausada = undefined;
		}
		if (si) clearTimeout(this.reloj);
		else this.esperarParaOfrecer();
	}

	// --- Por dentro -----------------------------------------------------------------------------------

	private async hacer(que: Accion | (() => Promise<Accion>)): Promise<void> {
		const antes = juego.vista;
		if (this.ocupado || !antes) return;
		this.ocupado = true;
		this.error = '';
		// Si hay que compilar, se oye leer al Escribano. En la web contesta al momento, y no llega a empezar.
		let dejarDeLeer = () => {};
		const lee = setTimeout(() => (dejarDeLeer = sonido.bucle('escribano_lee')), TARDA_EN_LEER);
		try {
			const accion = typeof que === 'function' ? await que() : que;
			this.tras(antes, await juego.jugar(accion));
		} catch (e) {
			console.error(e);
			this.error = e instanceof Error ? e.message : String(e);
		} finally {
			clearTimeout(lee);
			dejarDeLeer();
			this.ocupado = false;
		}
	}

	private tras(antes: VistaPartida, { eventos, vista: despues }: Resultado) {
		clearTimeout(this.reloj);
		const lista = eventos.find((e) => e.tipo === 'ExplicacionLista');
		const porque = eventos.find((e) => e.tipo === 'PreguntaPorque');
		if (eventos.some((e) => e.tipo === 'RuedaAlineada')) {
			this.encajadas += 1;
			this.sinOficio = !eventos.some((e) => e.tipo === 'OficioSube' && DE_UNA_RUEDA.includes(e.motivo));
		}
		if (lista) {
			const { explicacion } = lista;
			this.golpe = { explicacion, respuesta: this.respuesta, eventos, antes, despues };
			this.fase = 'resultado';
			this.contarElFallo(explicacion);
		} else if (porque) {
			this.razones = porque.razones;
			this.fase = 'porque';
			recordarLoContestado(porque.reto, this.respuesta);
		} else if (this.fase === 'pregunta' && this.actual) {
			// Una pista: la rueda es la misma, con algo más que enseñar.
			this.foto = this.actual;
		}
		this.director.encolar(
			puesta({
				eventos,
				antes,
				despues,
				movimiento: ajustes.resuelto?.movimiento ?? 'completo',
				ajusteApertura: ajustes.valores.apertura,
				sonido: ajustes.sonido,
				insignias: () => juego.motor.estuche()
			})
		);
	}

	/** El director va por este paso: se pone al día lo que cuenta. */
	private ensenar({ evento }: Paso) {
		const despues = juego.vista;
		const nueva = this.actual;
		if (!despues || !nueva) return;
		// La rueda siguiente ya está en juego para el núcleo, pero aún no se ha pasado a ella.
		const ruedas = nueva.ruedas.map((r) =>
			r.estado === 'EnJuego' ? ({ estado: 'PorJugar' } as const) : r
		);
		if (evento.tipo === 'RuedaAlineada' || evento.tipo === 'RuedaEnEspera') {
			this.visto = { ...this.visto, ruedas };
		} else if (evento.tipo === 'PilotoEncendido') {
			this.visto = { ...this.visto, pilotos: evento.pilotos, late: 2 };
		} else if (evento.tipo === 'AlarmaGeneral') {
			this.visto = { ...this.visto, bolsa: nueva.bolsa, late: 3 };
		} else if (evento.tipo === 'BotinALaBolsa') {
			this.visto = { ...this.visto, bolsa: nueva.bolsa };
		} else if (evento.tipo === 'BotinCobrado') {
			this.visto = { ...this.visto, bolsa: 0, monedas: despues.monedas };
		}
	}

	private acabar() {
		if (this.fase !== 'abriendo') return;
		const hayQueLeer = hayQueLeerLaPuerta({
			eventos: this.golpe?.eventos ?? [],
			movimiento: ajustes.resuelto?.movimiento ?? 'completo',
			ajusteApertura: ajustes.valores.apertura
		});
		if (hayQueLeer && !this.leida) this.esperaALeerla = true;
		else this.alAbrirse();
	}

	private contarElFallo({ veredicto }: Explicacion) {
		const { rueda } = this.foto;
		if (rueda === null || !['Alarma', 'Casi', 'NoLoSe'].includes(veredicto)) return;
		this.fallos.set(rueda, (this.fallos.get(rueda) ?? 0) + 1);
	}

	/** Pasado un rato, o tras varios fallos en el mismo puesto, se ofrece una pista. Nunca se abre sola. */
	private esperarParaOfrecer() {
		clearTimeout(this.reloj);
		this.ofrecePista = false;
		const { tuerto, rueda } = this.foto;
		if (this.fase !== 'pregunta' || !tuerto?.ofrecer || !tuerto.siguiente) return;
		const { fallos, segundos } = tuerto.ofrecer;
		if ((this.fallos.get(rueda ?? 0) ?? 0) >= fallos) this.ofrecePista = true;
		else {
			const lleva = performance.now() - this.desde;
			this.reloj = setTimeout(() => (this.ofrecePista = true), Math.max(0, segundos * 1000 - lleva));
		}
	}
}

// --- «Dígame por qué», al recargar --------------------------------------------------------------------

// El núcleo guarda que falta decir por qué, pero no cuenta a la pantalla qué se eligió. Se apunta aquí para que siga
// marcado si se recarga o se sale y se vuelve.
const CONTESTADO = 'contestado_sin_porque';

function recordarLoContestado(reto: string, respuesta: Respuesta | null): void {
	if (ajustes.activa) cambiarSeccion(ajustes.activa, 'juego', { [CONTESTADO]: { reto, respuesta } });
}

function loContestado(reto: string): Respuesta | null {
	if (!ajustes.activa) return null;
	const ultimo = seccion(ajustes.activa, 'juego')[CONTESTADO] as { reto: string; respuesta: Respuesta | null } | undefined;
	return ultimo?.reto === reto ? ultimo.respuesta : null;
}

/** ¿Sale gratis la pista siguiente? El estetoscopio, tras un rato pensando. */
export const pistaGratis = (foto: ConRuedas): boolean => {
	const siguiente = foto.tuerto?.siguiente;
	if (!siguiente) return false;
	return (
		siguiente.coste === 0 ||
		(siguiente.gratis_desde !== null && minutosAhora() >= siguiente.gratis_desde)
	);
};
