// De qué están hechas las placas de nombre, los terciopelos del estuche y los esmaltes de la interfaz (plan 3.11.2 y
// 3.11.3). Los del dial y los pañuelos están en `pinturas.ts`, que hace falta desde la portada; esto no.
//
// Encima de una placa y del terciopelo sí se escribe: que se lea lo comprueba `test/unidad/coleccion.spec.ts`.

export interface PlacaPintada {
	/** El color de la chapa y el de las letras. Son objetos: no cambian con la luz. */
	color: string;
	tinta: string;
	/** Lo que lleva encima si no es lisa: capas de `background`. */
	encima?: string;
	/** El grueso de la chapa, por debajo. */
	canto: string;
	/** La línea de dentro. Sin decirlo, no lleva. */
	filete?: string;
	/** El corte de la chapa: esquinas achaflanadas, rectas, redondas o mordidas. */
	corte: 'chaflan' | 'recto' | 'redondo' | 'mordido';
	/** El dibujo de los lados, de 24 × 24. Es SVG nuestro, del color de las letras. */
	adorno: string;
}

export const PLACA_DE_SERIE = 'placa_de_laton';

/** Las marcas de una regla, arriba y abajo. */
const REGLA = `repeating-linear-gradient(90deg, rgb(22 51 44 / 0.75) 0 1.5px, transparent 1.5px 8px)`;
/** La rosca del dial: la firma de Ferrán y Cía. Una marca por grado. */
const FERRAN = (marcas: string) =>
	`<circle cx="12" cy="12" r="9.2"/><circle cx="12" cy="12" r="2.6" fill="currentColor"/><path d="${marcas}"/>`;

