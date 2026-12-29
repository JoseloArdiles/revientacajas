// El género del Tuerto en palabras (P34 y P35, plan 3.11.2 y 4.10): qué hay en cada sección, qué cambia y cómo se llama
// cada cosa. Va aparte de `genero.ts` para que la portada no lo descargue.
import type { CategoriaCosmetico, Perfil, VistaCosmetico } from '#lib/nucleo/motor.ts';
import { rango } from '#lib/textos.ts';
import { loQueFalta } from './genero.ts';

/** Lo que se pone y se quita. Las obras se pagan en la ciudad, y los trofeos se quedan en su estante. */
export type SeVe = Exclude<CategoriaCosmetico, 'obra' | 'trofeo'>;

export interface Seccion {
	categoria: SeVe;
	/** Lo que pone en su cartel: una palabra, para que quepan todos a la vista. */
	cartel: string;
	/** En la dirección: `/mercado?ver=placas`. La primera no lo lleva. */
	ver: string;
	nombre: string;
	/** Qué cambia al ponérselo. */
	que: string;
	/** Para «Comprar el esmalte» y «¿Comprar la placa Gran Hotel Continental?». */
	pieza: string;
	femenina?: true;
	poner: string;
	quitar: string;
	/** Lo que se ve al probarlo, para quien no lo ve. */
	vistaPrevia: (nombre: string) => string;
}

/** Lo que se vende, por el orden de los carteles. */
export const SECCIONES: readonly Seccion[] = [
	{
		categoria: 'esmalte_dial',
		cartel: 'Dial',
		ver: 'dial',
		nombre: 'Esmaltes del dial',
		que: 'El color del anillo del dial, en las cajas y en la puerta de la portada.',
		pieza: 'esmalte',
		poner: 'Ponerlo en el dial',
		quitar: 'Quitarlo del dial',
		vistaPrevia: (nombre) => `Dial con el esmalte ${nombre}`
	},
	{
		categoria: 'placa',
		cartel: 'Placas',
		ver: 'placas',
		nombre: 'Placas de nombre',
		que: 'Donde van tu alias y tu rango, en el carné de la banda.',
		pieza: 'placa',
		femenina: true,
		poner: 'Ponerla en el carné',
		quitar: 'Quitarla del carné',
		vistaPrevia: (nombre) => `Tu nombre en la placa ${nombre}`
	},
	{
		categoria: 'marco',
		cartel: 'Marcos',
		ver: 'marcos',
		nombre: 'Marcos de retrato',
		que: 'Lo que rodea tu retrato, en el carné de la banda.',
		pieza: 'marco',
		poner: 'Ponerlo en el retrato',
		quitar: 'Quitarlo del retrato',
		vistaPrevia: (nombre) => `Tu retrato con el marco ${nombre}`
	},
	{
		categoria: 'panuelo',
		cartel: 'Pañuelos',
		ver: 'panuelos',
		nombre: 'Pañuelos',
		que: 'El que lleva tu silueta, en el carné de la banda.',
		pieza: 'pañuelo',
		poner: 'Ponérmelo',
		quitar: 'Quitármelo',
		vistaPrevia: (nombre) => `Tu silueta con el pañuelo ${nombre}`
	},
	{
		categoria: 'sonido_dial',
		cartel: 'Sonidos',
		ver: 'sonidos',
		nombre: 'Sonidos del dial',
		que: 'El tic del dial al elegir una respuesta. Con el modo calma suena siempre el de serie.',
		pieza: 'sonido',
		poner: 'Ponerlo en el dial',
		quitar: 'Quitarlo del dial',
		vistaPrevia: (nombre) => `La pieza que suena: ${nombre}`
	},
	{
		categoria: 'ferro',
		cartel: 'Ferro',
		ver: 'ferro',
		nombre: 'Accesorios de Ferro',
		que: 'Lo que lleva encima Ferro. Puede ir con varios a la vez.',
		pieza: 'accesorio',
		poner: 'Ponérselo a Ferro',
		quitar: 'Quitárselo a Ferro',
		vistaPrevia: (nombre) => `Ferro, y encima: ${nombre}`
	},
	{
		categoria: 'terciopelo',
		cartel: 'Terciopelos',
		ver: 'terciopelos',
		nombre: 'Terciopelos del estuche',
		que: 'El forro del estuche donde se clavan tus insignias.',
		pieza: 'terciopelo',
		poner: 'Forrar el estuche',
		quitar: 'Quitarlo del estuche',
		vistaPrevia: (nombre) => `Estuche con el terciopelo ${nombre}`
	},
	{
		categoria: 'esmalte_interfaz',
		cartel: 'Interfaz',
		ver: 'interfaz',
		nombre: 'Esmaltes de la interfaz',
		que: 'El fondo y los paneles de todo el juego. Los textos y las señales no cambian.',
		pieza: 'esmalte',
		poner: 'Ponerlo en todo el juego',
		quitar: 'Volver al de serie',
		vistaPrevia: (nombre) => `Una pantalla del juego con el esmalte ${nombre}`
	}
];

