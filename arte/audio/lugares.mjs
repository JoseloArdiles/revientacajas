// Lo que suena de fondo en cada sitio (tabla 5.13.2 del plan): un bucle de lluvia sin nada que se reconozca, para que
// no se note que se repite. Nada de silbatos ni de perros aquí: al tercer bucle ya cansan.
//
// La lluvia no es ruido: son miles de golpes pequeños. Lo que la distingue del siseo de una radio es que se oyen
// sueltas las gotas de cerca, cada una en su sitio y con la nota de lo que moja: chapa, cristal, un charco.
import {
	conForma,
	DISCO,
	eco,
	entreFrecuencias,
	filtrar,
	golpear,
	Lienzo,
	modosDe,
	porPuntos,
	resonar,
	RITMO,
	ruido,
	vacio
} from './sintesis.mjs';

const EN_BUCLE = { circular: true };

/** Un sitio con izquierda y derecha. */
class Sitio {
	constructor(segundos) {
		this.segundos = segundos;
		this.lados = [new Lienzo(segundos, EN_BUCLE), new Lienzo(segundos, EN_BUCLE)];
	}

	/** `lado` va de 0, a la izquierda, a 1, a la derecha. */
	poner(sonido, cuando, volumen, lado = 0.5) {
		this.lados[0].poner(sonido, cuando, volumen * Math.cos((lado * Math.PI) / 2));
		this.lados[1].poner(sonido, cuando, volumen * Math.sin((lado * Math.PI) / 2));
	}

	sumar(canales, volumen) {
		canales.forEach((canal, i) => this.lados[i].poner(canal, 0, volumen));
	}

	get canales() {
		return this.lados.map((l) => l.datos);
	}
}

/** Sube y baja muy despacio, con vueltas enteras en el bucle: arrecia y afloja. */
function racha(azar, segundos, cuanto) {
	const ondas = [2, 3, 5, 9].map((vueltas) => [vueltas, azar.entre(0, 2 * Math.PI)]);
	return (t) =>
		1 + (cuanto / 2) * ondas.reduce((s, [v, fase]) => s + Math.sin((2 * Math.PI * v * t) / segundos + fase), 0) / 2;
}

/** La lluvia de lejos: tanta agua que ya no se distinguen las gotas. */
const cortina = (azar, segundos, desde, hasta, cuanto) => {
	const viento = racha(azar, segundos, cuanto);
	return [0, 1].map(() => {
		// Dos veces el filtro de graves: los agudos caen como los apaga el aire, no de golpe.
		const agua = entreFrecuencias(ruido(azar, segundos), desde, hasta, EN_BUCLE);
		return conForma(filtrar(agua, 'graves', hasta * 0.55, EN_BUCLE), viento);
	});
};

/** Muchas gotas de unas pocas clases, cada una en su momento, en su sitio y con su fuerza: casi todas, flojas. */
function gotas(azar, sitio, clases, porSegundo, volumen) {
	const cuantas = Math.round(porSegundo * sitio.segundos);
	for (let i = 0; i < cuantas; i++) {
		const gota = clases[Math.floor(azar.entre(0, clases.length))];
		const fuerza = 0.12 + 0.88 * azar.uno() ** 4;
		sitio.poner(gota, azar.entre(0, sitio.segundos), volumen * fuerza, azar.uno());
	}
}

/** Varias grabaciones de lo mismo. */
const varias = (cuantas, hacer) => Array.from({ length: cuantas }, (_, i) => hacer(i));

/** Una gota que cae en agua: el chasquido y la burbuja, que se cierra y por eso su nota sube. */
function enAgua(azar, hercios, cola) {
	const salida = vacio(cola * 1.4);
	let giro = 0;
	for (let i = 0; i < salida.length; i++) {
		const t = i / RITMO;
		giro += (hercios * (1 + 0.45 * Math.min(1, t / cola))) / RITMO;
		salida[i] = Math.sin(2 * Math.PI * giro) * Math.min(1, t / 0.0025) * Math.exp((-6.9 * t) / cola);
	}
	const salpica = conForma(entreFrecuencias(ruido(azar, 0.012), 1200, 5000), porPuntos([[0, 0], [0.001, 0.5], [0.012, 0]]));
	salpica.forEach((m, i) => (salida[i] += m));
	return salida;
}

/** Una gota en una chapa fina. */
const enChapa = (azar, base, cola) =>
	golpear(azar, modosDe(base, DISCO, 1, cola, { baja: 0.8, apaga: 0.7 }), { blando: 0.45, roce: 0.25, tono: 2600, varia: 0.05 });

/** Una gota pequeña en algo duro: no llega a dar una nota. */
const suelta = (azar) =>
	golpear(azar, [[azar.entre(1300, 3800), 1, azar.entre(0.004, 0.009)], [azar.entre(700, 1500), 0.6, 0.007]], { blando: 0.2, roce: 0.5, tono: 3000 });

/** Un sitio por el que gotea siempre: el mismo rincón, casi la misma nota y casi el mismo compás. */
function gotera(azar, sitio, clases, cada, volumen, lado) {
	const cuantas = Math.round(sitio.segundos / cada);
	for (let i = 0; i < cuantas; i++) {
		const cuando = ((i + azar.entre(-0.22, 0.22)) * sitio.segundos) / cuantas;
		sitio.poner(clases[i % clases.length], cuando, volumen * azar.entre(0.5, 1), lado);
	}
}

