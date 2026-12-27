// La maqueta de Herrumbre se dibuja en axonometría (plan 4.5.1; AR1 admite SVG en vez de un render): se ve desde
// arriba, un poco girada, y lo que es paralelo en la ciudad sigue siendo paralelo en el dibujo. Cada edificio se
// levanta con unas pocas piezas (cajas, tejados, torres, cúpulas) y aquí se decide qué caras se ven y cuáles no.
//
// Las medidas de un edificio son las de su dibujo de frente (`plano/edificios.ts`), una caja de 80 × 60:
// - `u`, a lo ancho de la fachada, hacia el este;
// - `v`, hacia el fondo;
// - `z`, hacia arriba.

export type Punto = readonly [number, number];

/** Lo que avanza el dibujo por cada unidad de ancho, de fondo y de alto. */
const ANCHO = [0.94, 0.212] as const;
const FONDO = [0.342, -0.583] as const;
const ALTO = 0.88;
/** Un círculo en el suelo se ve como una elipse así de aplastada. */
export const APLASTADO = 0.62;
/** Hacia dónde está quien mira: una cara se ve si mira hacia aquí. */
const MIRA = { u: 0.364, v: -1, z: 0.75 };

/** De la ciudad vista desde el cielo (`x` al este, `y` al sur) al dibujo. */
export const enElDibujo = (x: number, y: number): Punto => [
	x * ANCHO[0] - y * FONDO[0],
	x * ANCHO[1] - y * FONDO[1]
];

/** Y al revés: qué sitio de la ciudad hay en ese punto del dibujo. */
export function enElSuelo([sx, sy]: Punto): Punto {
	const det = -ANCHO[0] * FONDO[1] + ANCHO[1] * FONDO[0];
	return [(-sx * FONDO[1] + sy * FONDO[0]) / det, (sy * ANCHO[0] - sx * ANCHO[1]) / det];
}

/** De qué está hecha una pieza (`--c`, su color) y hacia dónde mira la cara, que es lo que le da la luz. */
export type Luz = 'frente' | 'lado' | 'alto' | 'claro' | 'medio';

/** Un trazo del dibujo. Las ventanas van sueltas, para poder encender unas sí y otras no. */
export interface Pieza {
	clase: string;
	d: string | readonly string[];
}

const redondo = (n: number) => Math.round(n * 10) / 10;
export const trazo = (puntos: readonly Punto[], cerrado = true): string =>
	`M${puntos.map(([x, y]) => `${redondo(x)} ${redondo(y)}`).join('L')}${cerrado ? 'Z' : ''}`;

/** Un trozo de arco, en puntos: de `desde` a `hasta` grados; 0 es la derecha y 90, arriba. */
export const arco = (cu: number, cz: number, ru: number, rz: number, desde: number, hasta: number, pasos = 10): Punto[] =>
	Array.from({ length: pasos + 1 }, (_, i) => {
		const a = ((desde + ((hasta - desde) * i) / pasos) * Math.PI) / 180;
		return [cu + ru * Math.cos(a), cz + rz * Math.sin(a)];
	});

/** Un hueco con su medio punto: puertas y ventanas en arco. */
export const portal = (u: number, z: number, w: number, h: number): Punto[] => [
	[u, z],
	...arco(u + w / 2, z + h - w / 2, w / 2, w / 2, 180, 0, 8),
	[u + w, z]
];

export const cuadro = (u: number, z: number, w: number, h: number): Punto[] => [
	[u, z],
	[u, z + h],
	[u + w, z + h],
	[u + w, z]
];

/** Ventanas iguales en filas y columnas. */
export const rejilla = (u: number, z: number, columnas: number, filas: number, w: number, h: number, du: number, dz: number): Punto[][] =>
	Array.from({ length: columnas * filas }, (_, i) =>
		cuadro(u + (i % columnas) * du, z + Math.floor(i / columnas) * dz, w, h)
	);

/** Cuánta luz le da a una cara según hacia dónde mira. */
function luzDe(aLoLargo: number, haciaArriba: number): Luz {
	if (haciaArriba > 0.85) return 'alto';
	if (aLoLargo > 0) return haciaArriba > 0.45 ? 'medio' : 'lado';
	return 'claro';
}

/** Con quién se dibuja un edificio: cada orden añade una pieza delante de las anteriores. */
export class Delineante {
	readonly piezas: Pieza[] = [];
	private readonly escala: number;

	constructor(escala: number) {
		this.escala = escala;
	}

	punto(u: number, v: number, z: number): Punto {
		return [
			this.escala * (u * ANCHO[0] + v * FONDO[0]),
			this.escala * (u * ANCHO[1] + v * FONDO[1] - z * ALTO)
		];
	}

	/** Una pieza con sus esquinas donde sea. */
	cara(clase: string, esquinas: readonly (readonly [number, number, number])[]): this {
		return this.poner(clase, trazo(esquinas.map((e) => this.punto(...e))));
	}

	/** Pintado en la fachada que está a `v` de fondo. */
	enFrente(clase: string, v: number, ...formas: readonly (readonly Punto[])[]): this {
		return this.poner(clase, formas.map((f) => trazo(f.map(([u, z]) => this.punto(u, v, z)))).join(''));
	}

