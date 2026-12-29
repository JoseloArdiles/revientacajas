// Del diario de sesión a los hechos (plan 6.11.6, «Catálogo de hechos»).
//
// Es lo mismo para las dos cosas que se hacen con ellos: el diario que se exporta para estudiarlo y, solo
// si alguien lo acepta, los datos de uso que se comparten. Aquí se deja fuera casi todo: de una respuesta
// tecleada solo pasa si encajó, y los tiempos, las monedas y los días salen redondeados o en tramos.
//
// Cada `Hecho` tiene la forma que manda `crates/datos-uso`: un campo que no exista no compila.
import type {
	Antiguedad,
	Aspecto,
	Contexto,
	Hecho,
	HechoEnSesion,
	Inicio,
	Intervalo,
	Limites,
	MinutosPartida,
	Noches,
	OfrecerPista,
	Parada,
	Porques,
	ResultadoRueda,
	TipoReto,
	TramoBotin,
	TramoDistritos,
	TramoMonedas
} from '#lib/nucleo/generado/hechos.d.ts';
import type {
	Comienzo,
	Entrada,
	Explicado,
	Foto,
	Sitio
} from '#lib/diario/apuntes.ts';
import type { AjustesDeJuego, MedidaRueda, Seguridad } from '#lib/nucleo/motor.ts';

export const LIMITES: Limites = {
	hechos: 100,
	bytes: 49_152,
	lotes: 300,
	n: 10_000,
	sesiones_por_borrado: 100
};

/**
 * Los avisos de `rustc` que se pueden enviar por su nombre: los mismos que admite `crates/datos-uso` (`LINTS`). Uno de
 * fuera de la lista estropearía el lote entero.
 */
export const LINTS: ReadonlySet<string> = new Set([
	'arithmetic_overflow',
	'dead_code',
	'irrefutable_let_patterns',
	'non_camel_case_types',
	'non_snake_case',
	'overflowing_literals',
	'redundant_semicolons',
	'unconditional_panic',
	'unconditional_recursion',
	'unreachable_code',
	'unreachable_patterns',
	'unused_assignments',
	'unused_imports',
	'unused_mut',
	'unused_must_use',
	'unused_parens',
	'unused_variables'
]);

/** Una rueda respondida a la que le falta el resultado o el porqué. */
interface Respondida {
	medida: MedidaRueda;
	seguridad: Seguridad | undefined;
	tiempo_ms: number;
	lamina_antes: boolean;
	/** Las que se miraron en el Cuaderno: que una fuera la del reto solo se sabe al explicarlo. */
	laminas: ReadonlySet<string>;
	tanteo: boolean;
}

/** Una caja o una ronda, mientras dura. */
interface EnCurso {
	desde: number;
	sitio: Sitio;
	alarmas: number;
	/** Los puestos de las ruedas en las que se pidió alguna pista. */
	con_pista: Set<number>;
	ruedas: number;
	aciertos: number;
	/** Las llaves por repasar, si es el repaso. */
	llaves: number | null;
}

type De<T extends Entrada['que']> = Extract<Entrada, { que: T }>;

/** Convierte una sesión, entrada a entrada. */
export class Proyeccion {
	#n = 0;
	#comienzo: Comienzo | undefined;
	#foto: Foto | undefined;
	#enCurso: EnCurso | undefined;
	#respondida: Respondida | undefined;
	/** Se ha visto la lámina del reto que hay delante, o la de su llave. */
	#laminaAntes = false;
	/** Las del Cuaderno que se han visto con él delante. */
	#laminas = new Set<string>();
	/** Reme se ha ofrecido a explicarlo otra vez y no se sabe aún si se ha querido. */
	#refuerzo = false;
	/** El último H04: a él se refiere la explicación que se cierra después. */
	#ultima: { n: number; reto: string } | undefined;
	#t = 0;
	/** Cuándo se empezó a mirar la rueda que hay delante. */
	#delante = 0;
	#salen: HechoEnSesion[] = [];

