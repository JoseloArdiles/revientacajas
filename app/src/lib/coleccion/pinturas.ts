// De qué están hechos los cosméticos que ya se ven (plan 3.11.2): el esmalte del anillo del dial y la tela de los
// pañuelos. El nombre, el precio y cómo se consiguen los dice el núcleo; aquí solo está cómo se pintan.
//
// Son adornos: nunca van debajo de un texto ni significan nada. Donde el color ya es un token, se usa el token.

export interface Esmalte {
	color: string;
	/** Lo que lleva encima si no es liso: capas de `background`. */
	encima?: string;
}

/** El que lleva el dial si no se ha puesto otro. */
export const ESMALTE_DE_SERIE = 'esmalte_verde_botella';

export const ESMALTES: Record<string, Esmalte> = {
	esmalte_verde_botella: { color: 'var(--chapa)' },
	esmalte_granate: { color: 'var(--granate)' },
	esmalte_azul_telegrafo: { color: '#3b6ea5' },
	esmalte_cardenillo: { color: 'var(--cardenillo)' },
	esmalte_celadon: { color: '#bcd3c3' },
	esmalte_cobalto: { color: '#2340a8' },
	esmalte_burdeos: { color: '#4a1330' },
	esmalte_ambar_de_sodio: { color: 'color-mix(in oklab, var(--luz-sodio), var(--herrumbre) 32%)' },
	esmalte_lacre: { color: '#b8291f' },
	// Las picaduras del óxido, en dos tonos y sin que se note la repetición.
	esmalte_herrumbre_noble: {
		color: 'var(--herrumbre)',
		encima: `radial-gradient(circle at 30% 40%, rgb(60 20 8 / 0.5) 0 14%, transparent 24%) 0 0 / 11% 9%,
			radial-gradient(circle at 70% 60%, rgb(240 170 110 / 0.42) 0 10%, transparent 20%) 0 0 / 8% 13%`
	},
	// Las hojas de oro, puestas una al lado de otra: cada una coge la luz a su manera.
	esmalte_pan_de_oro: {
		color: 'var(--pan-de-oro)',
		encima: `conic-gradient(from 8deg, rgb(255 246 200 / 0.5) 0 31deg, rgb(110 70 0 / 0.16) 0 58deg,
			rgb(255 246 200 / 0.24) 0 97deg, transparent 0 128deg, rgb(255 246 200 / 0.42) 0 166deg,
			rgb(110 70 0 / 0.2) 0 201deg, rgb(255 246 200 / 0.3) 0 239deg, transparent 0 270deg,
			rgb(255 246 200 / 0.46) 0 303deg, rgb(110 70 0 / 0.14) 0 334deg, transparent 0)`
	},
	esmalte_nacar: {
		color: '#e8e2ea',
		encima: `conic-gradient(from 20deg, #f4d9e4, #d6e6f4, #dcf2e2, #f8ecd0, #f2d5e2, #d5d6f0, #daf1ee, #f7dfe0, #f4d9e4)`
	}
};

/** Con contraste alto o colores para daltonismo, el del dial es siempre este (plan 3.11.1, regla 3). */
export const ESMALTE_ACCESIBLE: Esmalte = { color: 'var(--tinta-esfera)' };

export interface Tela {
	color: string;
	/** El estampado: un cuadro que se repite, de `lado` unidades en un pañuelo de 100. Es SVG nuestro. */
	estampado?: { lado: number; dibujo: string };
}

const MARFIL = 'var(--marfil-esfera)';
const ORO = 'var(--pan-de-oro)';

