// Los ajustes que se cambian con un control: qué dice cada uno, qué se puede elegir y dónde se guarda (plan 3.12).
//
// Cada ficha sabe leer y cambiar su valor, así que la pantalla no distingue los de presentación, que son de este
// equipo, de los que cambian las reglas, que van en la partida. `Accesibilidad` reúne algunos de otras secciones:
// son las mismas fichas, no copias.
import { SONIDO_POR_DEFECTO, type AjustesDeSonido } from '#lib/audio/ajustes-sonido.ts';
import { puesto } from '#lib/coleccion/puesto.svelte.ts';
import { ajustes } from '#lib/estado/ajustes.svelte.ts';
import {
	HORAS_DIA,
	HORAS_NOCHE,
	JUEGO_POR_DEFECTO,
	PASOS_TEXTO,
	POR_DEFECTO,
	VELOCIDADES,
	type NombreAjuste,
	type Valores
} from '#lib/estado/catalogo.ts';
import { juego } from '#lib/estado/juego.svelte.ts';
import { consejos } from '#lib/ferro/consejos.svelte.ts';
import type { AjustesDeJuego } from '#lib/nucleo/motor.ts';
import { DIFICULTADES } from '#lib/perfil/perfil.ts';
import { esEscritorio } from '#lib/plataforma.ts';
import type { Seccion } from './secciones.ts';
import { hastaDondeLlegan } from './textos-faciles.svelte.ts';

/** Teclas para elegir una, una lista desplegable, un interruptor o un regulador. */
export type Control<T> =
	| { tipo: 'teclas' | 'lista'; opciones: readonly (readonly [T, string])[] }
	| { tipo: 'interruptor' }
	| { tipo: 'regulador'; pasos: readonly T[]; texto: (valor: T) => string };

export interface Ficha<T = unknown> {
	/** No cambia: sirve de clave y de `name`. */
	id: string;
	titulo: string;
	ayuda?: () => string;
	control: Control<T>;
	defecto: T;
	valor: () => T;
	poner: (valor: T) => unknown;
	/** Si no hace falta ahora, no se enseña. */
	haceFalta?: () => boolean;
}

/** Lo que cada ficha añade a su nombre. */
type Resto<T> = Pick<Ficha<T>, 'titulo' | 'control' | 'haceFalta'> & {
	ayuda?: string | (() => string);
};

const interruptor = { tipo: 'interruptor' } as const;
const teclas = <const T>(...opciones: (readonly [T, string])[]) => ({ tipo: 'teclas', opciones }) as const;
const lista = <T>(valores: readonly T[], texto: (valor: T) => string) =>
	({ tipo: 'lista', opciones: valores.map((v) => [v, texto(v)] as const) }) as const;

const ayudaDe = ({ ayuda }: { ayuda?: string | (() => string) }) =>
	typeof ayuda === 'string' ? () => ayuda : ayuda;

function presentacion<K extends NombreAjuste>(nombre: K, resto: Resto<Valores[K]>): Ficha<Valores[K]> {
	return {
		...resto,
		id: nombre,
		ayuda: ayudaDe(resto),
		defecto: POR_DEFECTO[nombre],
		valor: () => ajustes.valores[nombre],
		poner: (valor) => ajustes.cambiar({ [nombre]: valor })
	};
}

function sonido<K extends keyof AjustesDeSonido>(
	nombre: K,
	resto: Resto<AjustesDeSonido[K]>
): Ficha<AjustesDeSonido[K]> {
	return {
		...resto,
		id: `sonido-${nombre}`,
		ayuda: ayudaDe(resto),
		defecto: SONIDO_POR_DEFECTO[nombre],
		valor: () => ajustes.sonido[nombre],
		poner: (valor) => ajustes.cambiarSonido({ [nombre]: valor })
	};
}

function reglas<K extends keyof AjustesDeJuego>(
	nombre: K,
	resto: Resto<AjustesDeJuego[K]>
): Ficha<AjustesDeJuego[K]> {
	return {
		...resto,
		id: `juego-${nombre}`,
		ayuda: ayudaDe(resto),
		defecto: JUEGO_POR_DEFECTO[nombre],
		valor: () => juego.vista?.ajustes[nombre] ?? JUEGO_POR_DEFECTO[nombre],
		poner: async (valor) => {
			if (!juego.vista) return;
			await juego.jugar({
				tipo: 'CambiarAjustesDeJuego',
				ajustes: { ...juego.vista.ajustes, [nombre]: valor }
			});
		}
	};
}

