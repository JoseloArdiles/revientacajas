// Qué es cada dato de lo enviado, uno a uno (P38, plan 4.11.8). El texto que sale va con nombres cortos y en tramos:
// aquí está lo que quiere decir cada uno, para que no haya nada que no se pueda entender.
//
// Tiene que estar todo. Si `crates/datos-uso` añade un campo, esto deja de compilar hasta que se explique.
import type { Hecho, HechoEnSesion, Lote } from '#lib/nucleo/generado/hechos.d.ts';

type Campos<T> = T extends unknown ? Record<Exclude<keyof T, 'tipo'>, string> : never;

interface Explicado<T> {
	/** Cuándo se apunta. */
	cuando: string;
	campos: Campos<T>;
}

/** Los ajustes de juego son varias formas con los mismos dos campos: basta con explicarlos una vez. */
type DeTipo<T extends Hecho['tipo']> = T extends 'ajuste_de_juego'
	? { clave: unknown; valor: unknown }
	: Extract<Hecho, { tipo: T }>;

/** Lo que lleva cada envío, además de los hechos. */
export const DEL_ENVIO: Campos<Lote> = {
	esquema: 'La versión del formato.',
	consentimiento: 'La versión del texto que aceptaste.',
	sesion: 'El número de esta sesión, al azar. Cambia cada vez que juegas.',
	lote: 'El orden del envío dentro de la sesión.',
	plataforma: 'Si juegas en la web o en el escritorio.',
	juego: 'La versión del juego.',
	contenido: 'La versión de los retos.',
	hechos: 'La lista de lo que ha pasado.'
};

/** Lo que llevan todos los hechos. */
export const DE_TODOS: Record<Exclude<keyof HechoEnSesion, 'tipo'> | 'tipo', string> = {
	tipo: 'Qué ha pasado: es el nombre que hay entre paréntesis en cada apartado de esta lista.',
	n: 'Su orden dentro de la sesión.',
	t: 'Los segundos desde que empezó la sesión, de 10 en 10. No dice ni la hora ni el día.'
};

const TIEMPO = 'Los segundos que se tardó, de 5 en 5.';
const PASOS_VISTOS = 'Cuántos pasos de la lámina se vieron.';
const PASOS_TOTAL = 'Cuántos se podían ver.';
const CAJA = 'Qué caja era, si es de la historia.';
const ANTIGUEDAD = 'Los días desde que empezó la partida, en tramos.';

