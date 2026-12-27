// Las portadas del Cuaderno (plan 3.11.2): su tapa. Van en un lienzo de 96 × 124, con el lomo a la izquierda (de x 0 a
// 12) y la tapa hasta x 96. Es SVG nuestro. Qué se ve en la tapa lo cuenta cada una; el lomo y las hojas son de todas.

export interface Tapa {
	/** El color de la tapa y el del lomo. */
	color: string;
	lomo: string;
	/** Lo que lleva la tapa. */
	dibujo: string;
}

const cada = (cuantos: number, que: (i: number) => string) => Array.from({ length: cuantos }, (_, i) => que(i)).join('');

/** La etiqueta de papel con su título, como las de las libretas de colegio. */
const etiqueta = (x: number, y: number, ancho: number) =>
	`<rect x="${x}" y="${y}" width="${ancho}" height="25" rx="2" fill="#f1e8cf" stroke="#2b231e" stroke-width=".8"/>
	<rect x="${x + 2}" y="${y + 2}" width="${ancho - 4}" height="21" rx="1" fill="none" stroke="#8a6414" stroke-width=".7"/>
	<text x="${x + ancho / 2}" y="${y + 12.5}" fill="#16332c" font-size="8.4">Cuaderno</text>
	<path d="M${x + 8} ${y + 18.5}H${x + ancho - 8}" stroke="#16332c" stroke-opacity=".55" stroke-width=".8" stroke-dasharray="1.6 1.2"/>`;