// --- Aspecto, Lectura y Movimiento ------------------------------------------------------------------

const temaAhora = () => (ajustes.resuelto?.tema === 'dia' ? 'día' : 'noche');

const contraste = presentacion('contraste', {
	titulo: 'Contraste alto',
	ayuda: () =>
		'Colores más intensos, bordes del color del texto y sin superficies intermedias.' +
		(ajustes.valores.contraste === 'sistema'
			? ` Ahora: ${ajustes.resuelto?.contraste === 'alto' ? 'activado' : 'desactivado'}, como pide tu sistema.`
			: ''),
	control: teclas(['sistema', 'Como el sistema'], ['si', 'Sí'], ['no', 'No'])
});

const daltonismo = presentacion('daltonismo', {
	titulo: 'Colores para daltonismo',
	ayuda:
		'Cambia los colores de lo que está bien, de lo que falla y de los avisos por otros que se distinguen. Las formas y los iconos ya ayudan siempre.',
	control: teclas(['no', 'No'], ['rojo-verde', 'Rojo y verde'], ['azul-amarillo', 'Azul y amarillo'])
});

const tamano = presentacion('tamano', {
	titulo: 'Tamaño del texto',
	ayuda:
		'Afecta a todo el texto y al código, hasta el doble. El zoom del navegador sigue funcionando.',
	control: {
		tipo: 'regulador',
		pasos: PASOS_TEXTO,
		texto: (paso) => `${Math.round(paso * 100)} %`
	}
});

const lecturaFacil = presentacion('lecturaFacil', {
	titulo: 'Lectura fácil',
	ayuda: () =>
		'Más aire, sin cursivas ni adornos, una instrucción en cada paso y un botón para oír los textos. Manda sobre el espaciado, el ancho, los fondos y las texturas.' +
		hastaDondeLlegan(),
	control: interruptor
});

const interlineado = presentacion('interlineado', {
	titulo: 'Espaciado del texto',
	ayuda: 'Más espacio entre líneas, palabras y letras. El código no cambia.',
	control: teclas(['normal', 'Normal'], ['amplio', 'Amplio'])
});

const NOMBRE_MOVIMIENTO = { completo: 'Completas', reducido: 'Reducidas', ninguno: 'Mínimas' };
const QUE_HACE_EL_MOVIMIENTO = {
	completo: 'El dial gira en saltos, la llave viaja por la lámina y la apertura dura unos 2,6 segundos.',
	reducido: 'Fundidos cortos. El dial salta a su sitio y nada se desplaza por la pantalla.',
	ninguno:
		'Cambios directos, sin fundidos. Lo que cambió en la lámina se sigue marcando con un halo fijo.'
};

const animaciones = presentacion('animaciones', {
	titulo: 'Animaciones',
	ayuda: () => {
		const ahora = ajustes.resuelto?.movimiento ?? 'completo';
		return (
			(ajustes.valores.animaciones === 'sistema'
				? `Ahora: ${NOMBRE_MOVIMIENTO[ahora]} (como pide tu sistema). `
				: '') + QUE_HACE_EL_MOVIMIENTO[ahora]
		);
	},
	control: teclas(
		['sistema', 'Como el sistema'],
		['completo', 'Completas'],
		['reducido', 'Reducidas'],
		['ninguno', 'Mínimas']
	)
});

/**
 * Los esmaltes de la interfaz se compran en el mercado del Tuerto (K51): aquí salen el de serie, los que ya son tuyos y
 * el que estuviera elegido de antes, que no se quita a nadie. Mientras solo haya uno, no hay nada que elegir.
 */
const ESMALTES = [
	['serie', 'De serie', undefined],
	['azul-telegrafo', 'Azul telégrafo (noche)', 'interfaz_azul_telegrafo'],
	['gris-acero', 'Gris acero (día)', 'interfaz_gris_acero']
] as const;
/** Los que se llevaban sin haberlos comprado: al cambiar a otro para probar, se puede volver. */
const deAntes = new Set<Valores['esmalte']>();
let deQuien: string | null | undefined;

