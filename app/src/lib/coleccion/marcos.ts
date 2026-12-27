// Los marcos de retrato (plan 3.11.2), dibujados sobre un lienzo de 120 × 120 con la ventana entre 22 y 98. Van por
// encima del retrato, así que alguno se asoma un poco: el toldo del escaparate y los dedos del guante.
//
// Es SVG nuestro. Los colores son los del material y no cambian con la luz, como los de los demás objetos.

/** Los cuatro listones, cortados a inglete: el de arriba coge la luz, y el de abajo, no. */
const listones = (arriba: string, derecha: string, abajo: string, izquierda: string) =>
	`<path fill="${izquierda}" d="M0 0 22 22V98L0 120Z"/><path fill="${derecha}" d="M120 0 98 22V98L120 120Z"/>
	<path fill="${arriba}" d="M0 0H120L98 22H22Z"/><path fill="${abajo}" d="M0 120H120L98 98H22Z"/>`;

/** De una pieza, con las esquinas redondeadas y su ventana. */
const deUnaPieza = (color: string, r: number) =>
	`<path fill="${color}" fill-rule="evenodd" d="M0 ${r}A${r} ${r} 0 0 1 ${r} 0H${120 - r}A${r} ${r} 0 0 1 120 ${r}V${120 - r}A${r} ${r} 0 0 1 ${120 - r} 120H${r}A${r} ${r} 0 0 1 0 ${120 - r}ZM22 22V98H98V22Z"/>`;

const CUATRO = [0, 90, 180, 270];
/** Lo mismo en las cuatro esquinas, o en los cuatro lados. */
const alrededor = (dibujo: string) =>
	CUATRO.map((g) => `<g transform="rotate(${g} 60 60)">${dibujo}</g>`).join('');

/** Un tornillo o un remache, con su punto de luz. */
const cabeza = (x: number, y: number, r: number, color: string, borde: string) =>
	`<circle cx="${x}" cy="${y}" r="${r}" fill="${color}" stroke="${borde}"/><circle cx="${x - r / 3}" cy="${y - r / 3}" r="${r / 3.2}" fill="#fff" fill-opacity=".7"/>`;

const LATON = 'var(--placa)';
const CANTO = 'var(--placa-canto)';
const ORO = 'var(--pan-de-oro)';
const MARFIL = 'var(--marfil-esfera)';

