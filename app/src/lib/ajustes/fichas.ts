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
import type { Seccion } from './secciones.ts';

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
	ayuda: 'Cambia el verde y el rojo por azul y naranja. Las formas y los iconos ya ayudan siempre.',
	control: teclas(['no', 'No'], ['rojo-verde', 'Rojo y verde'])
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
	ayuda:
		'Más aire, sin cursivas ni adornos, una instrucción en cada paso y un botón para oír los textos. Manda sobre el espaciado, el ancho, los fondos y las texturas.',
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
/** Los que se han visto elegidos en esta partida: al cambiar a otro para probar, se puede volver. */
const yaElegidos = new Set<Valores['esmalte']>();
let deQuien: string | null | undefined;

function esmaltesQueHay() {
	if (deQuien !== ajustes.activa) yaElegidos.clear();
	deQuien = ajustes.activa;
	yaElegidos.add(ajustes.valores.esmalte);
	const cosmeticos = puesto.trastienda?.cosmeticos ?? [];
	return ESMALTES.filter(
		([valor, , id]) =>
			!id || yaElegidos.has(valor) || cosmeticos.some((c) => c.tuyo && c.cosmetico.id === id)
	).map(([valor, nombre]) => [valor, nombre] as const);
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
		control: interruptor,
		// Ningún lugar tiene capas todavía: hoy no cambiaría nada.
		haceFalta: () => false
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
		ayuda: 'En las primeras fichas sale siempre desplegado, con sus notas a lápiz.',
		control: teclas(['plegado', 'Plegado'], ['desplegado', 'Desplegado'])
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
		{ titulo: 'Mientras juegas', fichas: alJugar },
		{ titulo: 'El mercado del Tuerto', fichas: mercado }
	],
	accesibilidad: [
		{ titulo: 'Ver y oír', fichas: [lecturaFacil, contraste, daltonismo, tamano, interlineado, animaciones, subtitulos] },
		{ titulo: 'Láminas', fichas: laminas },
		{ titulo: 'Teclado y puntero', fichas: teclado }
	]
} as unknown as { [K in Seccion]?: { titulo?: string; fichas: Ficha[] }[] };