export const PLACAS: Record<string, PlacaPintada> = {
	placa_de_laton: {
		color: 'var(--placa)',
		tinta: 'var(--sobre-placa)',
		encima: `var(--cepillado), linear-gradient(var(--placa-luz), var(--placa) 45%, var(--placa-sombra))`,
		canto: 'var(--placa-canto)',
		filete: 'rgb(0 0 0 / 0.3)',
		corte: 'chaflan',
		adorno: '<circle cx="12" cy="12" r="6"/><path d="M8 15.2 16 8.8"/>'
	},
	// Esmalte azul de frío, con la llave de la casa.
	placa_cerrajeria_del_norte: {
		color: '#23415c',
		tinta: 'var(--marfil-esfera)',
		encima: 'linear-gradient(165deg, rgb(255 255 255 / 0.2), transparent 38%)',
		canto: '#0f2132',
		filete: 'var(--marfil-esfera)',
		corte: 'recto',
		adorno:
			'<circle cx="12" cy="6" r="3.6"/><path d="M12 9.6V22M12 17h4M12 21h4"/><path d="M12 .6v1.8M6.6 6h-1.8M19.2 6h-1.8" stroke-width="1.4"/>'
	},
	// Zinc punzonado, con su regla por los dos lados.
	placa_pesos_y_medidas: {
		color: '#c3cbc6',
		tinta: 'var(--tinta-esfera)',
		encima: `${REGLA} 0 0 / 100% 5px no-repeat, ${REGLA} 0 100% / 100% 5px no-repeat, var(--cepillado), linear-gradient(rgb(255 255 255 / 0.4), transparent 45%, rgb(0 0 0 / 0.1))`,
		canto: '#5f6a65',
		corte: 'recto',
		adorno:
			'<path d="M12 3v17M7 20h10M4 6.5h16M4 6.5 1.6 13.5h4.8ZM20 6.5l-2.4 7h4.8Z"/><path d="M1.6 13.5a2.4 2.4 0 0 0 4.8 0M17.6 13.5a2.4 2.4 0 0 0 4.8 0"/>'
	},
	// El rojo de los coches, con sus dos franjas de marfil.
	placa_cocheras_municipales: {
		color: '#9c2a1f',
		tinta: 'var(--marfil-esfera)',
		encima: `linear-gradient(transparent 7px, var(--marfil-esfera) 7px 9px, transparent 9px calc(100% - 9px), var(--marfil-esfera) calc(100% - 9px) calc(100% - 7px), transparent 0),
			linear-gradient(rgb(255 255 255 / 0.18), transparent 40%)`,
		canto: '#4d120b',
		corte: 'redondo',
		adorno:
			'<path d="M5 6.5h14a2 2 0 0 1 2 2V17H3V8.5a2 2 0 0 1 2-2ZM12 6.5V3M8 2.6h8M3 12.2h18M9 6.5v5.7M15 6.5v5.7"/><circle cx="7.5" cy="19.2" r="2"/><circle cx="16.5" cy="19.2" r="2"/>'
	},
	// Hierro colado: el grano de la arena del molde y las letras en relieve.
	placa_fundiciones_del_puerto: {
		color: '#39423f',
		tinta: '#e9e4d3',
		encima: `radial-gradient(circle at 30% 30%, rgb(255 255 255 / 0.13) 0 0.7px, transparent 1.2px) 0 0 / 5px 4px,
			radial-gradient(circle at 70% 60%, rgb(0 0 0 / 0.4) 0 0.8px, transparent 1.3px) 0 0 / 4px 6px,
			linear-gradient(rgb(255 255 255 / 0.14), transparent 40%, rgb(0 0 0 / 0.25))`,
		canto: '#151a18',
		filete: 'rgb(233 228 211 / 0.45)',
		corte: 'recto',
		adorno:
			'<circle cx="12" cy="4.2" r="2.2"/><path d="M12 6.4V21M8 9.6h8M4 14c0 4.5 3.5 7 8 7s8-2.5 8-7M4 14l-1.6 2.6M4 14l3 1.4M20 14l1.6 2.6M20 14l-3 1.4"/>'
	},
	// Porcelana de recepción, con el doble filete de oro y las esquinas mordidas.
	placa_gran_hotel: {
		color: '#f3ecd8',
		tinta: '#5a1720',
		encima: 'linear-gradient(160deg, rgb(255 255 255 / 0.75), transparent 42%)',
		canto: '#9c7a2c',
		filete: '#a8812c',
		corte: 'mordido',
		adorno:
			'<path d="M4 17a8 8 0 0 1 16 0ZM2.5 20.5h19M12 9V6.5"/><circle cx="12" cy="5" r="1.5" fill="currentColor"/><path d="M7.5 14.5a5 5 0 0 1 2.5-2.8" stroke-width="1.2"/>'
	},
	// La esfera de un reloj, estirada: esmalte blanco y las marcas de los minutos por todo el borde.
	placa_la_puntual: {
		color: '#f8f6ee',
		tinta: 'var(--tinta-esfera)',
		encima: `repeating-linear-gradient(90deg, var(--tinta-esfera) 0 1.5px, transparent 1.5px 12px) 50% 0 / calc(100% - 3rem) 6px no-repeat,
			repeating-linear-gradient(90deg, var(--tinta-esfera) 0 1.5px, transparent 1.5px 12px) 50% 100% / calc(100% - 3rem) 6px no-repeat`,
		canto: 'var(--placa-canto)',
		filete: 'var(--placa-sombra)',
		corte: 'redondo',
		adorno:
			'<circle cx="12" cy="12" r="9.4"/><path d="M12 12 7.6 8.6M12 12l5.2-4" stroke-width="2.2"/><path d="M12 2.6v2M12 19.4v2M2.6 12h2M19.4 12h2" stroke-width="1.4"/>'
	},
	// Las tres de la casa Ferrán llevan su dial, con más marcas en cada grado: bronce, plata y pan de oro.
	placa_aprendiz: {
		color: '#6f4526',
		tinta: '#fbeed6',
		encima: 'var(--cepillado), linear-gradient(rgb(255 214 160 / 0.32), transparent 45%, rgb(0 0 0 / 0.22))',
		canto: '#371f0d',
		filete: 'rgb(251 238 214 / 0.5)',
		corte: 'chaflan',
		adorno: FERRAN('M12 2.8v3.4')
	},
	placa_oficial: {
		color: '#d3d9da',
		tinta: 'var(--tinta-esfera)',
		encima: `linear-gradient(100deg, transparent 18%, rgb(255 255 255 / 0.75) 30%, transparent 44% 62%, rgb(255 255 255 / 0.5) 72%, transparent 84%),
			linear-gradient(rgb(255 255 255 / 0.5), transparent 45%, rgb(0 0 0 / 0.12))`,
		canto: '#6b7678',
		filete: 'rgb(22 51 44 / 0.55)',
		corte: 'chaflan',
		adorno: FERRAN('M12 2.8v3.4M4 16.6l3-1.7M20 16.6l-3-1.7')
	},
	placa_maestria: {
		color: '#1a1714',
		tinta: 'var(--placa)',
		encima: `radial-gradient(120% 90% at 50% 0, rgb(226 188 94 / 0.26), transparent 60%)`,
		canto: '#000',
		filete: 'var(--placa)',
		corte: 'mordido',
		adorno: FERRAN('M12 2.8v3.4M21.2 12h-3.4M12 21.2v-3.4M2.8 12h3.4M5.5 5.5l2 2M18.5 5.5l-2 2M18.5 18.5l-2-2M5.5 18.5l2-2')
	}
};