export const PORTADAS: Record<string, Tapa> = {
	// Hule con su trama de rombos, y una goma para que no se abra.
	portada_hule_verde: {
		color: '#1f5145',
		lomo: '#12302a',
		dibujo: `<g stroke="#5e9c8a" stroke-opacity=".34" stroke-width=".7">${cada(24, (i) => `<path d="M${i * 9 - 112} 0 ${i * 9 + 12} 124M${i * 9 + 12} 0 ${i * 9 - 112} 124"/>`)}</g>
			${etiqueta(23, 26, 52)}
			<path d="M84.5 0V124" stroke="#0a1a16" stroke-width="4.6"/><path d="M83.3 0V124" stroke="#4d7f70" stroke-width=".9"/>`
	},
	// Pautado y con margen, con el sello de entrada puesto deprisa y una grapa.
	portada_papel_de_oficio: {
		color: '#efe7d0',
		lomo: '#7a1f2b',
		dibujo: `<path d="M27 0V124" stroke="#b8291f" stroke-opacity=".75" stroke-width="1"/>
			<g stroke="#3b6ea5" stroke-opacity=".5" stroke-width=".7">${cada(15, (i) => `<path d="M12 ${14 + i * 7.5}H96"/>`)}</g>
			<text x="59" y="27" fill="#2b231e" font-size="10">Cuaderno</text><path d="M33 32H85M33 34H85" stroke="#2b231e" stroke-width=".8"/>
			<g stroke="#2b231e" stroke-opacity=".72" stroke-width="1.5" stroke-linecap="round" stroke-dasharray="5 1.6 8 1.6 3 1.6"><path d="M33 47H86M33 54.5H78M33 62H83"/></g>
			<g transform="rotate(-13 66 92)" fill="none" stroke="#8b2a36" stroke-opacity=".88"><rect x="42" y="80" width="46" height="23" rx="2.5" stroke-width="2.2"/><rect x="45" y="83" width="40" height="17" rx="1" stroke-width=".8"/><path d="M50 88.5H80M54 94.5H76" stroke-width="2.2" stroke-dasharray="6 1.5 3 1.5"/></g>
			<path d="M17 9 23 5" stroke="#5d6a64" stroke-width="1.8" stroke-linecap="round"/>`
	},
	// Tela con letras de oro y las uñas del abecedario en el corte.
	portada_diccionario: {
		color: '#5a1720',
		lomo: '#3b0d14',
		dibujo: `<rect x="18" y="7" width="66" height="110" rx="2" fill="none" stroke="#c9a23f" stroke-width="1.3"/><rect x="21" y="10" width="60" height="104" rx="1" fill="none" stroke="#c9a23f" stroke-width=".6"/>
			<text x="51" y="35" fill="#f0cf74" font-size="10.5">Cuaderno</text><path d="M36 41H66" stroke="#c9a23f"/>
			<path d="M51 38.8 53.2 41 51 43.2 48.8 41Z" fill="#c9a23f"/>
			<text x="51" y="80" fill="#f0cf74" font-size="27">A–Z</text>
			<path d="M39 96C44 91 48 101 51 95 54 101 58 91 63 96" fill="none" stroke="#c9a23f" stroke-width="1.2" stroke-linecap="round"/>
			${cada(7, (i) => `<path d="M96 ${11 + i * 15}A5.5 5.5 0 0 0 96 ${22 + i * 15}Z" fill="#f1e8cf" stroke="#2b0a10" stroke-width=".8"/><path d="M93 ${16.5 + i * 15}H95.5" stroke="#2b0a10" stroke-width="1.2"/>`)}`
	},
	// El azul del calco, con lo que se escribió encima marcado al revés y una esquina doblada.
	portada_papel_de_calco: {
		color: '#232a5c',
		lomo: '#141838',
		dibujo: `<path d="M12 124 96 20V46L33 124Z" fill="#fff" fill-opacity=".09"/><path d="M42 124 96 57V66L49 124Z" fill="#fff" fill-opacity=".07"/>
			<g fill="none" stroke="#b9c3f2" stroke-opacity=".62" stroke-width="1.5" stroke-linecap="round"><path d="M22 60C26 53 29 66 33 59S40 66 44 59 52 66 56 59M61 59C65 53 68 66 72 59"/><path d="M22 73C26 66 29 79 33 72S40 79 44 72M50 72C54 66 57 79 61 72S68 79 72 72 78 77 80 73"/><path d="M22 86C26 79 29 92 33 85S40 92 44 85 52 92 56 85"/></g>
			<text x="50" y="35" fill="#dfe4ff" font-size="12">Cuaderno</text><path d="M22 41H79" stroke="#b9c3f2" stroke-opacity=".6"/>
			<path d="M96 96V124H68Z" fill="#10142f"/><path d="M96 96 72 100.5C70 101 69 102.5 69 104L68 124Z" fill="#f1e8cf" stroke="#10142f" stroke-width=".8" stroke-linejoin="round"/>`
	},
	// Cartón de embalar con un dial a medio dibujar, y el lápiz metido en su presilla.
	portada_lapiz_de_ferran: {
		color: '#c19a68',
		lomo: '#6d4a26',
		dibujo: `<g stroke="#8d6a3f" stroke-opacity=".5" stroke-width=".8">${cada(26, (i) => `<path d="M${14 + ((i * 37) % 76)} ${4 + ((i * 53) % 116)}l${3 + (i % 3)} ${(i % 2) * 2 - 1}"/>`)}</g>
			<g fill="none" stroke="#33302c" stroke-opacity=".85" stroke-width="1.1"><circle cx="46" cy="76" r="25"/><circle cx="46" cy="76" r="19" stroke-width=".7"/><circle cx="46" cy="76" r="4.5"/><path d="M46 45V107M15 76H77" stroke-width=".6" stroke-dasharray="4 2"/><path d="M46 71.5V59" stroke-width="1.7"/>${cada(12, (i) => `<path d="M46 51V${i % 3 ? 54.5 : 57}" transform="rotate(${i * 30} 46 76)"/>`)}</g>
			<text x="45" y="30" fill="#33302c" font-size="10.5">Cuaderno</text><path d="M23 35C37 33.5 53 36 68 34" fill="none" stroke="#33302c" stroke-width="1" stroke-linecap="round"/>
			<path d="M82.5 14H90.5V100L86.5 112 82.5 100Z" fill="#e2bc5e" stroke="#33302c"/><path d="M85.2 20V100M87.8 20V100" stroke="#8a6414" stroke-width=".8"/><path d="M82.5 100H90.5L86.5 112Z" fill="#f3e3c3" stroke="#33302c"/><path d="M85.2 108 86.5 112 87.8 108Z" fill="#33302c"/><path d="M82.5 14V9A2 2 0 0 1 84.5 7H88.5A2 2 0 0 1 90.5 9V14Z" fill="#b8584c" stroke="#33302c"/><path d="M82.5 14H90.5V20H82.5Z" fill="#aeb7b2" stroke="#33302c"/>
			<path d="M78 56H95V65H78Z" fill="#6d4a26" stroke="#33302c"/>`
	},
	// Piel repujada con pespunte, cantoneras y su correa con hebilla.
	portada_piel_de_archivo: {
		color: '#6e3f22',
		lomo: '#43230f',
		dibujo: `<g fill="#43230f" fill-opacity=".34">${cada(30, (i) => `<ellipse cx="${16 + ((i * 29) % 78)}" cy="${5 + ((i * 47) % 116)}" rx="${3 + (i % 4)}" ry="${1.6 + (i % 3) * 0.6}"/>`)}</g>
			<rect x="17" y="6" width="73" height="112" rx="4" fill="none" stroke="#e8c79a" stroke-width="1.1" stroke-dasharray="3.4 2.2"/>
			<path d="M76 0H96V20ZM76 124H96V104Z" fill="#c9a23f" stroke="#43230f"/><path d="M86 5.5 90.5 10M86 118.5 90.5 114" stroke="#fff0b8" stroke-width="1.4" stroke-linecap="round"/>
			<rect x="28" y="22" width="48" height="24" rx="3" fill="#59301a" stroke="#43230f"/><text x="52" y="37.5" fill="#f0cf9c" font-size="9">Cuaderno</text>
			<path d="M0 71H96V84H0Z" fill="#43230f"/><path d="M0 73H96M0 82H96" stroke="#e8c79a" stroke-opacity=".7" stroke-width=".8" stroke-dasharray="2.6 1.8"/>
			<rect x="58" y="67.5" width="17" height="20" rx="2.5" fill="none" stroke="#17110a" stroke-width="5"/><rect x="58" y="67.5" width="17" height="20" rx="2.5" fill="none" stroke="#e2bc5e" stroke-width="3"/><path d="M58 77.5H70" stroke="#e2bc5e" stroke-width="2.6" stroke-linecap="round"/>`
	},
	// El papel de aguas de los libros buenos: cada una sale distinta. El lomo y las esquinas, de piel.
	portada_marmoleado: {
		color: '#23466b',
		lomo: '#4a1330',
		dibujo: `<g fill="none" stroke-width="3.6">${cada(17, (i) => {
			const y = i * 9 - 10;
			const color = ['#e9dcc0', '#a8283a', '#5e9c8a', '#e2bc5e'][i % 4];
			const aire = 7 + ((i * 5) % 6);
			return `<path stroke="${color}" d="M8 ${y}C20 ${y - aire} 24 ${y + aire + 6} 34 ${y + 3}S46 ${y - aire} 55 ${y + 2} 68 ${y + aire + 5} 76 ${y + 1} 90 ${y - aire} 100 ${y + 3}"/>`;
		})}</g>
			<g fill="none" stroke="#f6f0df" stroke-opacity=".75" stroke-width=".9">${cada(9, (i) => `<path d="M8 ${i * 16 + 1}C22 ${i * 16 - 8} 25 ${i * 16 + 15} 35 ${i * 16 + 5}S48 ${i * 16 - 6} 56 ${i * 16 + 5} 70 ${i * 16 + 14} 77 ${i * 16 + 4} 92 ${i * 16 - 5} 100 ${i * 16 + 6}"/>`)}</g>
			<path d="M74 0H96V22ZM74 124H96V102Z" fill="#4a1330"/><path d="M74 0 96 22M74 124 96 102" stroke="#e2bc5e"/>
			${etiqueta(25, 46, 54)}`
	}
};

export const PORTADA_DE_SERIE = 'portada_hule_verde';
