// Los cuarenta sellos del golpe del día (A210, plan 3.11.2 y 4.6.5): cómo se llama cada uno, lo que vale y su dibujo.
// Pesan más que el resto del álbum, así que `SelloDeCorreos.svelte` no los trae: los descarga quien enseña alguno.
//
// Cada uno se dibuja alrededor del (0, 0) y cabe entre -36 y 36, con el suelo en 36. Son de una sola tinta, como los
// grabados de los años cuarenta, y los tonos los pone `SelloDeCorreos.svelte`:
//
//   (nada)  la tinta          m  media tinta          s  un velo          c  el papel, sin imprimir
//
//   l  línea en vez de mancha: f, fina; g, gruesa; x, más todavía

export interface Sello {
	/** Va detrás de «Sello 12 de 40: », en minúscula y con su artículo. */
	nombre: string;
	/** El valor facial, en céntimos. */
	valor: number;
	dibujo: string;
}

/** Un trazo. */
const p = (d: string, clase = '') => `<path${clase && ` class="${clase}"`} d="${d}"/>`;
/** Un círculo. */
const o = (x: number, y: number, r: number, clase = '') =>
	`<circle${clase && ` class="${clase}"`} cx="${x}" cy="${y}" r="${r}"/>`;
/** Varias piezas juntas, movidas o giradas. */
const g = (como: string, dentro: string) => `<g transform="${como}">${dentro}</g>`;

const serie = (n: number) => Array.from({ length: n }, (_, i) => i);
/** Dónde cae, a `radio` del centro, la parte `i` de una vuelta de `n`. La primera, arriba. */
const alrededor = (i: number, n: number, radio: number, x = 0, y = 0) => {
	const a = ((i / n) * 2 - 0.5) * Math.PI;
	return `${+(x + radio * Math.cos(a)).toFixed(1)} ${+(y + radio * Math.sin(a)).toFixed(1)}`;
};
/** Puntos sueltos: rayas sin largo, que con las puntas redondas se ven como puntos. */
const puntos = (n: number, radio: number, x = 0, y = 0) => serie(n).map((i) => `M${alrededor(i, n, radio, x, y)}h0`).join('');
/** Rayas que salen del centro, de un radio a otro. */
const rayas = (n: number, de: number, a: number, x = 0, y = 0) =>
	serie(n).map((i) => `M${alrededor(i, n, de, x, y)}L${alrededor(i, n, a, x, y)}`).join('');

const SUELO = p('M-39 30H39V37H-39Z', 'm');
const OLAS = p('M-39 31q5-5 10 0t10 0 10 0 10 0 10 0 10 0 10 0 10 0', 'l c');
/** Una rueda de la cerradura, con la muesca arriba. */
const RUEDA = p('M3-11.1A11.5 11.5 0 1 1-3-11.1V-4H3Z') + o(0, 2, 2.6, 'c');
/** Una llave que cuelga del (0, 0). */
const LLAVE = o(0, 6, 5, 'l g') + p('M0 11V32', 'l g') + p('M1 21H8V25H1ZM1 28H6V32H1Z');
/** Una rueda de carro. */
const deCarro = (x: number) => o(x, 24, 9.5) + o(x, 24, 6.5, 'c') + p(rayas(6, 0, 7, x, 24), 'l f') + o(x, 24, 2);