/** Le pone el eco del sitio a todo lo que hay puesto. */
function conEco(sitio, opciones, volumen) {
	const junto = sitio.canales[0].map((m, i) => (m + sitio.canales[1][i]) / 2);
	sitio.sumar(eco(junto, { ...opciones, ...EN_BUCLE }), volumen);
}

export const LUGARES = {
	/** El despacho donde se despliega el plano: llueve fuera, detrás del cristal, y un reloj de pared va a lo suyo. */
	plano: {
		nombre: 'comun_ambiente-plano',
		subtitulo: 'lluvia en los cristales; un reloj de pared',
		opus: '24k',
		aac: '48k',
		corte: 8000,
		hacer(azar) {
			const s = new Sitio(20);
			gotas(azar, s, varias(24, () => suelta(azar)), 34, 0.13);
			const madera = [[232, 1, 0.05], [396, 0.7, 0.04], [845, 0.4, 0.02], [1580, 0.25, 0.011]];
			for (let i = 0; i < 20; i++) {
				const [base, volumen] = i % 2 === 0 ? [1, 0.12] : [0.85, 0.09];
				const golpe = golpear(azar, madera.map(([f, v, c]) => [f * base, v, c]), { blando: 0.5, roce: 0.25, tono: 2000 });
				s.poner(golpe, i, volumen);
			}
			conEco(s, { cola: 0.5, brillo: 1700 }, 0.3);
			s.sumar(cortina(azar, 20, 210, 2300, 0.3), 0.1);
			// Un solo canal: detrás de un cristal la lluvia viene de un sitio.
			return [s.canales[0].map((m, i) => (m + s.canales[1][i]) / 2)];
		}
	},
	/** La Estación del Norte: la marquesina de hierro y cristal, y el agua que cae del borde a los charcos. */
	p00: {
		nombre: 'p00_ambiente',
		subtitulo: 'lluvia en la marquesina',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const s = new Sitio(34);
			gotas(azar, s, varias(30, () => enChapa(azar, azar.entre(620, 1700), azar.entre(0.025, 0.07))), 30, 0.2);
			for (const [cada, volumen, lado] of [[1.7, 0.1, 0.16], [2.3, 0.08, 0.8], [3.1, 0.07, 0.58]]) {
				const nota = azar.entre(620, 1150);
				gotera(azar, s, varias(5, () => enAgua(azar, azar.cerca(nota, 0.07), azar.entre(0.05, 0.08))), cada, volumen, lado);
			}
			// Un andén cubierto: grande y con mucho hierro.
			conEco(s, { cola: 1.7, brillo: 2300 }, 0.34);
			gotas(azar, s, varias(40, () => suelta(azar)), 420, 0.1);
			s.sumar(cortina(azar, 34, 380, 4600, 0.32), 0.075);
			// La ciudad, muy lejos: casi no se oye, pero sin ella el sitio parece vacío.
			s.sumar(cortina(azar, 34, 70, 240, 0.5), 0.12);
			return s.canales;
		}
	},
	/** El Barrio de los Casilleros: un callejón. Llueve menos, y se oye el agua en los canalones y en las bajantes. */
	p01: {
		nombre: 'p01_ambiente',
		subtitulo: 'gotas en los canalones',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const s = new Sitio(36);
			// Goteras con su compás cada una: dos en hojalata, una en un cubo y otra en un charco.
			const hojalata = (nota, cola) => varias(5, () => enChapa(azar, azar.cerca(nota, 0.02), cola));
			gotera(azar, s, hojalata(910, 0.11), 1.33, 0.12, 0.22);
			gotera(azar, s, hojalata(1240, 0.08), 2.1, 0.08, 0.72);
			gotera(azar, s, varias(6, () => enAgua(azar, azar.cerca(560, 0.09), azar.entre(0.07, 0.1))), 1.8, 0.13, 0.86);
			gotera(azar, s, varias(6, () => enAgua(azar, azar.cerca(840, 0.09), azar.entre(0.05, 0.08))), 2.8, 0.1, 0.38);
			// La bajante: muchas burbujas pequeñas dentro de un tubo, que les pone sus notas.
			const agua = new Lienzo(36, EN_BUCLE);
			const burbujas = varias(40, () => enAgua(azar, azar.entre(260, 1250), azar.entre(0.02, 0.05)));
			for (let i = 0; i < 36 * 42; i++) {
				agua.poner(burbujas[Math.floor(azar.entre(0, 40))], azar.entre(0, 36), 0.1 + 0.9 * azar.uno() ** 3);
			}
			const tubo = resonar(agua.datos, [[196, 0.09, 0.09], [393, 0.07, 0.08], [604, 0.05, 0.06], [821, 0.03, 0.05]]);
			const chorro = racha(azar, 36, 0.7);
			const bajante = conForma(filtrar(tubo, 'graves', 1500, EN_BUCLE), chorro);
			s.poner(bajante, 0, 0.028, 0.12);
			conEco(s, { cola: 0.95, brillo: 2000 }, 0.36);
			gotas(azar, s, varias(40, () => suelta(azar)), 190, 0.055);
			s.sumar(cortina(azar, 36, 300, 3400, 0.36), 0.055);
			s.sumar(cortina(azar, 36, 70, 220, 0.5), 0.09);
			return s.canales;
		}
	}
};