function esmaltesQueHay() {
	if (deQuien !== ajustes.activa) deAntes.clear();
	deQuien = ajustes.activa;
	const elegido = ajustes.valores.esmalte;
	const cosmeticos = puesto.trastienda?.cosmeticos;
	const esSuyo = (id: string) => !!cosmeticos?.some((c) => c.tuyo && c.cosmetico.id === id);
	const quedan = ESMALTES.filter(([valor, , id]) => !id || valor === elegido || deAntes.has(valor) || esSuyo(id));
	if (elegido !== 'serie') deAntes.add(elegido);
	// Los comprados no se apuntan: si se devuelven al Tuerto, dejan de salir. Hasta que se abre la partida no se sabe.
	for (const [valor, , id] of ESMALTES) if (id && esSuyo(id)) deAntes.delete(valor);
	return quedan.map(([valor, nombre]) => [valor, nombre] as const);
}

const esmalte = presentacion('esmalte', {
	titulo: 'Esmalte de la interfaz',
	ayuda: 'Azul telégrafo cambia la noche, y gris acero, el día.',
	control: {
		tipo: 'teclas',
		get opciones() {
			return esmaltesQueHay();
		}
	},
	haceFalta: () => esmaltesQueHay().length > 1
});

const aspecto = [
	presentacion('modoColor', {
		titulo: 'Modo de color',
		ayuda: () => {
			const { modoColor, diaDesde, nocheDesde } = ajustes.valores;
			if (modoColor === 'sistema') {
				return `Como el sistema sigue a tu sistema. Ahora mismo te pide ${temaAhora()}.`;
			}
			if (modoColor === 'hora') {
				return `Según la hora: de día de ${diaDesde} a ${nocheDesde}. Ahora es de ${temaAhora()}.`;
			}
			return 'Como el sistema sigue a tu sistema; según la hora, cambia a las horas que elijas.';
		},
		control: teclas(
			['sistema', 'Como el sistema'],
			['hora', 'Según la hora'],
			['noche', 'Noche'],
			['dia', 'Día']
		)
	}),
	presentacion('diaDesde', {
		titulo: 'El día empieza a las',
		control: lista(HORAS_DIA, (h) => h),
		haceFalta: () => ajustes.valores.modoColor === 'hora'
	}),
	presentacion('nocheDesde', {
		titulo: 'La noche empieza a las',
		control: lista(HORAS_NOCHE, (h) => h),
		haceFalta: () => ajustes.valores.modoColor === 'hora'
	}),
	esmalte,
	contraste,
	daltonismo,
	presentacion('fondos', {
		titulo: 'Fondos ilustrados',
		ayuda: 'Sencillos quita los decorados de las escenas y de cada parada: hay menos que mirar.',
		control: teclas(['completos', 'Completos'], ['sencillos', 'Sencillos'])
	}),
	presentacion('texturas', {
		titulo: 'Texturas',
		ayuda: 'El grano del esmalte, el papel y el latón cepillado. Con contraste alto no se ven nunca.',
		control: interruptor
	})
];

const lectura = [
	lecturaFacil,
	tamano,
	presentacion('tamanoCodigo', {
		titulo: 'Tamaño del código',
		ayuda: 'Respecto al del texto. Más grande hace que las líneas largas se partan antes.',
		control: teclas(['menos', 'Un paso menos'], ['igual', 'Como el texto'], ['mas', 'Un paso más'])
	}),
	interlineado,
	presentacion('medida', {
		titulo: 'Ancho de los párrafos',
		control: teclas([64, 'Estrecho (64 letras)'], [80, 'Amplio (80 letras)'])
	}),
	presentacion('ajusteCodigo', {
		titulo: 'Partir las líneas largas de código',
		ayuda: 'Las que no se parten se desplazan de lado.',
		control: teclas(['estrechas', 'En pantallas estrechas'], ['siempre', 'Siempre'], ['nunca', 'Nunca'])
	}),
	presentacion('terminosIngles', {
		titulo: 'Mostrar los términos en inglés',
		ayuda: 'Al lado de cada término del glosario, el original: préstamo (borrow). Ayuda a buscar en internet.',
		control: interruptor
	}),
	presentacion('velocidadTexto', {
		titulo: 'Cómo aparece el texto de las escenas',
		ayuda: () =>
			'Un clic en la frase la enseña entera. Los enunciados, las fichas y el código salen siempre de una vez.' +
			((ajustes.resuelto?.movimiento ?? 'completo') === 'completo'
				? ajustes.valores.lecturaFacil
					? ' Ahora las escenas también, por «Lectura fácil».'
					: ''
				: ' Ahora las escenas también, por cómo tienes las animaciones.'),
		control: teclas(['entero', 'De una vez'], ['rapido', 'Letra a letra, rápido'], ['pausado', 'Letra a letra, pausado'])
	}),
	presentacion('avanceDialogos', {
		titulo: 'Avance de las escenas',
		ayuda: 'Si avanzan solas, cada frase dura lo que se tarda en leerla, y se pueden pausar.',
		control: teclas(['manual', 'Avanzo yo'], ['automatico', 'Avanzan solas'])
	}),
	presentacion('subrayarEnlaces', {
		titulo: 'Subrayar los enlaces',
		ayuda: 'Sin subrayar, solo se distinguen por el color.',
		control: interruptor
	}),
	presentacion('duracionAvisos', {
		titulo: 'Duración de los avisos',
		ayuda: 'Los avisos breves salen arriba, a la derecha. Todos quedan también en «Avisos recientes».',
		control: teclas(['normal', 'Normal'], ['larga', 'Larga'], ['hasta-cerrar', 'Hasta que los cierre'])
	})
];

