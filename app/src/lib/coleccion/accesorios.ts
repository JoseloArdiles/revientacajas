// Los accesorios de Ferro (plan 3.11.2), dibujados sobre `Cangrejo.svelte`: su lienzo es de 96 × 84, con el caparazón
// entre x 20 y 76 y los ojos en (40, 42) y (56, 42). Es SVG nuestro, sin degradados: así no hacen falta identificadores.
//
// Se pueden llevar todos a la vez, así que cada uno tiene su sitio. Y ninguno se acerca a la pinza de la izquierda,
// que es con la que señala.
//
// Van en su propio trozo: solo los descarga quien lleva alguno puesto o los mira en la tienda.

export interface Accesorio {
	dibujo: string;
	/** Va en la espalda, en el sitio de la llave de darle cuerda, y da vueltas con ella. */
	cuerda?: true;
}

/** El orden es el de ponérselos: lo de después va por encima. */
export const ACCESORIOS: Record<string, Accesorio> = {
	// En vez de la suya, una de cabeza de trébol, pulida y más grande.
	ferro_llave_de_laton: {
		cuerda: true,
		dibujo: `<path d="M48 31V13" fill="none" stroke="#5c3f0c" stroke-width="7.6" stroke-linecap="round"/>
			<g fill="#ffe08a" stroke="#5c3f0c" stroke-width="2"><circle cx="39.6" cy="9.6" r="6.6"/><circle cx="56.4" cy="9.6" r="6.6"/><circle cx="48" cy="0" r="6.6"/></g>
			<circle cx="48" cy="7.4" r="5" fill="#ffe08a"/>
			<path d="M48 30V13" fill="none" stroke="#ffe08a" stroke-width="4" stroke-linecap="round"/>
			<g fill="#14332c" stroke="#5c3f0c"><circle cx="39.2" cy="9.8" r="2.4"/><circle cx="56.8" cy="9.8" r="2.4"/><circle cx="48" cy="-.4" r="2.4"/></g>
			<path d="M43.6-3.4A5.4 5.4 0 0 1 48-5.6M35 7.4A5.4 5.4 0 0 1 38.4 4.4" fill="none" stroke="#fff" stroke-width="1.6" stroke-linecap="round"/>`
	},
	// Con su correa por el borde del caparazón: un tornillo pintado en la tapa dice lo que lleva.
	ferro_maletin: {
		dibujo: `<path d="M31 32C22 37 18.5 47 19.5 60" fill="none" stroke="#3a1d10" stroke-width="4" stroke-linecap="round"/>
			<path d="M31 32C22 37 18.5 47 19.5 60" fill="none" stroke="#a05a32" stroke-width="2" stroke-linecap="round"/>
			<path d="M14.5 62V58.5A2.5 2.5 0 0 1 17 56H23A2.5 2.5 0 0 1 25.5 58.5V62" fill="none" stroke="#3a1d10" stroke-width="2.4"/>
			<rect x="6" y="61" width="28" height="19" rx="2.6" fill="#8a4a28" stroke="#3a1d10" stroke-width="2"/>
			<path d="M7 68.6H33" stroke="#3a1d10" stroke-width="1.4"/><path d="M8.6 63.4H31" stroke="#c98a5c" stroke-width="1.4" stroke-linecap="round"/>
			<g fill="#f3dc9b" stroke="#3a1d10"><rect x="10.5" y="66.5" width="4.4" height="4.6" rx="1"/><rect x="25" y="66.5" width="4.4" height="4.6" rx="1"/></g>
			<path d="M17.4 76.6 21.4 72.6M20.8 71.4A2.3 2.3 0 1 0 23.3 73.9" fill="none" stroke="#f3dc9b" stroke-width="1.7" stroke-linecap="round"/>`
	},
	// Por debajo de los ojos, con un cabo suelto y sus flecos.
	ferro_bufanda: {
		dibujo: `<path d="M59 60.5 71 57C74 64 76.5 71 76 79L64.5 80.5C64.5 73 62.5 66 59 60.5Z" fill="#a8283a" stroke="#4d0f1a" stroke-width="1.8" stroke-linejoin="round"/>
			<path d="M62.3 67.7 73.7 64.6M64.3 74.3 75.6 72" stroke="#f1e8cf" stroke-width="2.6"/>
			<path d="M66 80.3V84M69 80V83.7M72 79.6V83.3M75 79.2V82.8" stroke="#4d0f1a" stroke-width="1.7" stroke-linecap="round"/>
			<path d="M19.5 49C33 56.5 63 56.5 76.5 49 79 53.5 78.5 58 75.5 61 62 67.5 34 67.5 20.5 61 17.5 58 17 53.5 19.5 49Z" fill="#a8283a" stroke="#4d0f1a" stroke-width="1.8" stroke-linejoin="round"/>
			<path d="M29.5 53.4 28 64M40 54.9 39.3 66M56 54.9 56.7 66" stroke="#f1e8cf" stroke-width="3"/>
			<path d="M23 52.7C27 54.5 31 55.4 35 56M47 56.9C55 56.9 66 55.6 73 52.7" fill="none" stroke="#fff" stroke-opacity=".32" stroke-width="1.4" stroke-linecap="round"/>
			<path d="M61 55 72 51.5C75 55 75 60 72 64L62 66C59 63 59 58 61 55Z" fill="#b93347" stroke="#4d0f1a" stroke-width="1.8" stroke-linejoin="round"/>`
	},
	ferro_pajarita: {
		dibujo: `<g fill="#2b5c94" stroke="#0f2740" stroke-width="1.8" stroke-linejoin="round"><path d="M48 58.5 35 52C32.5 56 32.5 61.5 35 65.5Z"/><path d="M48 58.5 61 52C63.5 56 63.5 61.5 61 65.5Z"/></g>
			<g fill="#f1e8cf"><circle cx="37.7" cy="56.3" r="1.3"/><circle cx="37.7" cy="61.3" r="1.3"/><circle cx="42" cy="58.8" r="1.3"/><circle cx="58.3" cy="56.3" r="1.3"/><circle cx="58.3" cy="61.3" r="1.3"/><circle cx="54" cy="58.8" r="1.3"/></g>
			<rect x="44.8" y="55" width="6.4" height="7.2" rx="1.8" fill="#3f79ba" stroke="#0f2740" stroke-width="1.6"/>`
	},
	// La llave de darle cuerda asoma por arriba, donde otros llevan el pompón. El suyo le cuelga a un lado.
	ferro_gorrito_de_lana: {
		dibujo: `<path d="M61 22C68 20 73 23 75.5 27.5" fill="none" stroke="#1d3b33" stroke-width="2" stroke-linecap="round"/>
			<circle cx="77" cy="31.5" r="5" fill="#f1e8cf" stroke="#1d3b33" stroke-width="1.6"/><path d="M74.5 30 79.5 33M77 28.5V34.5M79.5 30 74.5 33" stroke="#b9a981" stroke-linecap="round"/>
			<path d="M28.5 34C28.5 23 37 18.5 48 18.5S67.5 23 67.5 34Z" fill="#5e9c8a" stroke="#1d3b33" stroke-width="1.8" stroke-linejoin="round"/>
			<path d="M29.5 27.5 34 24 38.5 27.5 43 24 48 27.5 53 24 57.5 27.5 62 24 66.5 27.5" fill="none" stroke="#f1e8cf" stroke-width="2" stroke-linejoin="round"/>
			<path d="M26.5 32C39 27.5 57 27.5 69.5 32L70.5 38C58 33.5 38 33.5 25.5 38Z" fill="#46806f" stroke="#1d3b33" stroke-width="1.8" stroke-linejoin="round"/>
			<path d="M33 30.7V35.2M38.5 29.7V34.2M44.2 29.2V33.7M51.8 29.2V33.7M57.5 29.7V34.2M63 30.7V35.2" stroke="#1d3b33" stroke-opacity=".6" stroke-width="1.4"/>`
	},
	ferro_auriculares: {
		dibujo: `<path d="M21 42C19 16 77 16 75 42" fill="none" stroke="#1a1512" stroke-width="4.6"/><path d="M21 42C19 16 77 16 75 42" fill="none" stroke="#c9a23f" stroke-width="2"/>
			<path d="M20 55C17 63 24 68 31 65.5" fill="none" stroke="#1a1512" stroke-width="1.7" stroke-linecap="round"/>
			<g stroke="#120e0c" stroke-width="1.6"><rect x="14.5" y="37" width="10" height="18" rx="5" fill="#3a2f28"/><rect x="71.5" y="37" width="10" height="18" rx="5" fill="#3a2f28"/></g>
			<g fill="#c9a23f" stroke="#120e0c"><circle cx="19.5" cy="46" r="3.2"/><circle cx="76.5" cy="46" r="3.2"/></g>
			<path d="M17 41.5V39.8M74 41.5V39.8" stroke="#fff" stroke-opacity=".6" stroke-width="1.4" stroke-linecap="round"/>`
	},
	ferro_monoculo: {
		dibujo: `<path d="M63 45.5C67 50 65 56 69.5 58.5" fill="none" stroke="#5c3f0c" stroke-width="2.8" stroke-linecap="round"/>
			<path d="M63 45.5C67 50 65 56 69.5 58.5" fill="none" stroke="#ffe08a" stroke-width="1.5" stroke-dasharray="1.8 1.3"/>
			<circle cx="56" cy="42" r="8.4" fill="#e8f6f2" fill-opacity=".26" stroke="#5c3f0c" stroke-width="4"/><circle cx="56" cy="42" r="8.4" fill="none" stroke="#ffe08a" stroke-width="2"/>
			<path d="M51.6 40.5A5 5 0 0 1 54.6 37.3" fill="none" stroke="#fff" stroke-width="1.7" stroke-linecap="round"/>`
	},
	// Colgado de la pinza de descanso: la otra la necesita.
	ferro_farolillo: {
		dibujo: `<circle cx="85" cy="55" r="20" fill="#f6c66b" fill-opacity=".16"/><circle cx="85" cy="55" r="14.5" fill="#f6c66b" fill-opacity=".24"/>
			<path d="M85 31V42M79.5 46C79.5 40.5 90.5 40.5 90.5 46" fill="none" stroke="#1a1512" stroke-width="1.8" stroke-linecap="round"/>
			<path d="M78.5 47.5H91.5L93 62.5H77Z" fill="#ffe9b0" stroke="#1a1512" stroke-width="1.7" stroke-linejoin="round"/>
			<path d="M85 51C88 55 88.3 57.5 87.3 59.3A2.9 2.9 0 0 1 82.7 59.3C81.7 57.5 82 55 85 51Z" fill="#e8892b"/><path d="M85 55.5C86.3 57.5 86.3 59 85 60 83.7 59 83.7 57.5 85 55.5Z" fill="#fff6d8"/>
			<path d="M76.5 48 80 44H90L93.5 48ZM75.5 62H94.5V66.5H75.5Z" fill="#a8283a" stroke="#1a1512" stroke-width="1.7" stroke-linejoin="round"/>`
	}
};
