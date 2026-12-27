// Lo que solo sabe la pantalla, contado para el diario: cuánto se mira una lámina, cómo se lee el plan del Jefe, si
// se quiere la pista que se ofrece y cómo va un reto del taller.
//
// Aquí se cuenta sin saber nada de la pantalla: eso está en `pantallas.svelte.ts`. Los tiempos van en milisegundos y
// sin redondear, porque el diario no sale del equipo; de lo que se comparte se encarga `datos-uso/proyeccion.ts`.
import type { OrigenLamina, Parada, ResultadoTaller } from '#lib/nucleo/generado/hechos.d.ts';
import type { ResultadoPropia, ResultadoPrueba } from '#lib/nucleo/generado/taller.d.ts';
import type { Diario } from './diario.ts';

type Reloj = () => number;
const reloj: Reloj = () => performance.now();

// -------------------------------------------------------------------------------------------------
// Las láminas
// -------------------------------------------------------------------------------------------------

export interface Lamina {
	guion: string;
	/** Los pasos que se enseñan: antes de contestar, solo hasta donde no se da la respuesta. */
	pasos: number;
	/** Los que ya se han visto. Crece mientras se mira. */
	vistos: ReadonlySet<number>;
}

/** Se empieza a mirar una lámina fuera del resultado. Devuelve cómo decir que se ha dejado. */
export function mirarLamina(
	diario: Diario,
	{ guion, pasos, vistos }: Lamina,
	origen: OrigenLamina,
	esDeLaLlave: () => boolean = () => false,
	ahora = reloj
): () => void {
	const desde = ahora();
	return diario.mirar(() => ({
		que: 'lamina',
		guion,
		origen,
		pasos_vistos: vistos.size,
		pasos_total: pasos,
		hasta_el_final: vistos.has(pasos),
		tiempo_ms: Math.round(ahora() - desde),
		...(origen === 'cuaderno' && { de_la_llave: esDeLaLlave() })
	}));
}

/** Lo visto de una lámina, aunque se haya abierto varias veces. Si se han abierto varias, manda la última. */
export function loVisto(abiertas: readonly Lamina[]): Lamina | undefined {
	const ultima = abiertas.at(-1);
	if (!ultima) return undefined;
	const suyas = abiertas.filter((l) => l.guion === ultima.guion);
	return { ...ultima, vistos: new Set(suyas.flatMap((l) => [...l.vistos])) };
}

// -------------------------------------------------------------------------------------------------
// El plan del Jefe
// -------------------------------------------------------------------------------------------------

/** Lo que hace falta de un plan para contarlo. */
export interface PlanPorLeer {
	pantallas: readonly { bloques: readonly { tipo: string }[] }[];
	sin_chuleta: readonly string[];
}

export class LecturaDelPlan {
	/** Se ha salido por «Saltar el plan». */
	saltado = false;
	/** Se ha terminado de leer: se apunta. */
	readonly cerrar: () => void;
	readonly #paginas = new Set<number>();
	/** La primera respuesta a cada pregunta. Al repetirla ya se ha visto la solución. */
	readonly #preguntas = new Map<string, boolean>();