/** Lo que no hace nada mientras las animaciones no estén completas (plan 5.7.5). */
const conReducidas = () =>
	(ajustes.resuelto?.movimiento ?? 'completo') === 'completo'
		? ''
		: ` Ahora no: las animaciones están en ${NOMBRE_MOVIMIENTO[ajustes.resuelto!.movimiento]}.`;

const movimiento = [
	animaciones,
	presentacion('apertura', {
		titulo: 'La apertura',
		ayuda: 'Lo que se ve al abrir una caja. Se puede saltar siempre con cualquier tecla.',
		control: teclas(
			['completa', 'Completa en las cajas del distrito'],
			['corta', 'Siempre corta'],
			['resultado', 'Solo el resultado']
		)
	}),
	presentacion('paralaje', {
		titulo: 'Profundidad en los fondos',
		ayuda: () =>
			'Los decorados de las escenas y del plan del Jefe se mueven un poco al mover el puntero.' + conReducidas(),
		control: interruptor
	}),
	presentacion('pilotos', {
		titulo: 'Pilotos que laten',
		ayuda: () =>
			'Dos latidos al encenderse una alarma, tres si es la general, y el del botón que está trabajando. Sin latido se ve igual: cambia de forma y va escrito.' +
			conReducidas(),
		control: interruptor
	}),
	presentacion('ferroCamina', {
		titulo: 'Ferro camina',
		ayuda: 'Con «No», sus consejos los señala un marco de latón.',
		control: interruptor
	}),
	presentacion('laminasSolas', {
		titulo: 'Láminas',
		ayuda: 'Paso a paso, decides cuándo avanza. Si avanzan solas, se pueden pausar.',
		control: teclas([false, 'Paso a paso'], [true, 'Avanzan solas'])
	}),
	presentacion('velocidadLaminas', {
		titulo: 'Velocidad de las láminas',
		ayuda: 'Cuando avanzan solas. Cada paso dura lo que se tarda en leerlo.',
		control: { tipo: 'regulador', pasos: VELOCIDADES, texto: (v) => `${v.toLocaleString('es-ES')}×` }
	})
];

// --- Sonido -----------------------------------------------------------------------------------------

const DE_CERO_A_CIEN = Array.from({ length: 21 }, (_, i) => i * 5);
const volumen = (nombre: 'general' | 'musica' | 'ambiente' | 'efectos' | 'interfaz', titulo: string) =>
	sonido(nombre, {
		titulo,
		ayuda: nombre === 'interfaz' ? 'Clics, reguladores y papel.' : undefined,
		control: { tipo: 'regulador', pasos: DE_CERO_A_CIEN, texto: (v) => `${v} %` }
	});

const subtitulos = sonido('subtitulos', {
	titulo: 'Subtítulos de sonido',
	ayuda: 'Escribe abajo lo que suena: [la rueda encaja], [alarma].',
	control: interruptor
});