export const TELAS: Record<string, Tela> = {
	panuelo_laton: { color: 'var(--placa)' },
	panuelo_granate: { color: 'var(--granate)' },
	panuelo_azul_telegrafo: { color: '#3b6ea5' },
	panuelo_cardenillo: { color: 'var(--cardenillo)' },
	panuelo_rojo_tranvia: { color: '#b8291f' },
	panuelo_tranvias: {
		color: '#23466b',
		estampado: {
			lado: 34,
			dibujo: `<g fill="var(--placa)"><path d="M5 9h18a2 2 0 0 1 2 2v9H3v-9a2 2 0 0 1 2-2Z"/><path d="M13 3h2v6h-2ZM8 2.4h12v1.4H8Z"/>
				<circle cx="8" cy="22" r="2.6"/><circle cx="20" cy="22" r="2.6"/></g>
				<path fill="#23466b" d="M5.4 11.4h4.4v4H5.4ZM11.8 11.4h4.4v4h-4.4ZM18.2 11.4h4.4v4h-4.4Z"/>
				<path fill="none" stroke="var(--placa)" stroke-width="1" stroke-dasharray="3 2" d="M0 29.5H34"/>`
		}
	},
	panuelo_fileteado: {
		color: 'var(--baquelita)',
		estampado: {
			lado: 40,
			dibujo: `<g fill="none" stroke="${ORO}" stroke-width="2.2" stroke-linecap="round">
				<path d="M4 30C4 16 18 14 19 23 19.5 29 11 29 12 24M36 10C36 24 22 26 21 17 20.5 11 29 11 28 16"/></g>
				<path fill="var(--cardenillo)" d="M6 13C10 7 15 8 17 11 13 14 9 15 6 13ZM34 27C30 33 25 32 23 29 27 26 31 25 34 27Z"/>
				<g fill="#b8291f"><circle cx="35" cy="36" r="2.6"/><circle cx="5" cy="4" r="2.6"/></g>
				<g fill="${ORO}"><circle cx="20" cy="37" r="1.5"/><circle cx="20" cy="3" r="1.5"/></g>`
		}
	},
	panuelo_lunares: {
		color: 'var(--granate)',
		estampado: {
			lado: 17,
			dibujo: `<g fill="${MARFIL}"><circle cx="4.25" cy="4.25" r="2.9"/><circle cx="12.75" cy="12.75" r="2.9"/></g>`
		}
	},
	panuelo_rayas_de_marinero: {
		color: MARFIL,
		estampado: { lado: 13, dibujo: '<path fill="#23466b" d="M0 3.4H13V9H0Z"/>' }
	},
	panuelo_cuadros_de_taller: {
		color: MARFIL,
		estampado: {
			lado: 18,
			dibujo: '<path fill="#a8402a" fill-opacity=".62" d="M0 0H9V18H0Z"/><path fill="#a8402a" fill-opacity=".62" d="M0 0H18V9H0Z"/>'
		}
	},
	panuelo_engranajes: {
		color: 'var(--hierro)',
		estampado: {
			lado: 32,
			dibujo: `<g fill="none" stroke="var(--tinta-esfera)"><circle cx="11" cy="11" r="5.6" stroke-width="3.4"/>
				<circle cx="11" cy="11" r="8.6" stroke-width="3.2" stroke-dasharray="3.38 3.37"/></g>
				<g fill="none" stroke="${MARFIL}"><circle cx="25" cy="24" r="3.4" stroke-width="2.2"/>
				<circle cx="25" cy="24" r="5.4" stroke-width="2.2" stroke-dasharray="2.12 2.12"/></g>`
		}
	},
	panuelo_billetes: {
		color: 'var(--terciopelo)',
		estampado: {
			lado: 36,
			dibujo: `<g transform="rotate(-18 13 12)"><path fill="${MARFIL}" d="M2 6H24V10.4A1.8 1.8 0 0 0 24 14V18H2V14A1.8 1.8 0 0 0 2 10.4Z"/>
				<path fill="#b8291f" d="M5 8.4H21V10.6H5Z"/><path stroke="var(--tinta-esfera)" d="M5 13H15M5 15.4H12"/></g>
				<g transform="rotate(24 27 29)"><path fill="var(--placa)" d="M19 25H35V33H19Z"/><path stroke="var(--tinta-esfera)" d="M21 28H32M21 30.4H28"/></g>`
		}
	},
	panuelo_matasellos: {
		color: MARFIL,
		estampado: {
			lado: 38,
			dibujo: `<g fill="none" stroke="var(--granate)" stroke-width="1.5"><circle cx="12" cy="13" r="8.6"/><circle cx="12" cy="13" r="5.4" stroke-width=".9"/>
				<path d="M8.4 11.6h7.2M8.4 14.4h7.2" stroke-width="1.3"/></g>
				<path fill="none" stroke="#23466b" stroke-width="1.4" d="M21 26c3-3 5 3 8 0s5 3 8 0M21 30c3-3 5 3 8 0s5 3 8 0M21 34c3-3 5 3 8 0s5 3 8 0"/>`
		}
	}
};

/** La misma regla que con el dial: liso y del color que más se distingue. */
export const TELA_ACCESIBLE: Tela = { color: 'var(--placa)' };