	constructor(diario: Diario, parada: Parada, plan: PlanPorLeer, ahora = reloj) {
		const desde = ahora();
		const bloques = plan.pantallas.flatMap((p) => p.bloques);
		const bien = (lasDelFinal: boolean) =>
			[...this.#preguntas].filter(([id, si]) => si && plan.sin_chuleta.includes(id) === lasDelFinal);
		this.cerrar = diario.mirar(() => ({
			que: 'plan',
			parada,
			pantallas_vistas: this.#paginas.size,
			pantallas_total: plan.pantallas.length + plan.sin_chuleta.length,
			micro_acertadas: bien(false).length,
			micro_total: bloques.filter((b) => b.tipo === 'Pregunta').length,
			sin_chuleta_acertadas: bien(true).length,
			saltado: this.saltado,
			tiempo_ms: Math.round(ahora() - desde)
		}));
	}

	pagina(cual: number): void {
		this.#paginas.add(cual);
	}

	contestada(reto: string, bien: boolean): void {
		if (!this.#preguntas.has(reto)) this.#preguntas.set(reto, bien);
	}
}

// -------------------------------------------------------------------------------------------------
// La pista que se ofrece
// -------------------------------------------------------------------------------------------------

/**
 * «¿Te vendría bien una pista?», una vez por rueda: se acepta si después se miran las pistas. No basta con ver qué
 * botón se pulsa, porque la oferta también se quita al poner la pausa y vuelve al seguir.
 */
export class OfertaDePista {
	#vez: number | undefined;
	#aceptada = false;
	#cerrar: (() => void) | undefined;

	/** Cada vez que cambia algo. `vez`: el número de la pregunta que hay delante. */
	mirar(diario: Diario, vez: number, ofrecida: boolean, conPistas: boolean): void {
		if (vez !== this.#vez) {
			this.cerrar();
			this.#vez = vez;
			this.#cerrar = undefined;
		}
		if (ofrecida && !conPistas && !this.#cerrar) {
			this.#aceptada = false;
			this.#cerrar = diario.mirar(() => ({ que: 'pista_ofrecida', aceptada: this.#aceptada }));
		}
		if (conPistas && this.#cerrar) {
			this.#aceptada = true;
			this.cerrar();
		}
	}

	/** Se deja la rueda. Si ya estaba apuntada, no hace nada. */
	cerrar(): void {
		this.#cerrar?.();
	}
}

// -------------------------------------------------------------------------------------------------
// El taller
// -------------------------------------------------------------------------------------------------

type Limite = Extract<ResultadoTaller, `limite_${string}`>;

/** Cualquier informe del taller, con lo único que se mira de él: nunca el código ni lo que dicen los mensajes. */
export interface InformeDelTaller {
	error?: string | null;
	diagnosticos?: readonly { codigo?: string | null }[];
	pruebas?: readonly { resultado: ResultadoPrueba }[];
	propias?: readonly { resultado: ResultadoPropia }[];
	atraco?: { fin: { tipo: string } } | null;
	ejecucion?: { fin: { tipo: string } } | null;
	/** El de unas pruebas propias va dentro de otro. */
	informe?: InformeDelTaller;
}

/** Así empieza lo que dice el taller cuando la compilación se alarga (`Fallo::SinTiempo` en `crates/taller`). */
export const COMPILACION_LARGA = 'La compilación pasó de';

const LIMITES: Record<string, Limite> = {
	SinTiempo: 'limite_tiempo',
	sin_tiempo: 'limite_tiempo',
	SinMemoria: 'limite_memoria',
	sin_memoria: 'limite_memoria',
	SalidaDemasiadoLarga: 'limite_salida',
	salida_demasiado_larga: 'limite_salida'
};

/** Con qué límite del taller ha chocado lo que se acaba de compilar o ejecutar. */
export function limiteDe(informe: InformeDelTaller): Limite | undefined {
	if (informe.error?.startsWith(COMPILACION_LARGA)) return 'limite_tiempo';
	const propias = (informe.propias ?? []).map(({ resultado }) =>
		resultado.tipo === 'Cortada' ? resultado.causa : resultado
	);
	const finales = [
		...(informe.pruebas ?? []).map((p) => p.resultado),
		...propias,
		...(informe.atraco ? [informe.atraco.fin] : []),
		...(informe.ejecucion ? [informe.ejecucion.fin] : [])
	];
	const suyo = finales.flatMap(({ tipo }) => LIMITES[tipo] ?? [])[0];
	return suyo ?? (informe.informe && limiteDe(informe.informe));
}

/** El error del sistema que se enseña con él (plan 4.11.6): compilación larga, programa sin fin o memoria y salida. */
export function errorDelTaller(informe: InformeDelTaller): 'P28-9' | 'P28-10' | 'P28-11' | undefined {
	const limite = limiteDe(informe);
	if (!limite) return undefined;
	if (limite !== 'limite_tiempo') return 'P28-11';
	const larga = [informe, informe.informe].some((i) => i?.error?.startsWith(COMPILACION_LARGA));
	return larga ? 'P28-9' : 'P28-10';
}

/** Un reto de código de verdad, desde que se abre hasta que se deja. */
export class RetoDelTaller {
	/** Se deja el reto: se apunta. */
	readonly cerrar: () => void;
	#compilaciones = 0;
	#pasan = 0;
	#total: number;
	#resultado: ResultadoTaller = 'dejado';
	readonly #errores = new Set<string>();

	/** `pruebas`: las que tiene el reto, a la vista o no. */
	constructor(diario: Diario, reto: string, pruebas: number, ahora = reloj) {
		const desde = ahora();
		this.#total = pruebas;
		this.cerrar = diario.mirar(() => ({
			que: 'taller',
			reto,
			compilaciones: this.#compilaciones,
			errores: [...this.#errores],
			pruebas_pasan: this.#pasan,
			pruebas_total: this.#total,
			resultado: this.#resultado,
			tiempo_ms: Math.round(ahora() - desde)
		}));
	}

	/** Lo que ha dicho el taller. Parar a mitad no cuenta: no ha llegado a decir nada. */
	compilado(informe: InformeDelTaller & { parado: boolean; superado: boolean }): void {
		if (informe.parado) return;
		this.#compilaciones += 1;
		for (const { codigo } of informe.diagnosticos ?? []) if (codigo) this.#errores.add(codigo);
		// Una vez resuelto, lo que se pruebe después no lo estropea.
		if (this.#resultado === 'resuelto') return;
		const pruebas = [...(informe.pruebas ?? []), ...(informe.propias ?? [])];
		this.#pasan = pruebas.filter((p) => p.resultado.tipo === 'Pasa').length;
		this.#total = Math.max(this.#total, pruebas.length);
		this.#resultado = informe.superado ? 'resuelto' : (limiteDe(informe) ?? 'dejado');
	}
}