	/** Los hechos que salen de una entrada. Casi siempre, ninguno o uno. */
	tras(entrada: Entrada): HechoEnSesion[] {
		this.#t = entrada.t;
		switch (entrada.que) {
			case 'inicio':
				this.#comienzo = entrada.comienzo;
				this.#foto = entrada.foto;
				this.#sale({ tipo: 'inicio', ...inicio(entrada.comienzo, entrada.foto.ajustes) });
				// Una caja que venía a medias de otra sesión: así cada sesión se entiende sola.
				if (!entrada.foto.sitio?.terminada) this.#llegar(entrada.foto.sitio, entrada.foto);
				break;
			case 'accion':
				this.#accion(entrada);
				this.#foto = entrada.foto;
				break;
			case 'plan': {
				const { que: _, t: _t, tiempo_ms, ...plan } = entrada;
				const total = Math.min(plan.pantallas_total, 50);
				const micro = Math.min(plan.micro_total, 50);
				this.#sale({
					tipo: 'plan_del_jefe',
					...plan,
					pantallas_vistas: Math.min(plan.pantallas_vistas, total),
					pantallas_total: total,
					micro_acertadas: Math.min(plan.micro_acertadas, micro),
					micro_total: micro,
					sin_chuleta_acertadas: Math.min(plan.sin_chuleta_acertadas, 2),
					tiempo_s: segundos(tiempo_ms, 1800)
				});
				break;
			}
			case 'explicacion':
				this.#explicacion(entrada);
				break;
			case 'lamina': {
				const { que: _, t: _t, tiempo_ms, de_la_llave, ...lamina } = entrada;
				const { origen } = lamina;
				if (origen === 'reto' || origen === 'rayos_x' || de_la_llave) this.#laminaAntes = true;
				if (origen === 'cuaderno') this.#laminas.add(lamina.guion);
				this.#sale({
					tipo: 'lamina',
					...lamina,
					...pasos(lamina),
					tiempo_s: segundos(tiempo_ms, 1800)
				});
				break;
			}
			case 'pista_ofrecida':
				this.#sale({ tipo: 'ayuda', clase: 'pista_ofrecida', aceptada: entrada.aceptada });
				break;
			case 'taller': {
				const { que: _, t: _t, tiempo_ms, ...taller } = entrada;
				const total = Math.min(taller.pruebas_total, 99);
				this.#sale({
					tipo: 'taller',
					...taller,
					compilaciones: Math.min(taller.compilaciones, 99),
					errores: [...new Set(taller.errores)].filter(esDeLaLista).slice(0, 10),
					pruebas_pasan: Math.min(taller.pruebas_pasan, total),
					pruebas_total: total,
					tiempo_s: segundos(tiempo_ms, 7200)
				});
				break;
			}
			case 'error':
				this.#sale({ tipo: 'error', error: entrada.error, pantalla: entrada.pantalla });
				break;
			case 'arranque':
				this.#sale({
					tipo: 'arranque',
					primera_pantalla_ms: redondear(entrada.ms, 250, 30_000)
				});
				break;
			case 'rechazo':
				break;
		}
		return this.#soltar();
	}

	/** Al acabar la sesión: lo que se había quedado a medias. */
	terminar(): HechoEnSesion[] {
		this.#terminar(false, 0);
		return this.#soltar();
	}

	#soltar(): HechoEnSesion[] {
		const salen = this.#salen;
		this.#salen = [];
		return salen;
	}

	#sale(hecho: Hecho): number {
		this.#n += 1;
		if (this.#n <= LIMITES.n) {
			this.#salen.push({ ...hecho, n: this.#n, t: redondear(this.#t / 1000, 10, 43_200) });
		}
		return this.#n;
	}

	// ---------------------------------------------------------------------------------------------
	// Las acciones
	// ---------------------------------------------------------------------------------------------

	#accion({ accion, eventos, medida, foto }: De<'accion'>): void {
		const antes = this.#foto ?? foto;
		switch (accion.tipo) {
			case 'EmpezarCaja':
				this.#llegar(foto.sitio, antes);
				break;
			case 'EmpezarRonda': {
				const clase = foto.sitio && contextoDe(foto.sitio);
				if (clase === 'prueba_acceso' || clase === 'examen_acceso' || clase === 'revision_jefe') {
					this.#sale({ tipo: 'ayuda', clase, aceptada: true });
				}
				this.#llegar(foto.sitio, antes);
				break;
			}
			case 'Responder':
			case 'NoLoSe':
				if (!medida) break;
				// Si se quedó una sin su porqué, va antes.
				this.#rueda();
				this.#respondida = {
					medida,
					seguridad: (accion.tipo === 'Responder' && accion.seguridad) || undefined,
					tiempo_ms: accion.tipo === 'Responder' ? accion.tiempo_ms : this.#t - this.#delante,
					lamina_antes: this.#laminaAntes,
					laminas: this.#laminas,
					tanteo: eventos.some((e) => e.tipo === 'TanteoDetectado')
				};
				this.#sinLaminas();
				break;
			case 'BajarMarcha':
				this.#sale({ tipo: 'ayuda', clase: 'bajar_marcha', aceptada: accion.aceptar });
				break;
			case 'TerminarRefuerzo':
				if (this.#refuerzo) {
					this.#sale({ tipo: 'ayuda', clase: 'refuerzo_reme', aceptada: true });
				}
				this.#refuerzo = false;
				break;
			case 'CambiarAjustesDeJuego':
				this.#ajustes(antes.ajustes, foto.ajustes);
				break;
			case 'Comprar':
				this.#sale({
					tipo: 'compra',
					cosmetico: accion.cosmetico,
					precio: entre(antes.monedas - foto.monedas, 0, 50_000),
					minutos_partida: minutos((this.#comienzo?.minutos ?? 0) + this.#t / 60_000),
					monedas_tras: monedas(foto.monedas)
				});
				break;
		}
		if (eventos.some((e) => e.tipo === 'ExplicacionLista')) this.#delante = this.#t;
		// La máquina del Tuerto es otro juego: sus alarmas no son de la caja que haya a medias.
		this.#eventos(accion.tipo === 'Maquina' ? eventos.filter(esInsignia) : eventos, foto);
		if (accion.tipo === 'Dejar') this.#terminar(false, 0);
	}

	/** Lo que ha pasado por la acción, en el orden en que se cuenta: la rueda, la alarma, la caja... */
	#eventos(eventos: De<'accion'>['eventos'], foto: Foto): void {
		const explicada = eventos.find((e) => e.tipo === 'ExplicacionLista');
		if (explicada) this.#rueda(explicada);
		if (this.#enCurso && foto.sitio) this.#enCurso.sitio = foto.sitio;

		const caja = this.#enCurso?.sitio.caja ?? undefined;
		const general = eventos.some((e) => e.tipo === 'AlarmaGeneral');
		const botin = eventos.find((e) => e.tipo === 'BotinCobrado');
		for (const evento of eventos) {
			switch (evento.tipo) {
				case 'PilotoEncendido':
				case 'AlarmaClasica': {
					const piloto = evento.tipo === 'PilotoEncendido' ? entre(evento.pilotos, 1, 3) : 1;
					if (this.#enCurso) this.#enCurso.alarmas += 1;
					this.#sale({ tipo: 'alarma', caja, piloto, general, silenciador: false });
					break;
				}
				case 'SilenciadorGastado':
					// Se gasta siempre, pero solo evita algo si la rueda no encaja.
					if (explicada && explicada.veredicto === 'Alarma') {
						const piloto = entre((foto.sitio?.pilotos ?? 0) + 1, 1, 3);
						this.#sale({ tipo: 'alarma', caja, piloto, general: false, silenciador: true });
					}
					break;
				case 'RefuerzoOfrecido':
					this.#rechazarRefuerzo();
					this.#refuerzo = true;
					break;
				case 'CajaAbierta':
				case 'CajaDistritoAbierta':
				case 'RondaTerminada':
					this.#terminar(true, botin ? botin.monedas + botin.prima : 0);
					break;
				case 'PestilloRetirado':
					this.#sale({
						tipo: 'distrito_termina',
						parada: parada(evento.parada),
						pestillo_dorado: evento.dorado,
						blindada: foto.blindadas.includes(evento.parada),
						antiguedad: antiguedad(this.#comienzo?.dias ?? 0)
					});
					break;
				case 'InsigniaConseguida':
					this.#sale({
						tipo: 'insignia',
						logro: evento.logro,
						antiguedad: antiguedad(this.#comienzo?.dias ?? 0)
					});
					break;
			}
		}
	}

	#ajustes(antes: AjustesDeJuego, ahora: AjustesDeJuego): void {
		const cambia = (clave: keyof AjustesDeJuego) => antes[clave] !== ahora[clave];
		const tipo = 'ajuste_de_juego';
		if (cambia('dificultad')) this.#sale({ tipo, clave: 'dificultad', valor: ahora.dificultad });
		if (cambia('ofrecer_pista')) {
			this.#sale({ tipo, clave: 'ofrecer_pista', valor: ofrecerPista(ahora) });
		}
		if (cambia('porques')) this.#sale({ tipo, clave: 'porques', valor: porques(ahora) });
		if (cambia('seguridad')) {
			this.#sale({ tipo, clave: 'preguntar_seguridad', valor: ahora.seguridad });
		}
		if (cambia('limite_repaso')) {
			this.#sale({ tipo, clave: 'limite_repaso', valor: entre(ahora.limite_repaso, 4, 15) });
		}
		const deSiONo = ['ajuste_automatico', 'intercalado', 'repaso_nuevas', 'contrarreloj'] as const;
		for (const clave of deSiONo) {
			if (cambia(clave)) this.#sale({ tipo, clave, valor: ahora[clave] });
		}
	}

	// ---------------------------------------------------------------------------------------------
	// Las cajas y las rondas
	// ---------------------------------------------------------------------------------------------

	#llegar(sitio: Sitio | null, antes: Foto): void {
		// Se puede ir a otra sin haber dejado la de antes.
		this.#terminar(false, 0);
		this.#delante = this.#t;
		this.#sinLaminas();
		if (!sitio) return;
		const contexto = contextoDe(sitio);
		const repasa = contexto === 'repaso';
		this.#enCurso = {
			desde: this.#t,
			sitio,
			alarmas: sitio.pilotos ?? 0,
			con_pista: new Set(),
			ruedas: 0,
			aciertos: 0,
			llaves: repasa ? antes.llaves_del_repaso : null
		};
		this.#sale({
			tipo: 'caja_empieza',
			caja: sitio.caja ?? undefined,
			aspecto: aspecto(sitio),
			contexto,
			repetida: sitio.repetida
		});
		if (repasa) this.#repaso('empieza', this.#enCurso);
	}

	#terminar(abierta: boolean, botin: number): void {
		// Una respuesta a la que no se le llegó a contestar el porqué.
		this.#rueda();
		this.#rechazarRefuerzo();
		const suyo = this.#enCurso;
		if (!suyo) return;
		this.#enCurso = undefined;
		const { sitio } = suyo;
		const total = entre(sitio.total, 1, 50);
		this.#sale({
			tipo: 'caja_termina',
			caja: sitio.caja ?? undefined,
			abierta,
			alineadas: Math.min(sitio.alineadas, total),
			total,
			alarmas: entre(suyo.alarmas, 0, 3),
			ruedas_con_pista: Math.min(suyo.con_pista.size, total),
			botin: tramo(botin, BOTIN),
			marcha_baja: sitio.marcha_baja,
			tiempo_s: segundos(this.#t - suyo.desde, 7200)
		});
		// Un repaso que se deja a medias empieza y no termina: así se cuentan.
		if (abierta && suyo.llaves !== null) this.#repaso('termina', suyo);
	}

	#repaso(fase: 'empieza' | 'termina', suyo: EnCurso): void {
		this.#sale({
			tipo: 'repaso',
			fase,
			llaves: entre(suyo.llaves ?? 0, 0, 50),
			ruedas: entre(fase === 'empieza' ? suyo.sitio.total : suyo.ruedas, 0, 50),
			aciertos: entre(suyo.aciertos, 0, 50),
			tiempo_s: segundos(this.#t - suyo.desde, 3600)
		});
	}

	#rechazarRefuerzo(): void {
		if (this.#refuerzo) this.#sale({ tipo: 'ayuda', clase: 'refuerzo_reme', aceptada: false });
		this.#refuerzo = false;
	}

	// ---------------------------------------------------------------------------------------------
	// Las ruedas
	// ---------------------------------------------------------------------------------------------

	/** Hay otra rueda delante: lo que se mirara antes no era para ella. */
	#sinLaminas(): void {
		this.#laminaAntes = false;
		this.#laminas = new Set();
	}

	/** Cuenta la rueda que se había respondido. Sin `explicada`, es que encajó y faltaba el porqué. */
	#rueda(explicada?: Explicado): void {
		const suya = this.#respondida;
		if (!suya) return;
		this.#respondida = undefined;
		const { medida } = suya;
		const resultado = explicada ? RESULTADOS[explicada.veredicto] : 'acierto';
		const { eleccion } = medida;
		const cabe = eleccion && eleccion.length <= 16 && eleccion.every((p) => p <= 63);
		const n = this.#sale({
			tipo: 'rueda',
			reto: medida.reto,
			revision: entre(medida.revision, 1, 999),
			tipo_reto: TIPOS[medida.tipo],
			nivel: medida.nivel,
			caja: medida.caja ?? undefined,
			posicion: entre(medida.posicion, 1, 50),
			total: entre(medida.total, 1, 50),
			intercalada: medida.intercalada,
			vez: entre(medida.vez, 1, 9),
			vuelve: medida.vuelve,
			visto_hace: vistoHace(medida.visto_hace),
			resultado,
			eleccion: cabe ? eleccion : undefined,
			malentendido: explicada?.malentendido ?? undefined,
			porque: porque(explicada?.porque),
			seguridad: suya.seguridad,
			pista: entre(medida.pista, 0, 3),
			estetoscopio_gratis: medida.estetoscopio_gratis,
			silenciador: medida.silenciador,
			lamina_antes: suya.lamina_antes || (!!explicada?.guion && suya.laminas.has(explicada.guion)),
			modo_respuesta: medida.modo ? MODOS[medida.modo] : undefined,
			tiempo_s: segundos(suya.tiempo_ms, 900),
			tanteo: suya.tanteo,
			leitner: medida.leitner === null ? undefined : entre(medida.leitner, 0, 5),
			intervalo: medida.intervalo ? tramo(medida.intervalo, INTERVALOS) : undefined
		});
		this.#ultima = { n, reto: medida.reto };
		if (!this.#enCurso) return;
		this.#enCurso.ruedas += 1;
		if (resultado === 'acierto') this.#enCurso.aciertos += 1;
		if (medida.pista > 0) this.#enCurso.con_pista.add(medida.posicion);
	}

	#explicacion(entrada: De<'explicacion'>): void {
		this.#delante = this.#t;
		this.#sinLaminas();
		if (this.#ultima?.reto !== entrada.reto) return;
		this.#sale({
			tipo: 'explicacion',
			rueda: this.#ultima.n,
			ficha: entrada.ficha,
			// Cerrarla en un segundo no es leer cero segundos redondeando: es no leerla.
			ficha_s: entrada.ficha_ms < 3000 ? 0 : Math.max(5, segundos(entrada.ficha_ms, 600)),
			guion: entrada.guion,
			...pasos(entrada),
			mensaje_original: entrada.mensaje_original,
			inspectora: entrada.inspectora
		});
	}
}