const sonidos = [
	volumen('general', 'Volumen general'),
	volumen('musica', 'Música'),
	volumen('ambiente', 'Ambiente'),
	volumen('efectos', 'Efectos'),
	volumen('interfaz', 'Interfaz'),
	subtitulos,
	sonido('subtitulosTamano', {
		titulo: 'Tamaño de los subtítulos',
		control: teclas(['normal', 'Normal'], ['grande', 'Grande']),
		haceFalta: () => ajustes.sonido.subtitulos
	}),
	sonido('musicaCapas', {
		titulo: 'Música que crece con las ruedas',
		ayuda: 'Con «No», cada lugar tiene una sola pista.',
		control: interruptor
	}),
	sonido('bajarAlLeer', {
		titulo: 'Bajar la música al leer',
		ayuda: 'Baja mientras lees una ficha o una lámina.',
		control: interruptor
	}),
	sonido('mono', {
		titulo: 'Audio en mono',
		ayuda: 'Para oír todo por un solo oído o un solo altavoz.',
		control: interruptor
	}),
	sonido('calma', {
		titulo: 'Modo calma',
		ayuda: 'Sin alarmas sonoras ni música de tensión. El piloto rojo se sigue viendo.',
		control: interruptor
	}),
	sonido('sinFoco', { titulo: 'Silenciar al cambiar de ventana', control: interruptor }),
	sonido('alarmaDistrito', {
		titulo: 'Alarma de la caja del distrito',
		control: teclas(
			['timbre', 'Timbre'],
			['campanilla_suave', 'Campanilla suave'],
			['solo_visual', 'Solo visual']
		)
	})
];

// --- Juego ------------------------------------------------------------------------------------------

const DE_CUATRO_A_QUINCE = Array.from({ length: 12 }, (_, i) => i + 4);

const cerraduras = [
	reglas('dificultad', {
		titulo: 'Dificultad',
		ayuda: () => {
			const cual = juego.vista?.ajustes.dificultad ?? 'oficial';
			const [, nombre, que] = DIFICULTADES.find(([d]) => d === cual) ?? DIFICULTADES[1]!;
			return `${nombre}: ${que} Se cambia sin perder nada, desde la rueda siguiente.`;
		},
		control: teclas(...DIFICULTADES.map(([valor, nombre]) => [valor, nombre] as const))
	}),
	reglas('ajuste_automatico', {
		titulo: 'Ajustar las cerraduras a mi ritmo',
		ayuda: 'Si una idea se resiste, las cerraduras te guían más; si te sale sola, menos. Siempre se dice.',
		control: interruptor
	}),
	reglas('ofrecer_pista', {
		titulo: 'Ofrecer pista',
		ayuda: 'Ofrecer no es abrir: el Tuerto solo avisa de que está ahí.',
		control: teclas(
			['segun_dificultad', 'Según la dificultad'],
			['nunca', 'Nunca'],
			['normal', 'Tras 2 fallos o 3 minutos'],
			['pronto', 'Tras 1 fallo o 90 segundos']
		)
	}),
	reglas('lamina_en_reto', {
		titulo: 'Ver el mecanismo mientras pienso',
		ayuda: 'La lámina que enseña la memoria, al lado de la rueda.',
		control: teclas(
			['segun_dificultad', 'Según la dificultad'],
			['siempre', 'Siempre'],
			['nunca', 'Nunca']
		)
	}),
	reglas('porques', {
		titulo: 'Preguntas del porqué',
		ayuda: 'Después de acertar, el Escribano pregunta por qué. Explicarlo ayuda a recordarlo.',
		control: teclas(
			['automaticas', 'Automáticas'],
			['siempre', 'Siempre'],
			['solo_nuevos', 'Solo en conceptos nuevos']
		)
	}),
	reglas('seguridad', {
		titulo: 'Preguntar mi seguridad',
		ayuda: 'Es opcional en cada rueda. Ayuda a decidir qué repasar.',
		control: interruptor
	}),
	reglas('intercalado', {
		titulo: 'Mezclar ruedas de paradas anteriores',
		ayuda: 'Desde la parada 6, 3 de cada 10 ruedas son de algo que ya sabes.',
		control: interruptor
	}),
	presentacion('mensajeRustc', {
		titulo: 'Mensaje original del compilador',
		ayuda:
			'En las primeras fichas sale siempre desplegado. Al lado de la traducción, cada parte tiene enfrente lo que quiere decir; si en la ficha no cabe, se abre en grande.',
		control: teclas(['plegado', 'Plegado'], ['desplegado', 'Desplegado'], ['al-lado', 'Al lado de la traducción'])
	}),
	presentacion('notasRustc', {
		titulo: 'Notas en español en ese mensaje',
		ayuda: 'Con «No» sale limpio, como en la terminal. También se cambia en la propia ficha.',
		control: interruptor
	}),
	presentacion('codigoError', {
		titulo: 'Mostrar el código de error',
		ayuda: 'El número de artículo de las fichas del Escribano: E0382. Sirve para buscarlo.',
		control: interruptor
	})
];

