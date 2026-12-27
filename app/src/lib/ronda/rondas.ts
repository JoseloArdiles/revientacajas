// Las rondas vistas desde las pantallas: las cajas que no son de la historia (plan 4.6.5; canon d.10). Con qué
// llaves se arman y lo que se cobra lo decide el núcleo; aquí están sus direcciones y sus palabras.
import type { Indice } from '#lib/nucleo/indice.ts';
import type { Asunto, FiltroRepaso, Parada, VistaCerradura } from '#lib/nucleo/motor.ts';
import { rutaDeParada } from '#lib/rutas.ts';

/** Cómo se llama en la placa. */
export const NOMBRES: Record<Asunto['tipo'], string> = {
	Repaso: 'El trabajito de la noche',
	PuestaAlDia: 'Puesta al día',
	GolpeDelDia: 'Golpe del día',
	Practica: 'La mesa de trabajo',
	PracticaDeParada: 'La mesa de trabajo',
	Contrarreloj: 'La ronda del sereno',
	Revision: 'Revisión del Jefe',
	PruebaDeAcceso: 'Prueba de acceso',
	ExamenDeAcceso: 'Examen de acceso'
};

/** Lo que conviene saber de sus reglas mientras se juega. Una línea, siempre a la vista. */
export const REGLAS: Partial<Record<Asunto['tipo'], string>> = {
	Repaso: 'Sin alarmas. El Cuaderno está cerrado: se trata de recordar.',
	PuestaAlDia: 'Sin alarmas, con el Cuaderno cerrado y con las llaves que más óxido tienen.',
	GolpeDelDia: 'En el golpe del día la bolsa nunca se cae.',
	Revision: 'Sin alarmas y con las pistas gratis.',
	PruebaDeAcceso: 'Sin pistas ni alarmas. Cada rueda sale una sola vez, y se admite un fallo.',
	ExamenDeAcceso: 'Sin pistas ni alarmas. Cada rueda sale una sola vez, y se admite un fallo.'
};

/** Estas rondas repasan llaves: enseñan cuáles, en vez de las ruedas de una caja. */
export const conTiraDeLlaves = (asunto: Asunto): boolean =>
	['Repaso', 'PuestaAlDia', 'Revision'].includes(asunto.tipo);

/** Con el Cuaderno delante no se practica el recuerdo ni se demuestra lo que se sabe. */
export const conCuadernoCerrado = (asunto: Asunto): boolean =>
	['Repaso', 'PuestaAlDia', 'PruebaDeAcceso', 'ExamenDeAcceso'].includes(asunto.tipo);

/** La mesa de trabajo, con una llave o con las de una parada: ni alarmas, ni botín, ni un final. */
export const enLaMesa = (asunto: Asunto | null | undefined): boolean =>
	asunto?.tipo === 'Practica' || asunto?.tipo === 'PracticaDeParada';

/** De las rondas, solo el golpe del día acaba abriendo una caja. */
export const acabaEnApertura = (asunto: Asunto): boolean => asunto.tipo === 'GolpeDelDia';

export function rutaDeRonda(asunto: Asunto): string {
	switch (asunto.tipo) {
		case 'GolpeDelDia':
			return '/golpe-del-dia';
		case 'Contrarreloj':
			return '/contrarreloj';
		case 'PuestaAlDia':
			return '/repaso?puesta=si';
		case 'Practica':
			return `/practica/${asunto.concepto}`;
		case 'PracticaDeParada':
			return `${rutaDeParada(asunto.parada)}/practica`;
		case 'Repaso':
			return `/repaso${enLaRuta(asunto.filtro)}`;
		case 'Revision':
			return `${rutaDeParada(asunto.parada)}/revision`;
		case 'PruebaDeAcceso':
			return `${rutaDeParada(asunto.parada)}/prueba`;
		case 'ExamenDeAcceso':
			return `${rutaDeParada(asunto.parada)}/examen`;
	}
}