// -------------------------------------------------------------------------------------------------
// Tramos, redondeos y nombres
// -------------------------------------------------------------------------------------------------

/** Al múltiplo de `paso` más cercano, sin pasar del tope: como `Redondeado` en `crates/datos-uso`. */
function redondear(valor: number, paso: number, tope: number): number {
	const redondo = Math.round(Math.max(0, valor) / paso) * paso;
	return Math.min(redondo, Math.floor(tope / paso) * paso);
}

/** El servidor no admite más de 50, ni haber visto más de los que hay. */
function pasos({ pasos_vistos, pasos_total }: { pasos_vistos: number; pasos_total: number }) {
	const total = Math.min(pasos_total, 50);
	return { pasos_vistos: Math.min(pasos_vistos, total), pasos_total: total };
}

const esDeLaLista = (error: string) => /^E\d{4}$/.test(error) || LINTS.has(error);

const segundos = (ms: number, tope: number) => redondear(ms / 1000, 5, tope);

const entre = (valor: number, minimo: number, maximo: number) =>
	Math.min(Math.max(Math.round(valor), minimo), maximo);

/** El nombre del primer tramo que llega hasta `valor`. El último llega hasta donde haga falta. */
function tramo<T extends string>(valor: number, tramos: readonly (readonly [number, T])[]): T {
	const suyo = tramos.find(([hasta]) => valor <= hasta) ?? tramos.at(-1)!;
	return suyo[1];
}