export const HECHOS: { [T in Hecho['tipo']]: Explicado<DeTipo<T>> } = {
	inicio: {
		cuando: 'Al empezar la sesión',
		campos: {
			pantalla: 'Si la ventana es estrecha, media o ancha.',
			dificultad: 'Aprendiz, Oficial o Maestro.',
			ajuste_automatico: 'Si el juego ajusta solo la dificultad.',
			ofrecer_pista: 'Cuándo ofrece el juego una pista: nunca, tras un fallo o tras dos.',
			preguntar_seguridad: 'Si pregunta tu seguridad antes de probar.',
			porques: 'Cuándo pregunta el porqué de una respuesta.',
			prologo_terminado: 'Si el prólogo ya está terminado.',
			distritos_terminados: 'Cuántas paradas hay terminadas, en tramos.',
			antiguedad: ANTIGUEDAD,
			ausencia: 'Los días desde la vez anterior, en tramos.',
			noches: 'Cuántos días se ha jugado, en tramos.'
		}
	},
	plan_del_jefe: {
		cuando: 'Al salir del plan del Jefe',
		campos: {
			parada: 'De qué parada era.',
			pantallas_vistas: 'Cuántas páginas se vieron.',
			pantallas_total: 'Cuántas tiene.',
			micro_acertadas: 'Cuántas preguntas salieron bien a la primera.',
			micro_total: 'Cuántas preguntas tiene, sin contar las dos del final.',
			sin_chuleta_acertadas: 'Cuántas de las dos del final salieron bien a la primera.',
			saltado: 'Si se pulsó «Saltar el plan».',
			tiempo_s: TIEMPO
		}
	},
	caja_empieza: {
		cuando: 'Al empezar una caja o una ronda',
		campos: {
			caja: CAJA,
			aspecto: 'Si es una hucha, una caja fuerte, una blindada o la del distrito.',
			contexto: 'Si es de la historia, un repaso, el golpe del día, una prueba de acceso u otra ronda.',
			repetida: 'Si ya se había abierto antes.'
		}
	},
	rueda: {
		cuando: 'Al contestar a una rueda',
		campos: {
			reto: 'Qué reto era.',
			revision: 'La versión de ese reto.',
			tipo_reto: 'De qué tipo es, de T01 a T14.',
			nivel: 'Su nivel.',
			caja: CAJA,
			posicion: 'Qué rueda de la caja era.',
			total: 'Cuántas ruedas tiene la caja.',
			intercalada: 'Si venía de otra parada.',
			vez: 'Cuántas veces ha salido ya ese reto, contando esta.',
			vuelve: 'Si volvía después de un tropiezo en esta misma caja.',
			visto_hace: 'Si se había visto antes, y si hace más o menos de 14 días.',
			resultado: 'Si encajó, si casi, si no, o si fue «No lo sé todavía».',
			eleccion: 'Los números de las opciones, las fichas o las líneas elegidas. Nunca lo que se teclea.',
			malentendido: 'La confusión que hay detrás de una respuesta equivocada, si el juego la conoce.',
			porque: 'Si se acertó el porqué, cuando se pregunta.',
			seguridad: 'Lo marcado en «Tu seguridad», si se marcó algo.',
			pista: 'La pista más honda que se pidió: 1, estetoscopio; 2, rayos X; 3, chuleta.',
			estetoscopio_gratis: 'Si el estetoscopio salió gratis por llevar un rato pensando.',
			silenciador: 'Si había un silenciador puesto.',
			lamina_antes: 'Si se vio la lámina del reto, o la de su llave, antes de contestar.',
			modo_respuesta: 'Si se contestó con fichas o con el teclado.',
			tiempo_s: TIEMPO,
			tanteo: 'Si el juego creyó que se estaba probando al tuntún.',
			leitner: 'En un repaso, lo aprendida que está la llave, de 0 a 5.',
			intervalo: 'En un repaso, los días desde que se practicó esa llave, en tramos.'
		}
	},
	explicacion: {
		cuando: 'Al cerrar el resultado de una rueda',
		campos: {
			rueda: 'De qué rueda era: el orden (`n`) que tiene en esta lista.',
			ficha: 'Si salió la ficha del Escribano, y si dio tiempo a leerla hasta el final.',
			ficha_s: 'Los segundos que estuvo delante, de 5 en 5.',
			guion: 'Qué lámina se abrió desde el resultado.',
			pasos_vistos: PASOS_VISTOS,
			pasos_total: PASOS_TOTAL,
			mensaje_original: 'Si se desplegó el mensaje original de rustc. El mensaje no va.',
			inspectora: 'Si salió el parte de la inspectora.'
		}
	},
	lamina: {
		cuando: 'Al cerrar una lámina, si no era la del resultado',
		campos: {
			guion: 'Qué lámina era.',
			origen: 'Desde dónde se abrió: el plan del Jefe, el Cuaderno, los rayos X o la rueda, antes de contestar.',
			pasos_vistos: PASOS_VISTOS,
			pasos_total: PASOS_TOTAL,
			hasta_el_final: 'Si se llegó al último paso.',
			tiempo_s: TIEMPO
		}
	},
	alarma: {
		cuando: 'Al encenderse un piloto',
		campos: {
			caja: CAJA,
			piloto: 'Cuál de los tres pilotos fue.',
			general: 'Si fue la alarma general.',
			silenciador: 'Si el silenciador la evitó.'
		}
	},
	ayuda: {
		cuando: 'Cuando el juego ofrece una ayuda',
		campos: {
			clase: 'Qué ofreció: una pista, bajar una marcha, el refuerzo de Reme, una prueba de acceso o una revisión.',
			aceptada: 'Si se aceptó.'
		}
	},
	caja_termina: {
		cuando: 'Al abrir una caja o dejarla',
		campos: {
			caja: CAJA,
			abierta: 'Si se abrió.',
			alineadas: 'Cuántas ruedas quedaron alineadas.',
			total: 'Cuántas tiene.',
			alarmas: 'Cuántos pilotos se encendieron.',
			ruedas_con_pista: 'En cuántas ruedas se pidió una pista.',
			botin: 'Las monedas que dio, en tramos.',
			marcha_baja: 'Si se bajó una marcha.',
			tiempo_s: TIEMPO
		}
	},
	distrito_termina: {
		cuando: 'Al terminar una parada',
		campos: {
			parada: 'Qué parada era.',
			pestillo_dorado: 'Si todas sus llaves estaban pulidas.',
			blindada: 'Si se abrió su caja blindada.',
			antiguedad: ANTIGUEDAD
		}
	},
	compra: {
		cuando: 'Al comprar en el mercado',
		campos: {
			cosmetico: 'Qué se compró.',
			precio: 'Cuántas monedas costó.',
			minutos_partida: 'Los minutos jugados hasta entonces, en tramos.',
			monedas_tras: 'Las monedas que quedaron, en tramos.'
		}
	},
	insignia: {
		cuando: 'Al conseguir una insignia',
		campos: { logro: 'Qué insignia era.', antiguedad: ANTIGUEDAD }
	},
	ajuste_de_juego: {
		cuando: 'Al cambiar un ajuste que cambia las reglas',
		campos: {
			clave: 'Qué ajuste. Los de aspecto, sonido y accesibilidad no se envían nunca.',
			valor: 'Cómo quedó.'
		}
	},
	repaso: {
		cuando: 'Al empezar y al terminar un repaso',
		campos: {
			fase: 'Si empieza o termina.',
			llaves: 'Cuántas llaves había por repasar.',
			ruedas: 'Cuántas ruedas tiene, o cuántas se jugaron.',
			aciertos: 'Cuántas encajaron.',
			tiempo_s: TIEMPO
		}
	},
	taller: {
		cuando: 'Al dejar un reto del taller, en el escritorio',
		campos: {
			reto: 'Qué reto era.',
			compilaciones: 'Cuántas veces se compiló.',
			errores: 'Los códigos de los errores y avisos de rustc, como E0382. Ni el código escrito ni los mensajes.',
			pruebas_pasan: 'Cuántas pruebas pasaban al dejarlo.',
			pruebas_total: 'Cuántas hay.',
			resultado: 'Si quedó resuelto, sin terminar o parado por un límite de tiempo, memoria o texto.',
			tiempo_s: TIEMPO
		}
	},
	error: {
		cuando: 'Cuando el juego enseña un error suyo',
		campos: { error: 'El número del error.', pantalla: 'El número de la pantalla en la que salió.' }
	},
	arranque: {
		cuando: 'Al abrir el juego',
		campos: { primera_pantalla_ms: 'Los milisegundos que tardó en estar listo, de 250 en 250.' }
	}
};

/** Para recorrerlos: cada hecho con sus campos, en orden. */
export const TODOS = Object.entries(HECHOS).map(([tipo, { cuando, campos }]) => ({
	tipo,
	cuando,
	campos: Object.entries<string>(campos)
}));