const alJugar = [
	{
		...presentacion('consejosFerro', {
			titulo: 'Consejos de Ferro',
			ayuda: 'Señala cada cosa la primera vez que sale. Al apagarlos y encenderlos, vuelve a empezar.',
			control: interruptor
		}),
		poner: (consejosFerro: boolean) => {
			ajustes.cambiar({ consejosFerro });
			if (consejosFerro) consejos.olvidar();
		}
	},
	presentacion('comoEstaHecho', {
		titulo: 'Ver cómo está hecho',
		ayuda: 'Al final de cada resultado, el código de Rust del juego que ha corregido tu respuesta.',
		control: interruptor
	}),
	presentacion('confirmarSalida', {
		titulo: 'Confirmar al salir de una caja',
		ayuda: 'No hace falta: la caja se queda como está, para seguir cuando quieras.',
		control: interruptor
	}),
	presentacion('pausa', {
		titulo: 'Sugerir una pausa',
		ayuda: 'Una vez cada vez que juegas, en un aviso breve que no corta nada.',
		control: teclas([45, 'A los 45 minutos'], [60, 'A los 60'], [90, 'A los 90'], [0, 'Nunca'])
	})
];

const mercado = [
	presentacion('confirmarCompras', {
		titulo: 'Confirmar las compras',
		ayuda: 'Pregunta antes de cobrar. Lo que compres se puede devolver mientras no salgas del mercado.',
		control: interruptor
	})
];

const repaso = [
	reglas('limite_repaso', {
		titulo: 'Llaves por repaso',
		control: { tipo: 'regulador', pasos: DE_CUATRO_A_QUINCE, texto: String }
	}),
	reglas('repaso_nuevas', {
		titulo: 'Incluir 2 ruedas nuevas en el repaso',
		control: interruptor
	}),
	presentacion('avisoRepaso', {
		titulo: 'Avisar en la portada de las llaves que piden repaso',
		ayuda: 'Solo dentro del juego. Nunca envía notificaciones.',
		control: interruptor
	}),
	reglas('inicio_dia', {
		titulo: 'El día de juego empieza a las',
		ayuda: 'Si juegas de madrugada, lo de antes de esa hora cuenta para el día anterior.',
		control: lista([0, 1, 2, 3, 4, 5, 6], (h) => `${h}:00`)
	})
];

// Su ruta y cómo se quita: `routes/(juego)/contrarreloj/farol.ts`.
const sereno = [
	reglas('contrarreloj', {
		titulo: 'Mostrar el contrarreloj',
		ayuda: 'Diez ruedas de llaves que ya has pulido, a la luz de un farol que se apaga. Está en la trastienda.',
		control: interruptor
	}),
	reglas('contrarreloj_tiempo', {
		titulo: 'Tiempo del contrarreloj',
		ayuda: 'Con ×1, de 30 a 45 segundos por rueda. Vale desde la ronda siguiente, y cada tiempo tiene su marca.',
		control: teclas(['justo', '×1'], ['vez_y_media', '×1,5'], ['doble', '×2'], ['triple', '×3']),
		haceFalta: () => juego.vista?.ajustes.contrarreloj ?? false
	})
];

// --- Accesibilidad ----------------------------------------------------------------------------------