export const MARCOS: Record<string, string> = {
	// Barnizada, con su veta y las cantoneras de latón de los asientos.
	marco_madera_de_tranvia: `${listones('#b46d3b', '#7d4322', '#69361a', '#9a5a2e')}
		<g fill="none" stroke="#4a230f" stroke-opacity=".55">${alrededor('<path d="M9 6.5C34 3.5 60 9 111 5.5M15 12c30 3.5 52-3 90 1M20 17.5c20-2 55 2.5 80-.5"/>')}</g>
		<path d="M0 0 22 22M120 0 98 22M0 120 22 98M120 120 98 98" stroke="#3a1b0b" stroke-width="1.2"/>
		<path d="M1 1H119" stroke="#e3a877" stroke-opacity=".8"/>
		<rect x="21" y="21" width="78" height="78" fill="none" stroke="${CANTO}" stroke-width="4"/><rect x="21" y="21" width="78" height="78" fill="none" stroke="${LATON}" stroke-width="2"/>
		${alrededor(`<path d="M0 0H23L17 7 7 17 0 23Z" fill="${LATON}" stroke="${CANTO}"/>${cabeza(7, 7, 2.6, 'var(--placa-luz)', CANTO)}`)}`,

	// Cuatro pletinas y, en las esquinas, las escuadras que las sujetan.
	marco_hierro_remachado: `${listones('#7f8a85', '#56615c', '#434c48', '#6a7570')}
		<g fill="none" stroke="#fff" stroke-opacity=".28"><path d="M1 1H119M1 1V119"/></g>
		<path d="M22 22H98V98H22Z" fill="none" stroke="#222926" stroke-width="3"/>
		${alrededor('<path d="M1 1H34V21H21V34H1Z" fill="#606b66" stroke="#2a312e" stroke-width="1.5"/><path d="M2.5 32V2.5H32" fill="none" stroke="#fff" stroke-opacity=".34"/>')}
		${alrededor(`${cabeza(9, 9, 3.6, '#a7b2ad', '#262d2a')}${cabeza(26, 11, 3, '#97a39d', '#262d2a')}${cabeza(11, 26, 3, '#97a39d', '#262d2a')}${cabeza(48, 11, 3.2, '#a7b2ad', '#262d2a')}${cabeza(72, 11, 3.2, '#a7b2ad', '#262d2a')}`)}
		<g fill="#b4532a" fill-opacity=".6"><path d="M100 109c5-3 12 0 14 5-6 3-13 1-14-5ZM12 41c3 1 4 9 1 14-3-3-4-10-1-14Z"/></g>`,

	// El azul de los rótulos de andén, con su raya blanca y los desconchones de los años.
	marco_esmalte_de_estacion: `${deUnaPieza('#1d4a80', 13)}
		<path fill="#fff" fill-opacity=".17" d="M0 13A13 13 0 0 1 13 0H62L22 62V22 98L0 120Z"/>
		<rect x="6.5" y="6.5" width="107" height="107" rx="8" fill="none" stroke="#f6f3e6" stroke-width="3"/>
		<rect x="21" y="21" width="78" height="78" rx="2" fill="none" stroke="#f6f3e6" stroke-width="4"/>
		<path d="M13 .7H107M.7 13V107" stroke="#fff" stroke-opacity=".55" fill="none"/><path d="M13 119.3H107M119.3 13V107" stroke="#0b2140" stroke-width="1.5" fill="none"/>
		${alrededor(cabeza(14, 14, 3.4, LATON, '#0b2140'))}
		<g stroke="#f6f3e6" stroke-width="1.2"><path fill="#3a1d12" d="M99 .5 114 4l5 9-9-3-3-4-6-1ZM.8 84l5 4-1 7 3 5-7 3ZM60 113l7-2 6 3 4 5.5H56Z"/></g>
		<path fill="#b4532a" d="M108 4l7 3 2 4-6-3ZM2 88l2 2-1 6-1 2ZM62 115l5-1.5 5 3 1 2H61Z"/>`,

	// Una tienda de la calle: el toldo echado, la madera pintada y el reflejo en la luna.
	marco_escaparate: `<path fill="#fff" fill-opacity=".12" d="M58 22H74L36 98H22V94ZM82 22H88L50 98H44Z"/>
		${listones('#2f6b57', '#1f4b3d', '#1a4034', '#285c4b')}
		<g fill="none" stroke="#0e2620" stroke-width="1.2"><path d="M5 36H17V94H5ZM103 36H115V94H103ZM22 22V98H98V22"/></g>
		<g fill="none" stroke="#8fd0b9" stroke-opacity=".5"><path d="M6.2 93V37.2H16M104.2 93V37.2H114"/></g>
		<path fill="#143329" stroke="#0e2620" d="M0 100H120V120H0Z"/><path stroke="${ORO}" stroke-width="1.5" fill="none" d="M7 105H113V115H7Z"/>
		<path d="M0 100.7H120" stroke="#8fd0b9" stroke-opacity=".6"/>
		<g fill="${ORO}"><circle cx="60" cy="110" r="2.6"/><path d="M52 110 24 108.3v3.4ZM68 110l28-1.7v3.4Z"/></g>
		<path fill="#000" fill-opacity=".3" d="M22 30H98V35H22Z"/>
		${Array.from({ length: 8 }, (_, i) => `<path fill="${i % 2 ? MARFIL : '#8b2a36'}" stroke="#3d0f16" stroke-width=".8" d="M${i * 15} 3H${i * 15 + 15}V25a7.5 7.5 0 0 1-15 0Z"/>`).join('')}
		<path fill="#000" fill-opacity=".2" d="M0 19H120V25H0Z"/><path fill="${LATON}" stroke="${CANTO}" d="M0 .5H120V5H0Z"/>`,

	// Laca negra pintada a pincel, como los carros y los colectivos: volutas de oro, hojas y una flor en cada esquina.
	marco_filete_dorado: `${listones('#2f2a27', '#1c1917', '#151210', '#262220')}
		<path d="M1 1H119" stroke="#fff" stroke-opacity=".35"/>
		<g fill="none" stroke="${ORO}"><rect x="3.5" y="3.5" width="113" height="113" stroke-width="1.5"/><rect x="20.5" y="20.5" width="79" height="79" stroke-width="3"/></g>
		<g fill="none" stroke="#e9c974" stroke-width="2.2" stroke-linecap="round">${alrededor('<path d="M19 9C28 5 33 14 27 15.5 23 16 23 11.5 26 11.5M9 19C5 28 14 33 15.5 27 16 23 11.5 23 11.5 26"/><path d="M33 12c7-6 13 5 20 0M12 33c-6 7 5 13 0 20" stroke-width="1.6"/>')}</g>
		<g fill="#5e9c8a">${alrededor('<path d="M34 15c4 3 8 2 10-1-4-2-7-2-10 1ZM15 34c3 4 2 8-1 10-2-4-2-7 1-10Z"/>')}</g>
		<g fill="#c4372b" stroke="#e9c974" stroke-width=".8">${alrededor('<circle cx="11" cy="11" r="4.6"/>')}</g>
		<g fill="#e9c974">${alrededor('<circle cx="11" cy="11" r="1.5"/><circle cx="60" cy="12" r="1.8"/>')}</g>`,

	// El tablero de asomar la cara: cartón pintado, banderines, bombillas y una esquina ya doblada.
	marco_carton_de_feria: `<path fill="#c89a62" fill-rule="evenodd" d="M2 3 40 0 82 2 118 1 120 44 118 90 120 104 103 120 60 118 24 120 1 117 0 74 2 34ZM23 21 21 60 23 99 60 97 98 99 99 60 97 22 60 23Z"/>
		<path fill="#e9b23c" fill-rule="evenodd" d="M4 5H116V103L102 116H4ZM20 19V101H101V19Z"/>
		<path fill="#c4372b" d="${[0, 1, 2, 3, 4, 5].map((i) => `M${6 + i * 18.4} 5h16l-8 13Z`).join('')}"/>
		<path fill="#1d4a80" d="${[0, 1, 2, 3, 4].map((i) => `M${6 + i * 18.4} 116h16l-8-13Z`).join('')}"/>
		<g stroke="#8a5a1c" stroke-width=".8">${[30, 47, 64, 81].map((y) => `<circle cx="11.5" cy="${y}" r="4.2" fill="#fff6cf"/><circle cx="108.5" cy="${y}" r="4.2" fill="#fff6cf"/>`).join('')}</g>
		<path fill="none" stroke="#f0d5ab" stroke-width="2.5" d="M23 21 21 60 23 99 60 97 98 99 99 60 97 22 60 23Z"/><path fill="none" stroke="#7a5324" stroke-width="1" stroke-dasharray="2 2" d="M21.5 19.5 19.5 60 21.5 100.5 60 98.5 99.5 100.5 100.5 60 98.5 20.5 60 21.5Z"/>
		<path fill="#a87a45" stroke="#7a5324" d="M103 120 120 104 105 103.5Z"/>
		<path fill="#f1e8cf" fill-opacity=".85" stroke="#b9a77c" stroke-width=".6" d="M-3 12 11-4l7 6L4 18Z"/>`,

	// Cepillado a mano, con sus cuatro tornillos.
	marco_laton_cepillado: `${listones('var(--placa-luz)', 'var(--placa-sombra)', '#b38c36', LATON)}
		<g fill="none" stroke="#fff" stroke-opacity=".3" stroke-width=".7">${alrededor('<path d="M5 3.5H115M9 7H111M12 10.5H108M16 14H104M19 17.5H101"/>')}</g>
		<g fill="none" stroke="#6b4e0c" stroke-opacity=".3" stroke-width=".7">${alrededor('<path d="M7 5.3H113M10 8.8H110M14 12.3H106M17 15.8H103"/>')}</g>
		<path d="M0 0 22 22M120 0 98 22M0 120 22 98M120 120 98 98" stroke="${CANTO}" stroke-opacity=".7"/>
		<path d="M.7 119V.7H119" fill="none" stroke="#fff" stroke-opacity=".75" stroke-width="1.4"/><path d="M119.3 1V119.3H1" fill="none" stroke="${CANTO}" stroke-width="1.4"/>
		<rect x="21" y="21" width="78" height="78" fill="none" stroke="${CANTO}" stroke-width="2"/><path d="M98.5 22V98.5H22" fill="none" stroke="#fff" stroke-opacity=".7"/>
		${alrededor(`${cabeza(12, 12, 4.6, 'var(--placa)', CANTO)}`)}<path d="M9 15 15 9M105 9l6 6M108 104.5v7M8 108h8" stroke="${CANTO}" stroke-width="1.6"/>`,

	// Cabritilla blanca, con sus tres costuras y sus botones de nácar. Alguien lo sujeta para que no se mueva.
	marco_guante_blanco: `${listones('#fdfcf8', '#dcd8cb', '#cbc6b6', '#eeebe1')}
		<path d="M0 0 22 22M120 0 98 22M0 120 22 98M120 120 98 98" stroke="#a29d8d"/>
		<g fill="none" stroke="#8f8a79" stroke-width="1.2" stroke-dasharray="3 2.2">${alrededor('<path d="M8 6H112M14 11H106M19 16H101"/>')}</g>
		<rect x="21" y="21" width="78" height="78" fill="none" stroke="#8f8a79" stroke-width="1.5"/><path d="M.6 119V.6H119" fill="none" stroke="#fff"/>
		${[0, 90].map((g) => `<g transform="rotate(${g} 60 60)">${cabeza(11, 11, 4.8, '#e6e9f2', '#8d8fa0')}<path d="M9.5 11h0M12.5 11h0" stroke="#6b6d80" stroke-width="1.6" stroke-linecap="round"/></g>`).join('')}
		<path fill="#000" fill-opacity=".22" d="M50 90h56v10H50Z"/>
		<path fill="#fffefa" stroke="#8f8a79" stroke-width="1.4" stroke-linejoin="round" d="M46 120v-9c0-4 5-6 8-3V92a5.5 5.5 0 0 1 11 0V88a5.5 5.5 0 0 1 11 0v2a5.5 5.5 0 0 1 11 0v5a5 5 0 0 1 10 0c1 10-1 17-3 25Z"/>
		<path fill="none" stroke="#8f8a79" stroke-width="1.2" stroke-linecap="round" d="M65 92v13M76 90v15M87 95v11"/><path fill="none" stroke="#b8b3a3" stroke-dasharray="2.5 2" d="M64 110v10M73 109v11M82 110v10"/>`
};
