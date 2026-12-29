// Las anillas del llavero (plan 3.11.2): el aro del que cuelgan las llaves. Van en un lienzo de 120 × 120 con el centro
// en el medio, y de radio miden `RADIO`: así las llaves se cuelgan igual de todas. Es SVG nuestro.
//
// Cada una se distingue por cómo está hecha, no solo por el color: con contraste alto siguen siendo seis.

export const CENTRO = 60;
export const RADIO = 44;

export interface Anilla {
	/** Sus tres tonos: la luz, el metal y la sombra. */
	metal: [string, string, string];
	/** De qué grosor es el aro. Sin él, no hay aro: la anilla es solo lo que dice `dibujo`. */
	grosor?: number;
	/** Lo que lleva encima. `metal` es la referencia al degradado, para rellenar con él. */
	dibujo: (metal: string) => string;
}

const LATON: Anilla['metal'] = ['var(--metal-luz)', 'var(--metal)', 'var(--metal-sombra)'];
const HIERRO: Anilla['metal'] = ['var(--hierro-luz)', 'var(--hierro)', 'var(--hierro-sombra)'];
const PLATA: Anilla['metal'] = ['#ffffff', '#c3cccf', '#66747a'];
const ORO: Anilla['metal'] = ['#fff0b8', 'var(--pan-de-oro)', '#8a6414'];
const BRONCE: Anilla['metal'] = ['#e9b98a', '#b0743f', '#5a3417'];

/** Cuántos puntos se reparten por el aro, y qué hay en cada uno. `en` ya está girado: la parte de fuera es arriba. */
const alrededor = (cuantos: number, en: (i: number) => string): string =>
	Array.from(
		{ length: cuantos },
		(_, i) => `<g transform="rotate(${(i * 360) / cuantos} ${CENTRO} ${CENTRO})">${en(i)}</g>`
	).join('');

const circulo = (radio: number, resto: string) =>
	`<circle cx="${CENTRO}" cy="${CENTRO}" r="${radio}" fill="none" ${resto}/>`;

export const ANILLAS: Record<string, Anilla> = {
	// Dos vueltas de alambre, como las de un manojo de llaves de siempre: por la ranura se meten.
	anilla_de_hierro: {
		metal: HIERRO,
		grosor: 5.6,
		dibujo: () =>
			circulo(RADIO, 'stroke="#000" stroke-opacity=".55" stroke-width="1.1"') +
			`<path d="M57.5 13 63 19" stroke="#000" stroke-opacity=".7" stroke-width="1.7" stroke-linecap="round"/>`
	},
	// Lisa y torneada, con su cierre de rosca.
	anilla_de_laton: {
		metal: LATON,
		grosor: 5.6,
		dibujo: (metal) =>
			`<rect x="49" y="9.5" width="22" height="13" rx="4" fill="${metal}" stroke="var(--contorno)" stroke-width="1.6"/>
			<path d="M54 10.5V21.5M58 10.5V21.5M62 10.5V21.5M66 10.5V21.5" stroke="var(--metal-sombra)" stroke-width="1.3"/>`
	},
	// Eslabones: uno de cara y otro de canto.
	anilla_cadena_de_reloj: {
		metal: LATON,
		dibujo: (metal) =>
			alrededor(12, () =>
				`<ellipse cx="60" cy="16" rx="8.6" ry="5.6" fill="none" stroke="var(--contorno)" stroke-width="5.4"/>
				<ellipse cx="60" cy="16" rx="8.6" ry="5.6" fill="none" stroke="${metal}" stroke-width="3"/>`
			) +
			alrededor(12, () =>
				`<g transform="rotate(15 60 60)"><rect x="54.5" y="13.7" width="11" height="4.6" rx="2.3" fill="${metal}" stroke="var(--contorno)" stroke-width="1.3"/></g>`
			)
	},
	// Un cordón de dos hilos retorcidos.
	anilla_de_plata: {
		metal: PLATA,
		grosor: 6.4,
		dibujo: () =>
			alrededor(36, () =>
				'<path d="M57.4 19C58.6 17 61.4 15.6 62.6 13" fill="none" stroke="#3d484d" stroke-width="1.5" stroke-linecap="round"/><path d="M59.2 18.5C60.2 16.8 62.4 15.7 63.6 13.8" fill="none" stroke="#fff" stroke-width=".9" stroke-linecap="round"/>'
			)
	},
	// Ancha y plana, forrada de hojas de oro: se ve dónde acaba una y empieza la otra.
	anilla_de_pan_de_oro: {
		metal: ORO,
		grosor: 9,
		dibujo: () =>
			circulo(RADIO, 'stroke="#fff6cf" stroke-opacity=".55" stroke-width="8.4" stroke-dasharray="17 23 9 31 25 14 12 28"') +
			circulo(RADIO, 'stroke="#7a4d00" stroke-opacity=".28" stroke-width="8.4" stroke-dasharray="6 41 11 22 8 47" stroke-dashoffset="19"') +
			alrededor(9, (i) => `<path d="M58.5 ${11.8 + (i % 3)}L61 ${15 + (i % 2) * 2} 59.7 20" fill="none" stroke="#7a4d00" stroke-opacity=".6" stroke-width=".8"/>`)
	},
	// Un engranaje del reloj: doce dientes por fuera y las doce horas grabadas.
	anilla_de_la_torre: {
		metal: BRONCE,
		grosor: 8,
		dibujo: (metal) =>
			alrededor(24, () => `<path d="M56.8 13 57.8 7.4H62.2L63.2 13Z" fill="${metal}" stroke="var(--contorno)" stroke-width="1.3" stroke-linejoin="round"/>`) +
			circulo(RADIO, 'stroke="#2b1709" stroke-opacity=".5" stroke-width="5.6"') +
			alrededor(12, (i) =>
				i % 3 === 0
					? '<path d="M58.3 13.6V18.4M61.7 13.6V18.4" stroke="#ffe3bd" stroke-width="1.6"/>'
					: '<path d="M60 13.6V18.4" stroke="#ffe3bd" stroke-width="1.4"/>'
			)
	}
};

export const ANILLA_DE_SERIE = 'anilla_de_hierro';