const BOTIN: readonly (readonly [number, TramoBotin])[] = [
	[0, '0'],
	[49, '1-49'],
	[99, '50-99'],
	[199, '100-199'],
	[Infinity, '200_mas']
];
const INTERVALOS: readonly (readonly [number, Intervalo])[] = [
	[1, '1'],
	[3, '2-3'],
	[6, '4-6'],
	[13, '7-13'],
	[29, '14-29'],
	[Infinity, '30_mas']
];
const MINUTOS: readonly (readonly [number, MinutosPartida])[] = [
	[30, '0-30'],
	[60, '31-60'],
	[90, '61-90'],
	[180, '91-180'],
	[Infinity, 'mas_180']
];
const MONEDAS: readonly (readonly [number, TramoMonedas])[] = [
	[999, '0-999'],
	[2999, '1000-2999'],
	[Infinity, '3000_mas']
];
const NOCHES: readonly (readonly [number, Noches])[] = [
	[1, '1'],
	[3, '2-3'],
	[7, '4-7'],
	[15, '8-15'],
	[30, '16-30'],
	[Infinity, 'mas_30']
];
const DISTRITOS: readonly (readonly [number, TramoDistritos])[] = [
	[0, '0'],
	[2, '1-2'],
	[6, '3-6'],
	[11, '7-11'],
	[Infinity, '12-15']
];
/** Por el día que es: el primero es 1. */
const DIAS: readonly (readonly [number, Antiguedad])[] = [
	[1, 'hoy'],
	[7, '2-7'],
	[30, '8-30'],
	[90, '31-90'],
	[Infinity, 'mas_90']
];

