// Cada hecho enviado, en una frase (P38, plan 4.11.8). Los nombres se ponen aquí, en este equipo: lo que salió de
// él son solo identificadores.
import type * as H from '#lib/nucleo/generado/hechos.d.ts';
import * as textos from '#lib/textos.ts';

/** Quién sabe el nombre de cada cosa. Si no lo encuentra, vale el identificador. */
export interface Nombres {
	caja: (id: string) => string | undefined;
	parada: (parada: H.Parada) => string | undefined;
	insignia: (id: string) => string | undefined;
}

export const TIPOS: Record<H.TipoReto, string> = {
	T01: 'Opción múltiple',
	T02: 'Predecir la salida',
	T03: '¿Compila?',
	T04: 'Rellenar el hueco',
	T05: 'Ordenar líneas',
	T06: 'Arreglar el error',
	T07: 'Elegir el tipo',
	T08: 'Encontrar el error',
	T09: 'Completar el `match`',
	T10: 'Traza',
	T11: 'Leer la ficha del Escribano',
	T12: 'Señalar en el código',
	T13: 'Escribir código',
	T14: 'Encargo del taller',
	montaje: 'Montaje'
};

const RESULTADOS: Record<H.ResultadoRueda, string> = {
	acierto: 'encajó',
	fallo: 'no encajó',
	casi: 'casi',
	no_lo_se: '«No lo sé todavía»',
	desconocida: 'una respuesta que el juego no conoce'
};

const PISTAS = ['Sin pistas', 'Con el estetoscopio', 'Con los rayos X', 'Con la chuleta'];

const SEGURIDADES: Record<H.Seguridad, string> = {
	lo_se: 'Lo sé',
	creo_que_si: 'Creo que sí',
	lo_dudo: 'Lo dudo'
};

const CONTEXTOS: Record<H.Contexto, string> = {
	golpe: 'Una caja',
	repaso: 'El trabajito de la noche',
	prueba_acceso: 'La prueba de acceso',
	examen_acceso: 'El examen de acceso',
	revision_jefe: 'La revisión del Jefe',
	golpe_del_dia: 'El golpe del día',
	mesa_de_trabajo: 'La mesa de trabajo',
	ronda_del_sereno: 'La ronda del sereno',
	maquina_del_tuerto: 'La máquina del Tuerto',
	practicar_sin_alarma: 'Una práctica sin alarmas'
};

const AYUDAS: Record<H.ClaseAyuda, string> = {
	refuerzo_reme: 'Reme se ofreció a explicarlo otra vez',
	bajar_marcha: 'El juego ofreció bajar una marcha',
	revision_jefe: 'El Jefe ofreció su revisión',
	pista_ofrecida: 'El juego ofreció una pista',
	prueba_acceso: 'Se ofreció la prueba de acceso',
	examen_acceso: 'Se ofreció el examen de acceso'
};

const DE_DONDE: Record<H.OrigenLamina, string> = {
	rayos_x: 'con los rayos X',
	cuaderno: 'desde el Cuaderno',
	plan: 'en el plan del Jefe',
	reto: 'antes de contestar'
};

const AJUSTES: Record<H.AjusteDeJuego['clave'], string> = {
	dificultad: 'Dificultad',
	ajuste_automatico: 'Ajuste automático',
	ofrecer_pista: 'Ofrecer una pista',
	porques: 'Preguntas del porqué',
	preguntar_seguridad: 'Preguntar mi seguridad',
	intercalado: 'Mezclar llaves de otras paradas',
	limite_repaso: 'Ruedas por repaso',
	repaso_nuevas: 'Repasar también llaves nuevas',
	contrarreloj: 'Contrarreloj'
};

const TALLER: Record<H.ResultadoTaller, string> = {
	resuelto: 'resuelto',
	dejado: 'sin terminar',
	limite_tiempo: 'parado por tardar demasiado',
	limite_memoria: 'parado por gastar demasiada memoria',
	limite_salida: 'parado por escribir demasiado'
};

/** Los tramos se envían con guion o con `mas_`: «de 2 a 3», «más de 30». */
function tramo(valor: string): string {
	if (valor.startsWith('mas_')) return `más de ${valor.slice(4)}`;
	const [desde, hasta] = valor.split('-');
	return hasta ? `de ${desde} a ${hasta}` : valor.replaceAll('_', ' ');
}

const segundos = (n: number): string =>
	n < 120 ? textos.cuantos(n, 'segundo', 'segundos') : textos.cuantos(Math.round(n / 60), 'minuto', 'minutos');

const mayuscula = (texto: string) => texto.charAt(0).toLocaleUpperCase('es') + texto.slice(1);

/** Las partes que haya, cada una con su punto. */
const decir = (...partes: (string | false | undefined)[]): string =>
	partes.flatMap((p) => (p ? [`${mayuscula(p)}.`] : [])).join(' ');