export interface Forro {
	color: string;
	/** La silueta de la insignia que falta: se tiene que distinguir del forro. */
	hueco: string;
}

export const FORRO_DE_SERIE = 'terciopelo_verde';

/** Oscuros también de día, como el de serie: el estuche es un objeto. Se pintan con `forroDe`. */
export const TERCIOPELOS: Record<string, Forro> = {
	terciopelo_verde: { color: 'var(--terciopelo)', hueco: 'var(--terciopelo-hueco)' },
	terciopelo_granate: {
		color: 'light-dark(#5e1a26, #45111b)',
		hueco: 'light-dark(#b8848a, #a56f76)'
	},
	terciopelo_azul_noche: {
		color: 'light-dark(#1d3457, #13233f)',
		hueco: 'light-dark(#7f94b5, #6c81a3)'
	},
	terciopelo_ciruela: {
		color: 'light-dark(#46244f, #321839)',
		hueco: 'light-dark(#a183aa, #8b6d95)'
	}
};

export interface Interfaz {
	/** El valor de su ajuste, «Esmalte de la interfaz». */
	ajuste: 'serie' | 'azul-telegrafo' | 'gris-acero';
	/** Cada uno cambia solo un modo: el otro se queda como el de serie. */
	cambia?: 'noche' | 'dia';
	/** Fondo, paneles, ventanilla de código y papel. */
	superficies: [string, string, string, string];
}

export const INTERFAZ_DE_SERIE: Interfaz = {
	ajuste: 'serie',
	superficies: [
		'light-dark(#D8E4DC, #16332C)',
		'light-dark(#EEF4EF, #1F433A)',
		'light-dark(#F6F9F4, #0F2621)',
		'light-dark(#FAFCF7, #22483E)'
	]
};

/** Los mismos colores que `tokens.toml`: una pantalla de muestra no puede cambiar el `<html>` para enseñarlos. */
export const INTERFACES: Record<string, Interfaz> = {
	interfaz_azul_telegrafo: {
		ajuste: 'azul-telegrafo',
		cambia: 'noche',
		superficies: [
			'light-dark(#D8E4DC, #172C3D)',
			'light-dark(#EEF4EF, #203A50)',
			'light-dark(#F6F9F4, #0F2130)',
			'light-dark(#FAFCF7, #233F57)'
		]
	},
	interfaz_gris_acero: {
		ajuste: 'gris-acero',
		cambia: 'dia',
		superficies: [
			'light-dark(#DCE2E4, #16332C)',
			'light-dark(#F0F3F4, #1F433A)',
			'light-dark(#F7F9FA, #0F2621)',
			'light-dark(#FBFCFD, #22483E)'
		]
	}
};