	/** Pintado en el costado del este. Las formas van en (fondo, alto). */
	enElLado(clase: string, u: number, ...formas: readonly (readonly Punto[])[]): this {
		return this.poner(clase, formas.map((f) => trazo(f.map(([v, z]) => this.punto(u, v, z)))).join(''));
	}

	/** Ventanas: se encienden de una en una, según cuántas cajas se hayan abierto. */
	ventanas(v: number, ...formas: readonly (readonly Punto[])[]): this {
		return this.poner('luz', formas.map((f) => trazo(f.map(([u, z]) => this.punto(u, v, z)))));
	}

	ventanasDelLado(u: number, ...formas: readonly (readonly Punto[])[]): this {
		return this.poner('luz', formas.map((f) => trazo(f.map(([v, z]) => this.punto(u, v, z)))));
	}

	/** Una línea fina por la fachada. */
	linea(clase: string, v: number, ...lineas: readonly (readonly Punto[])[]): this {
		return this.poner(clase, lineas.map((l) => trazo(l.map(([u, z]) => this.punto(u, v, z)), false)).join(''));
	}

	/** Una línea por cualquier sitio. */
	cable(clase: string, ...lineas: readonly (readonly (readonly [number, number, number])[])[]): this {
		return this.poner(clase, lineas.map((l) => trazo(l.map((p) => this.punto(...p)), false)).join(''));
	}

	/** Lo que tiene ese perfil visto de frente, estirado hacia el fondo: una caja, una bóveda, un tejado en sierra. */
	prisma(material: string, perfil: readonly Punto[], v: number, fondo: number): this {
		const caras = this.costados(perfil, MIRA.u)
			.sort((a, b) => Math.min(a.de[0], a.a[0]) - Math.min(b.de[0], b.a[0]))
			.map(({ de, a, luz }) => ({
				luz,
				d: trazo([this.punto(de[0], v, de[1]), this.punto(a[0], v, a[1]), this.punto(a[0], v + fondo, a[1]), this.punto(de[0], v + fondo, de[1])])
			}));
		for (const { luz, d } of caras) this.poner(`${material} ${luz}`, d);
		return this.enFrente(`${material} frente`, v, perfil);
	}

	/** Lo mismo con el perfil visto de costado, en (fondo, alto), y estirado a lo ancho: un tejado a dos aguas. */
	alero(material: string, perfil: readonly Punto[], u: number, ancho: number): this {
		const caras = this.costados(perfil, MIRA.v)
			.sort((a, b) => Math.max(b.de[0], b.a[0]) - Math.max(a.de[0], a.a[0]))
			.map(({ de, a, luz }) => ({
				luz,
				d: trazo([this.punto(u, de[0], de[1]), this.punto(u, a[0], a[1]), this.punto(u + ancho, a[0], a[1]), this.punto(u + ancho, de[0], de[1])])
			}));
		for (const { luz, d } of caras) this.poner(`${material} ${luz}`, d);
		return this.enElLado(`${material} lado`, u + ancho, perfil);
	}

	caja(material: string, u: number, v: number, z: number, ancho: number, fondo: number, alto: number): this {
		return this.prisma(material, cuadro(u, z, ancho, alto), v, fondo);
	}

	/** Un tejado a cuatro aguas o, si no acaba en punta, una mansarda. */
	tronco(material: string, u: number, v: number, z: number, ancho: number, fondo: number, alto: number, meteU = ancho / 2, meteV = fondo / 2): this {
		const [u2, v2] = [u + ancho, v + fondo];
		const [a, b, c, d] = [
			[u + meteU, v + meteV, z + alto],
			[u2 - meteU, v + meteV, z + alto],
			[u2 - meteU, v2 - meteV, z + alto],
			[u + meteU, v2 - meteV, z + alto]
		] as const;
		this.cara(`${material} lado`, [[u, v2, z], [u2, v2, z], c, d]);
		this.cara(`${material} claro`, [[u, v, z], [u, v2, z], d, a]);
		this.cara(`${material} lado`, [[u2, v, z], [u2, v2, z], c, b]);
		this.cara(`${material} alto`, [a, b, c, d]);
		return this.cara(`${material} frente`, [[u, v, z], [u2, v, z], b, a]);
	}

	/** Una torre redonda. `arriba`, si se estrecha. */
	cilindro(material: string, u: number, v: number, z: number, radio: number, alto: number, arriba = radio): this {
		const [r, r2] = [radio * this.escala, arriba * this.escala];
		const [x, y] = this.punto(u, v, z);
		const y2 = y - alto * this.escala * ALTO;
		const cuerpo = `M${redondo(x - r)} ${redondo(y)}A${redondo(r)} ${redondo(r * APLASTADO)} 0 0 0 ${redondo(x + r)} ${redondo(y)}L${redondo(x + r2)} ${redondo(y2)}A${redondo(r2)} ${redondo(r2 * APLASTADO)} 0 0 1 ${redondo(x - r2)} ${redondo(y2)}Z`;
		const sombra = `M${redondo(x + r * 0.3)} ${redondo(y + r * APLASTADO * 0.95)}A${redondo(r)} ${redondo(r * APLASTADO)} 0 0 0 ${redondo(x + r)} ${redondo(y)}L${redondo(x + r2)} ${redondo(y2)}A${redondo(r2)} ${redondo(r2 * APLASTADO)} 0 0 1 ${redondo(x + r2 * 0.3)} ${redondo(y2 + r2 * APLASTADO * 0.95)}Z`;
		this.poner(`${material} frente`, cuerpo).poner('sombra', sombra);
		return this.elipse(`${material} alto`, x, y2, r2);
	}