const esInsignia = (evento: De<'accion'>['eventos'][number]) => evento.tipo === 'InsigniaConseguida';
const minutos = (cuantos: number) => tramo(Math.floor(cuantos), MINUTOS);
const monedas = (cuantas: number) => tramo(cuantas, MONEDAS);
const antiguedad = (dias: number) => tramo(dias + 1, DIAS);
const parada = (cual: number | 'banco') => String(cual) as Parada;
const vistoHace = (dias: number | null) =>
	dias === null ? 'nunca' : dias < 14 ? 'menos_14' : 'mas_14';
const porque = (bien: boolean | null | undefined) =>
	bien === null || bien === undefined ? undefined : bien ? 'acierto' : 'fallo';

const RESULTADOS: Record<Explicado['veredicto'], ResultadoRueda> = {
	Abierta: 'acierto',
	AbiertaConNota: 'acierto',
	Casi: 'casi',
	Alarma: 'fallo',
	Desconocida: 'desconocida',
	NoLoSe: 'no_lo_se'
};

const TIPOS: Record<MedidaRueda['tipo'], TipoReto> = {
	opcion_multiple: 'T01',
	predecir_salida: 'T02',
	compila: 'T03',
	rellenar_hueco: 'T04',
	ordenar_lineas: 'T05',
	arreglar_error: 'T06',
	elegir_tipo: 'T07',
	encontrar_bug: 'T08',
	completar_match: 'T09',
	traza: 'T10',
	leer_ficha: 'T11',
	senalar: 'T12',
	escribir_codigo: 'T13'
};