/** Lo que no se vende: lo dan las insignias. Se elige en la trastienda. */
export const SOLO_SE_GANAN: readonly Seccion[] = [
	{
		categoria: 'portada',
		cartel: 'Portadas',
		ver: 'portadas',
		nombre: 'Portadas del Cuaderno',
		que: 'La tapa de tu Cuaderno. Las dan las insignias de aprendizaje.',
		pieza: 'portada',
		femenina: true,
		poner: 'Ponerla en el Cuaderno',
		quitar: 'Quitarla del Cuaderno',
		vistaPrevia: (nombre) => `Tu Cuaderno con la portada ${nombre}`
	},
	{
		categoria: 'anilla',
		cartel: 'Anillas',
		ver: 'anillas',
		nombre: 'Anillas del llavero',
		que: 'El aro del que cuelgan tus llaves. Las dan las insignias de maestría.',
		pieza: 'anilla',
		femenina: true,
		poner: 'Ponerla en el llavero',
		quitar: 'Quitarla del llavero',
		vistaPrevia: (nombre) => `Tu llavero: ${nombre}`
	}
];

/** La primera sección es la del mercado sin más. */
export const rutaDeSeccion = ({ ver }: Seccion): string =>
	ver === SECCIONES[0]!.ver ? '/mercado' : `/mercado?ver=${ver}`;

export const seccionDe = (ver: string | null): Seccion =>
	SECCIONES.find((s) => s.ver === ver) ?? SECCIONES[0]!;

/** «el esmalte», «la placa». */
export const conArticulo = ({ pieza, femenina }: Seccion): string => `${femenina ? 'la' : 'el'} ${pieza}`;

/** «Es tuyo» o «Es tuya». */
export const segun = ({ femenina }: Seccion, masculino: string, femenino: string): string =>
	femenina ? femenino : masculino;

/**
 * Lo que se enseña en una sección: lo que está a la venta, lo que ya se compró y lo que se gana. Lo de serie no se
 * vende, y lo de paradas a las que no se ha llegado aún no ha salido al mostrador.
 */
export const enElPuesto = (todos: readonly VistaCosmetico[], { categoria }: Seccion): VistaCosmetico[] =>
	todos
		.filter((c) => c.cosmetico.categoria === categoria && !c.cosmetico.de_serie)
		.filter((c) => c.tuyo || c.a_la_venta || seGana(c))
		// Primero lo que se vende. `sort` no mueve lo demás de su orden, que es el del catálogo.
		.sort((a, b) => Number(seGana(a)) - Number(seGana(b)));

/** No está en venta para nadie: lo da una insignia o un rango. */
export const seGana = ({ cosmetico, insignia }: VistaCosmetico): boolean =>
	cosmetico.precio === undefined && (insignia !== null || cosmetico.rango !== undefined);

/** Lo que pone en su etiqueta debajo del nombre: cómo está para quien mira. */
export function enLaEtiqueta(
	c: VistaCosmetico,
	seccion: Seccion,
	{ tiene, puesto }: { tiene: number; puesto: boolean }
): string | undefined {
	if (puesto) return segun(seccion, 'Puesto', 'Puesta');
	if (c.tuyo) return segun(seccion, 'Es tuyo', 'Es tuya');
	if (seGana(c)) return 'Se gana';
	return loQueFalta(c.cosmetico.precio ?? 0, tiene);
}

/** «Se gana con la insignia «Lija fina»». `insignia` es su nombre; de una secreta no se sabe. */
export function comoSeGana(c: VistaCosmetico, insignia: string | undefined, trato: Perfil['trato']): string {
	if (c.cosmetico.rango !== undefined) return `Se gana al llegar al rango «${rango(c.cosmetico.rango, trato)}»`;
	return insignia ? `Se gana con la insignia «${insignia}»` : 'Se gana con una insignia secreta';
}