	/** Media naranja: una cúpula. */
	cupula(material: string, u: number, v: number, z: number, radio: number, alto = radio): this {
		const r = radio * this.escala;
		const h = alto * this.escala * 0.96;
		const [x, y] = this.punto(u, v, z);
		const [a, b, e] = [redondo(x - r), redondo(x + r), redondo(y)];
		const base = `A${redondo(r)} ${redondo(r * APLASTADO)} 0 0 0`;
		this.poner(`${material} frente`, `M${a} ${e}${base} ${b} ${e}A${redondo(r)} ${redondo(h)} 0 0 0 ${a} ${e}Z`);
		return this.poner(
			'sombra',
			`M${redondo(x + r * 0.35)} ${redondo(y + r * APLASTADO * 0.93)}${base} ${b} ${e}A${redondo(r)} ${redondo(h)} 0 0 0 ${redondo(x)} ${redondo(y - h)}A${redondo(r * 0.75)} ${redondo(h * 1.1)} 0 0 1 ${redondo(x + r * 0.35)} ${redondo(y + r * APLASTADO * 0.93)}Z`
		);
	}

	/** Algo redondo visto de pie: se dibuja tal cual, sin torcerlo. Las formas van desde el pie, con la `y` hacia abajo. */
	dePie(clase: string, u: number, v: number, z: number, formas: readonly (readonly Punto[])[], cerrado = true): this {
		const [x, y] = this.punto(u, v, z);
		return this.poner(clase, formas.map((f) => trazo(f.map(([dx, dy]) => [x + dx * this.escala, y + dy * this.escala]), cerrado)).join(''));
	}

	/** Un disco en el suelo, o en lo alto de algo. */
	redondel(clase: string, u: number, v: number, z: number, radio: number): this {
		const [x, y] = this.punto(u, v, z);
		return this.elipse(clase, x, y, radio * this.escala);
	}

	/** Una bola: la copa de un árbol, una bombilla. */
	bola(clase: string, ...bolas: readonly (readonly [number, number, number, number])[]): this {
		return this.poner(
			clase,
			bolas
				.map(([u, v, z, radio]) => {
					const [x, y] = this.punto(u, v, z);
					const r = redondo(radio * this.escala);
					return `M${redondo(x - r)} ${redondo(y)}a${r} ${r} 0 1 1 ${redondo(2 * r)} 0a${r} ${r} 0 1 1 ${redondo(-2 * r)} 0Z`;
				})
				.join('')
		);
	}

	private elipse(clase: string, x: number, y: number, r: number): this {
		const [ancho, alto] = [redondo(r), redondo(r * APLASTADO)];
		return this.poner(
			clase,
			`M${redondo(x - r)} ${redondo(y)}a${ancho} ${alto} 0 1 1 ${redondo(2 * r)} 0a${ancho} ${alto} 0 1 1 ${redondo(-2 * r)} 0Z`
		);
	}

	/** Las caras de un perfil que miran hacia aquí, con la luz que les da. */
	private costados(perfil: readonly Punto[], mira: number): { de: Punto; a: Punto; luz: Luz }[] {
		const area = perfil.reduce((suma, [x, y], i) => {
			const [x2, y2] = perfil[(i + 1) % perfil.length]!;
			return suma + x * y2 - x2 * y;
		}, 0);
		const vueltas = area > 0 ? perfil : [...perfil].reverse();
		return vueltas.flatMap((de, i) => {
			const a = vueltas[(i + 1) % vueltas.length]!;
			const largo = Math.hypot(a[0] - de[0], a[1] - de[1]);
			if (largo === 0) return [];
			const [n, arriba] = [(a[1] - de[1]) / largo, (de[0] - a[0]) / largo];
			if (n * mira + arriba * MIRA.z <= 0.001) return [];
			// Visto de costado, lo que mira al frente es lo claro; visto de frente, lo que mira al este es lo oscuro.
			return [{ de, a, luz: mira > 0 ? luzDe(n, arriba) : arriba > 0.85 ? 'alto' : n < 0 ? (arriba > 0.2 ? 'claro' : 'frente') : 'medio' }];
		});
	}

	/** Las piezas seguidas del mismo color se juntan en un solo trazo: hay menos que pintar. */
	private poner(clase: string, d: string | readonly string[]): this {
		const ultima = this.piezas.at(-1);
		if (ultima && ultima.clase === clase && typeof ultima.d === 'string' && typeof d === 'string') ultima.d += d;
		else this.piezas.push({ clase, d });
		return this;
	}
}
