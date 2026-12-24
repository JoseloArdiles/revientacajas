// Las tres texturas de la interfaz (plan 5.5.4), dibujadas por código: siempre salen iguales, porque el azar
// tiene semilla. Sin dependencias, desde la raíz del repositorio:
//
//   node arte/svg/texturas/generar.mjs
//
// Escribe en `app/src/lib/tema/texturas/`, y `base.css` las enlaza. Pesan menos de 4 KB cada una: Vite las mete
// dentro del CSS y no hay ni una petición más.
//
// El grano es una imagen de puntos y no un `feTurbulence`: un filtro se vuelve a calcular al pintar, y esto va
// debajo de toda la página. Una imagen pequeña que se repite no cuesta nada.
import { writeFileSync } from 'node:fs';
import { crc32, deflateSync } from 'node:zlib';

const DESTINO = new URL('../../../app/src/lib/tema/texturas/', import.meta.url);

/** Azar con semilla (mulberry32): números de 0 a 1. */
function azar(semilla) {
	return () => {
		semilla = (semilla + 0x6d2b79f5) | 0;
		let t = Math.imul(semilla ^ (semilla >>> 15), 1 | semilla);
		t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
		return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
	};
}

// --- Micrograno de esmalte: como mucho, un 3 % de luz (sale a la mitad) ------------------------------------------------

/** Un PNG de 4 colores (2 bits por punto) con transparencia. */
function png(lado, colores, puntos) {
	const trozo = (tipo, datos) => {
		const cuerpo = Buffer.concat([Buffer.from(tipo, 'latin1'), datos]);
		const largo = Buffer.alloc(4);
		largo.writeUInt32BE(datos.length);
		const suma = Buffer.alloc(4);
		suma.writeUInt32BE(crc32(cuerpo));
		return Buffer.concat([largo, cuerpo, suma]);
	};
	const cabecera = Buffer.alloc(13);
	cabecera.writeUInt32BE(lado, 0);
	cabecera.writeUInt32BE(lado, 4);
	cabecera.set([2, 3, 0, 0, 0], 8);
	const porFila = lado / 4;
	const filas = Buffer.alloc((porFila + 1) * lado);
	puntos.forEach((color, i) => {
		const x = i % lado;
		const y = (i - x) / lado;
		filas[y * (porFila + 1) + 1 + (x >> 2)] |= color << (6 - 2 * (x & 3));
	});
	return Buffer.concat([
		Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
		trozo('IHDR', cabecera),
		trozo('PLTE', Buffer.from(colores.flatMap(([gris]) => [gris, gris, gris]))),
		trozo('tRNS', Buffer.from(colores.map(([, luz]) => Math.round(luz * 255)))),
		trozo('IDAT', deflateSync(filas, { level: 9 })),
		trozo('IEND', Buffer.alloc(0))
	]);
}

function grano() {
	const lado = 96;
	const al = azar(1908);
	const ruido = Array.from({ length: lado * lado }, () => al() + al() + al() - 1.5);
	const en = (x, y) => ruido[((y + lado) % lado) * lado + ((x + lado) % lado)];
	// Un poco de vecindad: el esmalte tiene poro, no nieve de televisor. Se restan los de al lado más lejanos
	// para que no salgan manchas grandes, que son las que delatan que el dibujo se repite.
	const poro = ruido.map((v, i) => {
		const x = i % lado;
		const y = (i - x) / lado;
		const cerca = en(x + 1, y) + en(x, y + 1) + en(x - 1, y) + en(x, y - 1);
		const lejos = en(x + 2, y) + en(x, y + 2) + en(x - 2, y) + en(x, y - 2);
		return v + 0.2 * cerca - 0.3 * lejos;
	});
	const orden = [...poro].sort((a, b) => a - b);
	const corte = (parte) => orden[Math.floor(parte * orden.length)];
	const [bajo, medio, alto] = [corte(0.24), corte(0.72), corte(0.9)];
	// 0, un poro oscuro; 1, nada; 2, un brillo flojo; 3, un brillo.
	const puntos = poro.map((v) => (v < bajo ? 0 : v < medio ? 1 : v < alto ? 2 : 3));
	return png(lado, [[0, 0.015], [0, 0], [255, 0.008], [255, 0.016]], puntos);
}

// --- Latón cepillado: rayas finas de arriba abajo, como mucho un 5 % -----------------------------------
//
// Van de arriba abajo, y no a lo largo: en una pieza apaisada, las rayas largas parecen vetas de madera.

function cepillado() {
	const ancho = 131;
	const al = azar(1911);
	const rayas = { '#fff': ['', ''], '#000': ['', ''] };
	for (let x = 0; x < ancho; x++) {
		const suerte = al();
		if (suerte > 0.62) continue;
		const color = suerte < 0.36 ? '#fff' : '#000';
		rayas[color][al() < 0.4 ? 0 : 1] += `M${x}.5 0v8`;
	}
	const trazo = (color, cual, luz) =>
		`<path stroke="${color}" stroke-opacity="${luz}" d="${rayas[color][cual]}"/>`;
	return svg(
		ancho,
		8,
		trazo('#fff', 0, '.05') + trazo('#fff', 1, '.025') + trazo('#000', 0, '.04') + trazo('#000', 1, '.02')
	);
}

// --- Papel: fibras sueltas, como mucho un 4 % ---------------------------------------------------------

function papel() {
	const lado = 170;
	const al = azar(1927);
	const fibras = { claras: '', oscuras: '' };
	for (let i = 0; i < 84; i++) {
		// Ninguna toca el borde: así no se cortan al repetir.
		const [x, y] = [8 + Math.floor(al() * 146), 8 + Math.floor(al() * 146)];
		const [dx, dy] = [Math.round(al() * 14 - 7), Math.round(al() * 8 - 4)];
		const [cx, cy] = [Math.round(dx / 2 + al() * 6 - 3), Math.round(dy / 2 + al() * 6 - 3)];
		const fibra = `M${x} ${y}q${cx} ${cy} ${dx || 3} ${dy}`.replaceAll(' -', '-');
		fibras[i % 3 ? 'oscuras' : 'claras'] += fibra;
	}
	return svg(
		lado,
		lado,
		`<g stroke-linecap="round"><path stroke="#fff" stroke-opacity=".04" d="${fibras.claras}"/>` +
			`<path stroke="#000" stroke-opacity=".04" d="${fibras.oscuras}"/></g>`
	);
}

const svg = (ancho, alto, dentro) =>
	`<svg xmlns="http://www.w3.org/2000/svg" width="${ancho}" height="${alto}" fill="none">${dentro}</svg>`;

for (const [nombre, datos] of [
	['grano.png', grano()],
	['cepillado.svg', cepillado()],
	['papel.svg', papel()]
]) {
	writeFileSync(new URL(nombre, DESTINO), datos);
	console.log(`${nombre}: ${Buffer.byteLength(datos)} bytes`);
}