const MODOS = { Elegir: 'fichas', Escribir: 'teclado' } as const;

const CONTEXTOS: Record<NonNullable<Sitio['ronda']>['tipo'], Contexto> = {
	Repaso: 'repaso',
	PuestaAlDia: 'repaso',
	GolpeDelDia: 'golpe_del_dia',
	Practica: 'mesa_de_trabajo',
	PracticaDeParada: 'mesa_de_trabajo',
	Contrarreloj: 'ronda_del_sereno',
	Revision: 'revision_jefe',
	PruebaDeAcceso: 'prueba_acceso',
	ExamenDeAcceso: 'examen_acceso'
};
const contextoDe = ({ ronda }: Sitio): Contexto => (ronda ? CONTEXTOS[ronda.tipo] : 'golpe');

function aspecto({ clase }: Sitio): Aspecto | undefined {
	switch (clase) {
		case 'Hucha':
			return 'hucha';
		case 'CajaFuerte':
			return 'caja_fuerte';
		case 'CajaBlindada':
			return 'caja_blindada';
		case 'Sala':
		case 'Distrito':
			return 'caja_distrito';
		default:
			return undefined;
	}
}

/** Con «según la dificultad», lo que hace la dificultad (`AjustesDeJuego::oferta` en el núcleo). */
function ofrecerPista(ajustes: AjustesDeJuego): OfrecerPista {
	const segunDificultad = { aprendiz: 'tras_1', oficial: 'tras_2', maestro: 'nunca' } as const;
	switch (ajustes.ofrecer_pista) {
		case 'nunca':
			return 'nunca';
		case 'normal':
			return 'tras_2';
		case 'pronto':
			return 'tras_1';
		case 'segun_dificultad':
			return segunDificultad[ajustes.dificultad];
	}
}

const porques = (ajustes: AjustesDeJuego): Porques =>
	ajustes.porques === 'solo_nuevos' ? 'nuevos' : ajustes.porques;

function inicio(comienzo: Comienzo, ajustes: AjustesDeJuego): Inicio {
	const { ancho, ausencia } = comienzo;
	return {
		pantalla: ancho < 768 ? 'estrecha' : ancho < 1280 ? 'media' : 'ancha',
		dificultad: ajustes.dificultad,
		ajuste_automatico: ajustes.ajuste_automatico,
		ofrecer_pista: ofrecerPista(ajustes),
		preguntar_seguridad: ajustes.seguridad,
		porques: porques(ajustes),
		prologo_terminado: comienzo.prologo,
		distritos_terminados: tramo(comienzo.distritos, DISTRITOS),
		antiguedad: antiguedad(comienzo.dias),
		ausencia:
			ausencia === null
				? 'primera'
				: ausencia === 0
					? '0'
					: ausencia === 1
						? '1'
						: ausencia <= 7
							? '2-7'
							: ausencia <= 30
								? '8-30'
								: 'mas_30',
		noches: tramo(comienzo.noches, NOCHES)
	};
}