const teclado = [
	presentacion('focoVisible', {
		titulo: 'Foco más visible',
		ayuda: 'Un cerco más grueso en lo que tiene el foco del teclado.',
		control: interruptor
	}),
	presentacion('zonas', {
		titulo: 'Tamaño de las zonas que se pulsan',
		ayuda: 'Botones, opciones y enlaces más altos, para acertar con menos puntería.',
		control: teclas([44, 'Normal'], [56, 'Grandes'])
	}),
	presentacion('atajos', {
		titulo: 'Atajos de una tecla',
		ayuda: 'Desactívalos si chocan con tu lector de pantalla o con tu programa de voz.',
		control: interruptor
	}),
	presentacion('zoomVentana', {
		titulo: 'Zoom de la ventana con Ctrl',
		ayuda: 'Ctrl con la rueda, + o - agranda todo, además del tamaño del texto. Con Ctrl y 0 vuelve a su tamaño.',
		control: interruptor,
		haceFalta: esEscritorio
	}),
	// No es una fila: se cambia con esas mismas teclas. Está aquí para que se restablezca con lo demás de la sección.
	presentacion('nivelZoom', { titulo: 'Zoom de la ventana', control: interruptor, haceFalta: () => false }),
	// No es una fila: la pinta `CambiarAtajos.svelte`. Está aquí para que se restablezca con lo demás de la sección.
	presentacion('teclas', { titulo: 'Cambiar los atajos', control: interruptor, haceFalta: () => false })
];

const alEscribir = [
	presentacion('teclasRust', {
		titulo: 'Barra de teclas de Rust',
		ayuda: 'Debajo del editor, para escribir {, &, :: o -> sin buscarlos. Automática: en las pantallas táctiles.',
		control: teclas(['automatica', 'Automática'], ['siempre', 'Siempre'], ['nunca', 'Nunca'])
	}),
	presentacion('huecosConFichas', {
		titulo: 'Huecos con fichas en vez de escribir',
		ayuda:
			'Se pulsa lo que va en el hueco, y entre las fichas hay alguna trampa. Automático: en las pantallas táctiles.',
		control: teclas(['automatico', 'Automático'], ['siempre', 'Siempre'], ['nunca', 'Nunca'])
	})
];

const taller = [
	presentacion('comprobarAlEscribir', {
		titulo: 'Comprobar mientras escribo',
		ayuda: 'El Escribano mira tu código un momento después de que dejes de teclear. Con «No», solo al compilar.',
		control: interruptor,
		haceFalta: esEscritorio
	}),
	presentacion('autocompletado', {
		titulo: 'Autocompletado en el editor',
		ayuda:
			'Propone las palabras de Rust y los nombres que ya has escrito. Mientras aprendes, escribir cada palabra ayuda a recordarla.',
		control: interruptor
	})
];

const lector = [
	presentacion('consejosLector', {
		titulo: 'Consejos para lector de pantalla',
		ayuda: 'Un consejo plegado donde más falta hace: al lado del código, de las láminas, del editor y de las escenas.',
		control: interruptor
	})
];

const laminas = [
	presentacion('narrarLaminas', {
		titulo: 'Anunciar la narración',
		ayuda: 'Con lector de pantalla, cada paso se lee solo al llegar a él.',
		control: interruptor
	}),
	presentacion('laminasTabla', {
		titulo: 'Verlas como tabla',
		ayuda: 'Una fila por paso, con lo que tiene cada variable. En cada lámina se puede cambiar.',
		control: interruptor
	})
];

/**
 * Las secciones hechas solo de controles, por grupos. Las demás tienen su propio componente. Al juntarlas se pierde
 * de qué tipo es cada una: solo importa dentro de su ficha.
 */
export const FICHAS = {
	aspecto: [{ fichas: aspecto }],
	lectura: [{ fichas: lectura }],
	movimiento: [{ fichas: movimiento }],
	sonido: [{ fichas: sonidos }],
	juego: [
		{ titulo: 'En la cerradura', fichas: cerraduras },
		{ titulo: 'El repaso', fichas: repaso },
		{ titulo: 'La ronda del sereno', fichas: sereno },
		{ titulo: 'Mientras juegas', fichas: alJugar },
		{ titulo: 'El mercado del Tuerto', fichas: mercado }
	],
	accesibilidad: [
		{ titulo: 'Ver y oír', fichas: [lecturaFacil, contraste, daltonismo, tamano, interlineado, animaciones, subtitulos] },
		{ titulo: 'Con lector de pantalla', fichas: lector },
		{ titulo: 'Láminas', fichas: laminas },
		{ titulo: 'Escribir código', fichas: alEscribir },
		{ titulo: 'Teclado y puntero', fichas: teclado }
	],
	taller: [{ fichas: taller }]
} as unknown as { [K in Seccion]?: { titulo?: string; fichas: Ficha[] }[] };