const DIBUJOS: readonly [nombre: string, dibujo: string][] = [
	[
		'la Estación del Norte',
		SUELO +
			p('M-32 30V0H-21V-11A21 21 0 0 1 21-11V0H32V30ZM-35-3H-19V1H-35ZM19-3H35V1H19Z') +
			p('M-16 30V-10A16 16 0 0 1 16-10V30Z', 'c') +
			p('M-16 6H16M-16 18H16M-8 6V30M0 6V30M8 6V30', 'l f') +
			o(0, -8, 9) + o(0, -8, 6.8, 'c') + p('M0-13V-8L3.5-6', 'l f') +
			p('M-29 6h5v8h-5ZM-29 18h5v8h-5ZM24 6h5v8h-5ZM24 18h5v8h-5Z', 'c') +
			p('M-39 34H39', 'l c f')
	],
	[
		'los casilleros del barrio',
		p('M-34-33H34V33H-34Z') +
			p(serie(9).filter((i) => i !== 4).map((i) => `M${-31 + (i % 3) * 21.5} ${-30 + Math.floor(i / 3) * 20.5}h19v18h-19Z`).join(''), 'm') +
			p(serie(9).filter((i) => i !== 4).map((i) => `M${-27 + (i % 3) * 21.5} ${-26 + Math.floor(i / 3) * 20.5}h11v4h-11Z`).join(''), 'c') +
			p(serie(9).filter((i) => i !== 4).map((i) => `M${-21.5 + (i % 3) * 21.5} ${-17 + Math.floor(i / 3) * 20.5}h0`).join(''), 'l c') +
			p('M-9.5-9.5h19v18h-19Z', 'c') +
			p('M-8-4H8V7H-8ZM-8-4 0 2.5 8-4', 'l f') +
			p('M-9.5-9.5-20-13V13L-9.5 8.5Z') + o(-16.5, 0, 1.4, 'c')
	],
	[
		'la balanza del Mercado',
		SUELO +
			p('M-14 25H14V30H-14ZM-2.5-24H2.5V25H-2.5Z') + o(0, -27, 4) +
			p('M-26-14Q-10-24 0-22T26-20', 'l g') +
			p('M-26-14-36 9M-26-14-16 9M26-20 16 3M26-20 36 3', 'l f') +
			o(-31, 4, 4.6, 'm') + o(-21, 4, 4.6, 'm') + o(-26, -3, 4.6, 'm') +
			p('M21-7H31L33 3H19Z') + o(26, -9.5, 3, 'l') +
			p('M-38 9H-14A12 9 0 0 1-38 9ZM14 3H38A12 9 0 0 1 14 3Z')
	],
	[
		'los rótulos de la Calle de los Oficios',
		p('M-39-37H-27V37H-39Z', 'm') + p('M-39-22h12M-39-6h12M-39 10h12M-39 26h12M-33-37v15M-33-6v16M-33 26v11', 'l c f') +
			p('M-27-28H28', 'l g') + p('M-27-8C-14-8-9-16-9-27', 'l') + o(30, -28, 3) +
			p('M-12-27V-18M22-27V-18', 'l f') +
			p('M-20-18H30V12Q30 17 25 17H16L5 27-6 17H-15Q-20 17-20 12Z') +
			p('M-16.5-14.5H26.5V13.5H14.5L5 22-4.5 13.5H-16.5Z', 'l c f') +
			o(-1, 7, 3.6, 'l c') + o(11, 7, 3.6, 'l c') + p('M1 4 12-11M9 4-2-11', 'l c')
	],
	[
		'el faro del Puerto',
		p('M0-22 39-36V-10ZM0-22-39-36V-10Z', 'c') +
			p('M-39 26H39V37H-39Z') + OLAS +
			p('M-26 30C-22 20-12 18 0 18S22 20 26 30Z', 'm') +
			p('M-7-14H7L12 22H-12Z') + p('M-8.3-4H8.3L9.4 4H-9.4ZM-10.6 13H10.6L11.7 20H-11.7Z', 'c') +
			p('M-6-28H6V-15H-6Z', 'c') + p('M-6-28V-15M6-28V-15M0-28V-15', 'l f') +
			p('M-8-28 0-36 8-28ZM-11-17H11V-13H-11Z')
	],
	[
		'la lámpara del Archivo',
		p('M-20-6H20L36 28H-36Z', 'c') +
			p('M-25-6C-25-23-14-28 0-28S25-23 25-6Z') + p('M-19-11C-18-19-12-23-4-24', 'l c') +
			p('M0-6V16', 'l g') + p('M-13 15H13V20H-13Z') + p('M13-6V3', 'l f') + o(13, 5, 2) +
			p('M0 25C-10 19-23 19-35 22V34C-23 31-10 31 0 36 10 31 23 31 35 34V22C23 19 10 19 0 25Z') +
			p('M-29 26C-20 24-12 25-5 28M29 26C20 24 12 25 5 28M-29 30C-20 28.5-12 29-5 32M29 30C20 28.5 12 29 5 32', 'l c f')
	],
	[
		'el teléfono de la Jefatura',
		SUELO +
			p('M-11-12H11L25 22H-25ZM-30 22H30V30H-30Z') +
			p('M-31-16C-31-28-16-31 0-31S31-28 31-16V-10H16V-16C6-20-6-20-16-16V-10H-31Z') +
			p('M-24-20C-20-26-10-27 0-27', 'l c f') +
			o(0, 7, 12.5, 'c') + p(puntos(9, 8.6, 0, 7), 'l g') + o(0, 7, 3.6)
	],
	[
		'la ruleta del Casino Oriente',
		o(0, 0, 35) + o(0, 0, 31.5, 'c') +
			p(serie(9).map((i) => `M${alrededor(i * 2, 18, 20)}L${alrededor(i * 2, 18, 31)}A31 31 0 0 1 ${alrededor(i * 2 + 1, 18, 31)}L${alrededor(i * 2 + 1, 18, 20)}Z`).join('')) +
			o(0, 0, 20, 'm') + o(0, 0, 20, 'l f') + o(0, 0, 13.5, 'l c f') +
			p('M-10-10 10 10M-10 10 10-10', 'l c g') + o(0, 0, 5.5) + o(0, 0, 2.6, 'c') + o(17, -18, 3.4, 'c') + o(17, -18, 3.4, 'l f')
	],
	[
		'la escalinata del Ayuntamiento',
		p('M0-22V-36', 'l f') + p('M0-36H14L10.5-32 14-28H0Z') +
			p('M-28-4H28V17H-28Z', 'm') + p('M-31-7 0-23 31-7V-3H-31Z') + o(0, -12, 3.4, 'c') +
			p('M-28-2h6v19h-6ZM-16-2h6v19h-6ZM10-2h6v19h-6ZM22-2h6v19h-6Z', 'c') +
			p('M-6 17V5A6 6 0 0 1 6 5V17Z') +
			p('M-32 18H32V22H-32ZM-35 23.5H35V27.5H-35ZM-39 29H39V37H-39Z') + p('M-39 33H39', 'l c f')
	],
	[
		'la campanilla del Gran Hotel',
		SUELO +
			p('M-23 12A23 23 0 0 1 23 12ZM-3-11V-17H3V-11ZM-7-22H7V-16H-7Z') + p('M-15 6A17 17 0 0 1-4-6', 'l c g') +
			p('M-27 12H27V17H-27Z', 'm') + p('M-32 17H32V25L36 30H-36L-32 25Z') +
			p('M-30-8-36-12M-21-20-25-27M30-8 36-12M21-20 25-27', 'l')
	],
	[
		'el cartucho de Correos',
		p('M-39-28H8A26 26 0 0 1 34-2V37H14V2A8 8 0 0 0 6-6H-39Z', 'c') +
			p('M-39-28H8A26 26 0 0 1 34-2V37M14 37V2A8 8 0 0 0 6-6H-39', 'l g') +
			p('M11 14H37V20H11Z') +
			p('M-24-25H2V-9H-24Z') + p('M-28-22h4v10h-4ZM2-22h4v10h-4Z', 'm') + p('M-19-25V-9M-3-25V-9', 'l c f') +
			p('M-38-21h6M-38-13h6', 'l f') +
			p('M-34 5H2V29H-34Z', 'c') + p('M-34 5H2V29H-34ZM-34 5-16 19 2 5M-34 29-21 15M2 29-11 15', 'l')
	],
	[
		'el tranvía de la Línea 1',
		p('M-39-31H39', 'l f') + p('M-7-22 0-31 7-22', 'l') + SUELO +
			p('M-24-17C-24-21-20-24-15-24H15C20-24 24-21 24-17V22A4 4 0 0 1 20 26H-20A4 4 0 0 1-24 22Z') +
			p('M-11-21H11V-13H-11Z', 'c') + p('M-1.5-18.5.5-19.5V-15', 'l') +
			p('M-20-9H-7V6H-20ZM-5-9H5V6H-5ZM7-9H20V6H7Z', 'c') + p('M-24 10H24', 'l c f') +
			o(0, 18, 4.6, 'c') + p('M-20 17H-9M9 17H20', 'l c') +
			p('M-16 26H16V30H-16Z') + p('M-15 30-20 37M15 30 20 37', 'l c')
	],
	[
		'el estandarte de los Gremios',
		p('M-28-31H28', 'l g') + o(-31, -31, 3.4) + o(31, -31, 3.4) +
			p('M-23-29H23V14L0 30-23 14Z') + p('M-19-25H19V12L0 25-19 12Z', 'l c f') +
			p(rayas(8, 8, 13.5, 0, -6), 'l c g') + o(0, -6, 10, 'c') + o(0, -6, 4.2) +
			p('M-8 11H8', 'l c') + p('M-23 14V24M23 14V24', 'l') + p('M-25.5 24h5v7h-5ZM20.5 24h5v7h-5Z')
	],
	[
		'la Torre del Reloj',
		p('M-39 37V18L-29 10-19 18V37ZM19 37V22L29 14 39 22V37Z', 'm') + p('M-31 21h5v6h-5ZM27 25h5v6h-5Z', 'c') +
			p('M-14-14H14V37H-14ZM-18-18H18V-13H-18ZM-13-18 0-37 13-18Z') +
			o(0, 0, 11.5, 'c') + p(puntos(12, 9), 'l f') + p('M0-7V0L5 3', 'l') +
			p('M-5 37V23A5 5 0 0 1 5 23V37Z', 'c') +
			p('M-34-10q3-3 5 0 2-3 5 0M22-22q3-3 5 0 2-3 5 0M26-6q2-2 4 0 2-2 4 0', 'l f')
	],
	[
		'la Maqueta del Banco',
		o(0, -34, 2.8) +
			p('M-28 22V-6A28 26 0 0 1 28-6V22Z', 'c') + p('M-28 22V-6A28 26 0 0 1 28-6V22', 'l') +
			p('M-17 22V5H17V22ZM-21 5 0-9 21 5Z') + p('M-13 8V19M-8 8V19M8 8V19M13 8V19', 'l c') +
			p('M-4 22V13A4 4 0 0 1 4 13V22Z', 'c') + p('M-21 3C-21-9-17-16-10-20', 'l m') +
			p('M-34 22H34V27H-34ZM-30 27H30V33H-30Z') + p('M-10 30H10', 'l c f')
	],
	[
		'la lata de la Conservera',
		g(
			'translate(0 5) scale(.96)',
			p('M-28-26H28A6 6 0 0 1 34-20V20A6 6 0 0 1 28 26H-28A6 6 0 0 1-34 20V-20A6 6 0 0 1-28-26Z') +
				p('M-26-21H26V21H-26Z', 'c') +
				p([-13, 0, 13].map((y) => `M-24 ${y}C-20 ${y - 7}-8 ${y - 7} 12 ${y - 4}V${y + 4}C-8 ${y + 7}-20 ${y + 7}-24 ${y}Z`).join('')) +
				p('M-18-14h0M-18-1h0M-18 12h0', 'l c') + p('M-12-17q3 4 0 8M-12-4q3 4 0 8M-12 9q3 4 0 8', 'l c f') +
				p('M8-29H20V29H8Z', 'm') + p('M8-29H20V29H8ZM12-29V29', 'l f') + p('M14-29V-35M8-35H20', 'l g')
		)
	],
	[
		'la puerta redonda del Banco Central',
		p('M-39-22H-26V-12H-39ZM-39 12H-26V22H-39Z') + o(2, 0, 34) + o(2, 0, 29, 'm') + p(puntos(16, 31.6, 2), 'l c') +
			o(2, 0, 22) + o(2, 0, 22, 'l c f') + p(rayas(6, 0, 16, 2), 'l c g') + o(2, 0, 12, 'l c') + o(2, 0, 5, 'c') + o(2, 0, 2)
	],
	[
		'el sombrero y el bastón del Jefe',
		p('M-22 0C-26-24-14-34-2-27 10-34 26-24 22 0Z') + p('M-22-8Q0 0 22-8V-2Q0 6-22-2Z', 'c') +
			p('M-37 0C-24-6 24-6 37 0 30 9-30 9-37 0Z') + p('M-14-22C-10-26-7-26-4-23', 'l c f') +
			p('M-34 31 17 21', 'l x') + o(27, 19, 7, 'l g') + p('M14 18 15.5 26 20 25 18.5 17Z')
	],
	[
		'los auriculares de Reme',
		p('M-24 4V-6A24 24 0 0 1 24-6V4', 'l g') + p('M-24-6A24 24 0 0 1 24-6', 'l c f') +
			p('M-31 0H-20V20H-31Q-36 20-36 14V6Q-36 0-31 0ZM20 0H31Q36 0 36 6V14Q36 20 31 20H20Z') +
			p('M-28 4V16M28 4V16', 'l c f') +
			p('M-10-6h0M-3-6h7M12-6h0M-8 2h7M7 2h0', 'l g') +
			p('M-16 30H18V35H-16ZM-8 24h4v6h-4Z') + p('M-14 24 13 20', 'l g') + o(14, 17, 4)
	],
	[
		'el carrito del Tuerto',
		p('M-32-32H28L33-18H-37Z') + p('M-22-32H-12L-13-18H-24ZM-2-32H8L10-18H-2ZM18-32H28L33-18H21Z', 'c') +
			p('M-32-32H28L33-18H-37Z', 'l f') +
			p('M-31-18V-2M27-18V-2', 'l') + o(-19, -7, 4, 'm') + p('M-10-13h5v10h-5ZM0-9H12V-3H0Z', 'm') + o(19, -8, 4, 'l') +
			p('M-34-3H30V17H-34Z') + p('M-30 1H-4V13H-30ZM0 1H26V13H0Z', 'l c f') + p('M-20 7H-14M10 7H16', 'l c') +
			p('M30 1H39', 'l g') + deCarro(-21) + deCarro(17)
	],
	[
		'la pluma del Escribano',
		SUELO +
			p('M2 8C-6-10 4-30 30-37 34-18 24 2 8 8Z') + p('M4 12C8-8 18-22 27-32', 'l c f') +
			p('M20-24 28-20M14-16 24-10M10-7 18-1', 'l c f') +
			p('M-10 6H10V12H-10ZM-15 12H15L21 30H-21Z') + p('M-11 17H11V26H-11Z', 'c') + p('M-7 20H7M-7 23H3', 'l f')
	],
	[
		'la palanqueta del Palanca',
		SUELO +
			p('M-6-4H32V30H-6Z', 'm') + p('M-2 0H28V26H-2Z', 'l f') + o(13, 13, 7) + o(13, 13, 4, 'c') + p('M13 9V13', 'l f') +
			p('M-31 28-7-19C-3-27-14-33-20-27', 'l x') + p('M-31 28-7-19', 'l c f') +
			p('M-2-20 6-26M1-12 11-14M-4-28-2-36', 'l')
	],
	[
		'el sombrero de la inspectora Montero',
		p('M-24-6C-28-28-16-37-1-31 14-37 28-28 24-6Z') + p('M-24-13Q0-4 24-13V-6Q0 3-24-6Z', 'c') +
			p('M-39-3C-26-9-12-5 0-5S26-9 39-3C32 8 16 5 0 5S-32 8-39-3Z') +
			p('M-11 13 0 9 11 13V24Q10 32 0 36-10 32-11 24Z') +
			p('M0 14 2.5 20 9 20.5 4 24.5 5.5 31 0 27.5-5.5 31-4 24.5-9 20.5-2.5 20Z', 'c')
	],
	[
		'Ferro, el cangrejo de cuerda',
		p('M0-6V-20', 'l g') + o(-6, -25, 5, 'l g') + o(6, -25, 5, 'l g') +
			p('M-18 12-32 20M-15 18-27 29M18 12 32 20M15 18 27 29M-19 4-28-4M19 4 28-4', 'l g') +
			p('M-24 8C-24-5-12-9 0-9S24-5 24 8 12 25 0 25-24 21-24 8Z') +
			p('M-25-4A9.5 9.5 0 1 1-27-21L-24-12ZM25-4A9.5 9.5 0 1 0 27-21L24-12Z') +
			o(-8, 4, 5, 'c') + o(8, 4, 5, 'c') + o(-7, 5, 2.2) + o(7, 5, 2.2) +
			p('M-8 16Q0 21 8 16', 'l c') + p('M-17 8h0M17 8h0M-15 14h0M15 14h0', 'l c f')
	],
	[
		'el gato del tejado',
		p('M-32-30h0M-20-22h0M26-32h0M32-18h0M-30-10h0', 'l c') +
			p('M17-4H29V22H17ZM14-8H32V-3H14Z', 'm') +
			p('M-39 37V24L-2 10 39 26V37Z') + p('M-28 26-12 37M-16 21 6 37M-4 17 22 37M10 21 32 37', 'l c f') +
			p('M10 9C22 11 26 1 20-6', 'l g') +
			p('M-12 14C-17-2-12-10-9-13-12-18-12-25-10-33L-4-28H4L10-33C12-25 12-18 9-13 12-10 17-2 12 14Z') +
			p('M-9-12Q0-7 9-12L8-8Q0-3-8-8Z', 'c') + p('M-4.5-20h0M4.5-20h0', 'l c')
	],
	[
		'el dial de Ferrán',
		o(0, 0, 35) + o(0, 0, 30.5, 'c') + p(rayas(40, 26.5, 29), 'l f') + p(rayas(8, 22.5, 29), 'l') +
			o(0, 0, 17) + p(puntos(20, 15.4), 'l c f') + p('M-3.5-15H3.5L0-26Z') + o(0, 0, 9, 'm') + o(0, 0, 9, 'l c f') +
			p('M0-7V7', 'l c')
	],
	[
		'las ruedas y su cerca',
		p('M-39-30H39V-17H-39Z') + p('M-35-26.5H35', 'l c f') +
			p('M-28-18h6v7h-6ZM-3-18h6v7h-6ZM22-18h6v7h-6Z') +
			p('M-39 8H39', 'l g') +
			g('translate(-25 8)', RUEDA) + g('translate(0 8)', RUEDA) + g('translate(25 8) rotate(130)', RUEDA) +
			p('M-29 28-26 31-20 25M-4 28-1 31 5 25', 'l') + p('M22 30h6', 'l')
	],
	[
		'la manivela',
		p('M12-29A35 35 0 0 1 32-10M32-10l-7-3M32-10l2-8', 'l') +
			o(0, 4, 23, 'l f') + p('M0 4V-22M0 4 22.5 17M0 4-22.5 17', 'l x') +
			o(0, -23, 7) + o(24, 18, 7) + o(-24, 18, 7) + p('M-3-25A4 4 0 0 1 0-27M21 16A4 4 0 0 1 24 14M-27 16A4 4 0 0 1-24 14', 'l c f') +
			o(0, 4, 10.5) + o(0, 4, 6, 'c') + p('M-3 4H3', 'l')
	],
	[
		'el estetoscopio',
		g(
			'translate(-1 3) scale(.9)',
			p('M-25-30C-30-12-20 0-10 4M7-30C12-12 2 0-8 4', 'l g') + p('M-31-33-22-28M13-33 4-28', 'l x') +
				p('M-9 4C-9 24 6 36 17 28 26 21 23 12 23 6', 'l g') +
				o(23, -4, 11) + o(23, -4, 7.5, 'c') + o(23, -4, 3) + p('M37-10Q40-4 37 2', 'l f')
		)
	],
	[
		'la lupa de joyero',
		p('M10 12 30 32', 'l x') + p('M14 16 29 31', 'l c f') + o(-6, -5, 25) + o(-6, -5, 20.5, 'c') +
			p('M-20-9-14-18H2L8-9-6 9Z') + p('M-20-9H8M-14-18-10-9-6 9-2-9 2-18M-10-9-6-18-2-9', 'l c f') +
			p('M8-22l3-5M14-15l6-3', 'l f')
	],
	[
		'la hucha',
		SUELO +
			o(-2, -28, 7) + o(-2, -28, 4.6, 'c') + p('M-2-31V-25', 'l f') +
			p('M-26 5C-32 5-34-4-28-5', 'l') +
			p('M-17 18h10v12h-10ZM9 18h10v12h-10ZM11-14 21-22V-8ZM23-3H35V9H23Z') +
			p('M-27 6C-27-9-14-16 0-16S28-9 28 6 14 25 0 25-27 21-27 6Z') +
			p('M-10-12H6', 'l c') + p('M17-3h0', 'l c g') + p('M29 1V5M32.5 1V5M8 6C10 12 16 13 20 11', 'l c f')
	],
	[
		'las llaves en su aro',
		g('translate(-9 -13) rotate(42) scale(1.1)', LLAVE) + g('translate(9 -13) rotate(-42) scale(1.1)', LLAVE) + g('translate(0 -9) scale(1.2)', LLAVE) +
			o(0, -21, 13, 'l g')
	],
	[
		'el candado de la taquilla',
		p('M-15 0V-13A15 15 0 0 1 15-13V0', 'l x') + p('M-15-2V-13A15 15 0 0 1 15-13V-2', 'l c f') +
			p('M-24-4H24Q27-4 27-1V29Q27 33 23 33H-23Q-27 33-27 29V-1Q-27-4-24-4Z') +
			p('M-22 1H22V28H-22Z', 'l c f') + p('M-3.5 13.5a5 5 0 1 1 7 0L6 24H-6Z', 'c')
	],
	[
		'la farola de la esquina',
		o(0, -18, 17, 'c') +
			p('M-39 37V-6H-23V37ZM23 37V-14H39V37Z', 'm') + p('M-35 0h4v6h-4ZM-31 14h4v6h-4ZM27-8h4v6h-4ZM32 6h4v6h-4Z', 'c') +
			SUELO + p('M-2-8H2V26H-2ZM-7 26H7V33H-7Z') + p('M-10 1H10', 'l') +
			p('M-10-28H10L6.5-8H-6.5Z') + p('M-6.5-25H6.5L4.5-11H-4.5Z', 'c') + p('M0-14V-20', 'l') +
			p('M-13-28 0-36 13-28Z')
	],
	[
		'la luna sobre los tejados',
		o(11, -16, 15, 'c') + p('M5-20h0M16-11h0M14-23h0', 'l s g') + p('M-30-30h0M-18-20h0M-28-14h0M33-32h0', 'l c') +
			p('M-39 37V10L-24-2-9 10V37ZM8 37V12L24 0 39 12V37Z', 'm') +
			p('M-16 37V20L2 6 20 20V37ZM-34-4H-29V6H-34ZM10 4H15V18H10Z') +
			p('M-3 21h5v6h-5ZM5 21h5v6h-5ZM-32 16h5v6h-5ZM-24 16h5v6h-5ZM26 18h5v6h-5Z', 'c')
	],
	[
		'el farol del sereno',
		p('M-12-20A12 13 0 0 1 12-20', 'l g') + p('M-24-4-33-7M-24 8-34 9M24-4 33-7M24 8 34 9', 'l f') +
			p('M-13-15H13L16 21H-16Z', 'c') + p('M-13-15-16 21M13-15 16 21', 'l g') +
			p('M0 17C-10 12-6 2 0-9 6 2 10 12 0 17Z') + p('M0 14C-4 11-2 7 0 3 2 7 4 11 0 14Z', 'c') +
			p('M-17-14-9-23H9L17-14ZM-20 20H20V27H-20ZM-15 27H15V32H-15Z')
	],
	[
		'la cafetera del bar',
		SUELO +
			p('M-27-27c-4-3 3-6 0-10M-34-24c-4-3 3-6 0-10', 'l f') +
			p('M-19-18H19L13 4H-13ZM-20-23H20V-18H-20ZM-13 4H13V9H-13ZM-15 9H15L20 30H-20ZM-19-18-29-21-16-7Z') + o(0, -27, 3.6) +
			p('M19-14H31L29 7', 'l g') + p('M-7-16-5 2M7-16 5 2M-6 12-8 28M6 12 8 28', 'l c f')
	],
	[
		'la gaviota del muelle',
		p('M-39 24H39V37H-39Z') + OLAS +
			p('M-11 15H11V33H-11ZM-16 8H16V15H-16Z', 'm') + p('M-11 15H11V33M-11 33V15M-16 8H16V15H-16Z', 'l f') +
			p('M-3 3V8M5 1V8', 'l f') +
			p('M-32 1-12-7C-2-12 3-14 8-22 11-31 22-30 24-23L33-19 24-17C24-4 12 6-6 5Z', 'c') +
			p('M-32 1-12-7C-2-12 3-14 8-22 11-31 22-30 24-23L33-19 24-17C24-4 12 6-6 5Z', 'l') +
			p('M-30 0-10-7C0-9 8-8 13-11 12-2 2 2-8 2Z') + o(18, -23, 1.6)
	],
	[
		'la máquina de escribir',
		SUELO +
			p('M-16-35H16V-10H-16Z', 'c') + p('M-16-35H16V-10H-16ZM-11-29H11M-11-24H11M-11-19H4', 'l f') +
			p('M-31-14H31V-6H-31ZM-37-13H-32V-7H-37ZM32-13H37V-7H32ZM-26-6H26L32 30H-32Z') +
			p('M-20 6h0M-12 6h0M-4 6h0M4 6h0M12 6h0M20 6h0M-22 14h0M-13 14h0M-4 14h0M5 14h0M14 14h0M22 14h0', 'l c g') +
			p('M-14 23H14', 'l c g') + p('M-18-1H18', 'l c f')
	],
	[
		'el paraguas de las noches de lluvia',
		p('M-33 8l-4 10M-22 12l-4 10M-12 8l-4 10M16 8l-4 10M27 12l-4 10M36 6l-4 10M-30 26l-3 8M24 28l-3 7M-14 28l-3 7', 'l f') +
			p('M0-32V24A6 6 0 0 0 12 24', 'l g') +
			p('M-34 0A34 30 0 0 1 34 0Q26-7 17 0 8-7 0 0-8-7-17 0-26-7-34 0Z') +
			p('M0-29C-9-21-15-11-17-2M0-29C9-21 15-11 17-2M0-29V-2', 'l c f') + p('M0-30V-36', 'l')
	]
];

/** Los valores de una emisión corriente, de menos a más. */
const VALORES = [5, 10, 15, 20, 25, 30, 40, 50, 60, 75];

/** El primero es el número 1. */
export const SELLOS: readonly Sello[] = DIBUJOS.map(([nombre, dibujo], i) => ({
	nombre,
	valor: VALORES[(i * 3) % VALORES.length]!,
	dibujo
}));