export function enPalabras(hecho: H.Hecho, nombres: Nombres): string {
	const caja = (id: string | undefined, contexto?: H.Contexto) =>
		(id && (nombres.caja(id) ?? id)) || CONTEXTOS[contexto ?? 'golpe'];
	switch (hecho.tipo) {
		case 'inicio':
			return decir(
				'Empieza la sesión',
				`pantalla ${hecho.pantalla}`,
				`dificultad: ${hecho.dificultad}`,
				hecho.prologo_terminado ? 'prólogo terminado' : 'prólogo sin terminar',
				`paradas terminadas: ${tramo(hecho.distritos_terminados)}`,
				`noches jugadas: ${tramo(hecho.noches)}`
			);
		case 'plan_del_jefe':
			return decir(
				`Plan del Jefe${de(nombres.parada(hecho.parada))}${hecho.saltado ? ', saltado' : ''}`,
				`${hecho.pantallas_vistas} de ${textos.cuantos(hecho.pantallas_total, 'página', 'páginas')}`,
				hecho.micro_total > 0 &&
					`${hecho.micro_acertadas} de ${textos.cuantos(hecho.micro_total, 'pregunta acertada', 'preguntas acertadas')}`,
				segundos(hecho.tiempo_s)
			);
		case 'caja_empieza':
			return decir(`${caja(hecho.caja, hecho.contexto)}: empieza${hecho.repetida ? ', otra vez' : ''}`);
		case 'rueda':
			return decir(
				`Rueda ${hecho.reto} (${TIPOS[hecho.tipo_reto]}, ${hecho.nivel}): ${RESULTADOS[hecho.resultado]}`,
				PISTAS[hecho.pista],
				hecho.seguridad && `con «${SEGURIDADES[hecho.seguridad]}»`,
				hecho.porque && `el porqué, ${hecho.porque === 'acierto' ? 'bien' : 'mal'}`,
				segundos(hecho.tiempo_s)
			);
		case 'explicacion':
			return decir(
				hecho.ficha === 'leida'
					? 'Ficha del Escribano leída'
					: hecho.ficha
						? 'Ficha del Escribano cerrada antes de leerla'
						: 'Explicación de la rueda cerrada',
				hecho.guion !== undefined && `lámina ${hecho.guion}: ${pasos(hecho)}`,
				hecho.mensaje_original && 'mensaje original de rustc abierto'
			);
		case 'lamina':
			return decir(
				`Lámina ${hecho.guion}, ${DE_DONDE[hecho.origen]}: ${pasos(hecho)}`,
				segundos(hecho.tiempo_s)
			);
		case 'alarma':
			if (hecho.silenciador) return decir('El silenciador evitó una alarma');
			return decir(hecho.general ? 'Alarma general' : `Alarma ${hecho.piloto} de ${textos.PILOTOS}`);
		case 'ayuda':
			return decir(`${AYUDAS[hecho.clase]}: ${hecho.aceptada ? 'sí' : 'no'}`);
		case 'caja_termina':
			return decir(
				`${caja(hecho.caja)}: ${hecho.abierta ? 'abierta' : 'sin abrir'}`,
				`${hecho.alineadas} de ${textos.ruedas(hecho.total)}`,
				textos.cuantos(hecho.alarmas, 'alarma', 'alarmas'),
				`botín: ${hecho.botin === '200_mas' ? '200 monedas o más' : `${tramo(hecho.botin)} monedas`}`,
				segundos(hecho.tiempo_s)
			);
		case 'distrito_termina':
			return decir(
				`Parada terminada: ${nombres.parada(hecho.parada) ?? hecho.parada}`,
				hecho.pestillo_dorado && 'con todas sus llaves pulidas'
			);
		case 'compra':
			return decir(`Compra en el mercado: ${hecho.cosmetico}, por ${textos.monedas(hecho.precio)}`);
		case 'insignia':
			return decir(`Insignia conseguida: ${nombres.insignia(hecho.logro) ?? hecho.logro}`);
		case 'ajuste_de_juego': {
			const { valor } = hecho;
			const dicho = typeof valor === 'boolean' ? (valor ? 'sí' : 'no') : String(valor).replaceAll('_', ' ');
			return decir(`Ajuste «${AJUSTES[hecho.clave]}»: ${dicho}`);
		}
		case 'repaso':
			if (hecho.fase === 'empieza') {
				return decir(`Repaso: empieza, con ${textos.llaves(hecho.llaves)} por repasar`);
			}
			return decir(
				`Repaso terminado: ${hecho.aciertos} de ${textos.ruedas(hecho.ruedas)}`,
				segundos(hecho.tiempo_s)
			);
		case 'taller':
			return decir(
				`Taller, ${hecho.reto}: ${TALLER[hecho.resultado]}`,
				textos.cuantos(hecho.compilaciones, 'compilación', 'compilaciones'),
				`${hecho.pruebas_pasan} de ${textos.cuantos(hecho.pruebas_total, 'prueba', 'pruebas')}`,
				hecho.errores.length > 0 && `errores: ${textos.lista(hecho.errores)}`
			);
		case 'error':
			return decir(`Un error del juego (${hecho.error}) en la pantalla ${hecho.pantalla}`);
		case 'arranque':
			return decir(
				`El juego tardó ${(hecho.primera_pantalla_ms / 1000).toLocaleString('es-ES')} segundos en estar listo`
			);
	}
}

/** «El Puerto» detrás de «de»: «del Puerto». */
const de = (nombre: string | undefined): string =>
	!nombre ? '' : nombre.startsWith('El ') ? ` del ${nombre.slice(3)}` : ` de ${nombre}`;

const pasos = (l: Pick<H.LaminaVista, 'pasos_vistos' | 'pasos_total'>): string =>
	`${l.pasos_vistos} de ${textos.cuantos(l.pasos_total, 'paso', 'pasos')}`;