function enLaRuta(filtro: FiltroRepaso): string {
	if (filtro.tipo === 'Parada') return `?parada=${filtro.parada}`;
	return filtro.tipo === 'Llave' ? `?llave=${filtro.concepto}` : '';
}

/** Lo contrario: qué repaso pide una dirección. Lo que no se entienda es el repaso de siempre. */
export function repasoDeLaRuta(busqueda: Pick<URLSearchParams, 'get'>): Asunto {
	const llave = busqueda.get('llave');
	const parada = Number(busqueda.get('parada') ?? NaN);
	if (busqueda.get('puesta') === 'si') return { tipo: 'PuestaAlDia' };
	if (llave) return { tipo: 'Repaso', filtro: { tipo: 'Llave', concepto: llave } };
	if (Number.isInteger(parada)) return { tipo: 'Repaso', filtro: { tipo: 'Parada', parada } };
	return { tipo: 'Repaso', filtro: { tipo: 'Todo' } };
}

/** Dos asuntos son el mismo si llevan a la misma dirección. */
export const esElMismo = (uno: Asunto, otro: Asunto | null | undefined): boolean =>
	!!otro && rutaDeRonda(uno) === rutaDeRonda(otro);

/** «Del Puerto», «De la Estación del Norte»: de qué parada viene una rueda. */
export function deLaParada(nombre: string): string {
	const articulo = /^(El|La) (.+)$/.exec(nombre);
	if (articulo) return articulo[1] === 'El' ? `Del ${articulo[2]}` : `De la ${articulo[2]}`;
	if (/^(Estación|Calle|Torre) /.test(nombre)) return `De la ${nombre}`;
	if (nombre.startsWith('Cocheras')) return `De las ${nombre}`;
	return nombre.startsWith('Correos') ? `De ${nombre}` : `Del ${nombre}`;
}

/** «En el Puerto», «En la Estación del Norte»: dónde pasó algo. */
export const enLaParada = (nombre: string): string =>
	deLaParada(nombre)
		.replace(/^De(?=l )/, 'En e')
		.replace(/^De /, 'En ');

/**
 * La etiqueta de origen de la rueda que toca, donde se mezclan paradas: en el golpe del día y, desde el
 * Archivo Municipal, en las ruedas de una caja que vienen de una parada anterior. La rareza del Escribano
 * enseña algo que sorprende, y por eso se anuncia.
 */
export function origenDeLaRueda(
	asunto: Asunto | null | undefined,
	cerradura: Extract<VistaCerradura, { tipo: 'Ruedas' }>,
	indice: Indice | undefined
): string | undefined {
	if ((asunto && asunto.tipo !== 'GolpeDelDia') || !cerradura.reto) return undefined;
	if (asunto && indice?.rarezas?.includes(cerradura.reto.id)) return 'Rareza del Escribano';
	const nombre = indice?.distritos.find((d) => d.parada === cerradura.viene_de)?.nombre;
	return nombre && deLaParada(nombre);
}

const DIAS = new Intl.DateTimeFormat('es-ES', { weekday: 'long' });

/** Cuándo vuelve una llave: «hoy», «mañana», «el jueves», «dentro de 9 días». `hoy` es el día de juego. */
export function cuandoVuelve(dia: number, hoy: number, ahora = new Date()): string {
	const faltan = dia - hoy;
	if (faltan <= 0) return 'hoy';
	if (faltan === 1) return 'mañana';
	if (faltan >= 7) return `dentro de ${faltan} días`;
	// El día de juego empieza a las 4:00: antes de esa hora todavía es el de ayer.
	const fecha = new Date(ahora);
	fecha.setHours(fecha.getHours() - 4);
	fecha.setDate(fecha.getDate() + faltan);
	return `el ${DIAS.format(fecha)}`;
}

export const paradaEnTexto = (parada: Parada): string =>
	parada === 0 ? 'Prólogo' : parada === 'banco' ? 'Banco Central' : `Parada ${parada}`;
