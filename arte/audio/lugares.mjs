// Lo que suena de fondo en cada sitio (tabla 5.13.2 del plan): un bucle de lluvia sin nada que se reconozca, para que
// no se note que se repite. Nada de silbatos ni de perros aquí: al tercer bucle ya cansan. En el Mercado hay pasos y una
// báscula; en la Calle de los Oficios, una lima y una máquina de coser; en las Cocheras, un tranvía que toma la curva y
// su campana; en el Puerto, un cabo que se tensa, una grúa y una sirena de niebla; en el Archivo, alguien que pasa
// páginas, un cajón y un sello; en la Jefatura, un teléfono y una radio; en el Casino, una ruleta, unas fichas y un
// vaso; en el Ayuntamiento, una ventanilla que se abre y unos sellos; en el Gran Hotel, un ascensor, un timbre y un piano en
// el salón; en Correos, un telégrafo y un tubo neumático; en los Gremios, un yunque; en la Torre, unas palomas y una campana,
// en La Maqueta, una tiza y una tabla que se queja, en la Conservera, un escape de vapor y unas latas que se dan, y en el Banco,
// una chapa que se acomoda y alguien que cruza el mármol, pero tan flojos que hay que buscarlos.
//
// La lluvia no es ruido: son miles de golpes pequeños. Lo que la distingue del siseo de una radio es que se oyen
// sueltas las gotas de cerca, cada una en su sitio y con la nota de lo que moja: chapa, cristal, un charco.
import { enMorse, hercios, piano } from './instrumentos.mjs';
import {
	BARRA,
	barrer,
	conForma,
	COPA,
	DISCO,
	eco,
	EN_BUCLE,
	entreFrecuencias,
	filtrar,
	golpear,
	latiendo,
	Lienzo,
	modosDe,
	porPuntos,
	resonar,
	RITMO,
	ruido,
	saturar,
	Sitio,
	tirones,
	vacio
} from './sintesis.mjs';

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

/**
 * Un reloj de pared: el péndulo da `golpes` en todo el bucle, y en cada uno se oye el diente que cae y, enseguida, el que
 * lo frena. A la vuelta suena algo más grave y no llega justo a la mitad: ningún péndulo está colgado del todo derecho.
 */
function reloj(azar, sitio, { golpes, caja, volumen, lado, cojea = 0.02 }) {
	const cada = sitio.segundos / golpes;
	const grabados = [1, 0.86].map((base) =>
		varias(4, () => {
			const suyos = caja.map(([f, v, c]) => [f * base, v, c]);
			const golpe = new Lienzo(0.2);
			golpe.poner(golpear(azar, suyos, { blando: 0.7, roce: 0.22, tono: 2300, varia: 0.015 }));
			golpe.poner(golpear(azar, suyos, { blando: 0.9, varia: 0.015 }), azar.entre(0.012, 0.016), 0.5);
			return golpe.datos;
		})
	);
	const empieza = azar.entre(0, cada);
	for (let i = 0; i < golpes; i++) {
		const vuelve = i % 2;
		const cuando = empieza + (i + vuelve * cojea) * cada + azar.entre(-0.002, 0.002);
		sitio.poner(grabados[vuelve][Math.floor(azar.entre(0, 4))], cuando, volumen * azar.entre(0.8, 1), lado);
	}
}

/** Unas pasadas de lima, sin prisa: los dientes, uno detrás de otro, en un hierro sujeto a un banco. */
function limar(azar, donde, cuando, pasadas) {
	for (let i = 0; i < pasadas; i++) {
		const dura = azar.entre(0.3, 0.4);
		const dientes = tirones(azar, dura, (t) => 170 + (120 * t) / dura, 0.3);
		const hierro = resonar(dientes, [[610, 0.6, 0.02], [1270, 1, 0.012], [1980, 0.6, 0.007]]);
		donde.poner(conForma(hierro, porPuntos([[0, 0], [dura * 0.3, 0.8], [dura * 0.8, 1], [dura, 0]])), cuando, azar.entre(0.7, 1));
		cuando += azar.entre(0.72, 0.86);
	}
}

/** Una costura a pedal: arranca despacio, coge su paso y afloja al llegar al final de la tela. */
function coser(azar, donde, cuando, segundos) {
	const puntadas = varias(5, () =>
		golpear(azar, [[118, 1, 0.045], [236, 0.6, 0.03], [590, 0.35, 0.014], [1240, 0.15, 0.008]], { blando: 1.1, roce: 0.12, tono: 1500, varia: 0.03 }));
	const ritmo = porPuntos([[0, 3.5], [segundos * 0.3, 8.6], [segundos * 0.8, 8.2], [segundos, 3]]);
	for (let t = 0, i = 0; t < segundos; t += azar.cerca(1 / ritmo(t), 0.03), i++) {
		donde.poner(puntadas[i % 5], cuando + t, (i % 2 ? 0.75 : 1) * azar.entre(0.85, 1));
	}
}

/**
 * Un cable con corriente. Zumba en la, como el farol del Mercado, pero son dos notas casi iguales, una más floja: por eso
 * late despacio. El viento lo hace cantar, además, en una nota alta que va y viene y casi no se oye.
 */
function cable(azar, segundos, nota, late, cantan) {
	// Vueltas enteras en el bucle: si no, el zumbido saltaría al repetirse.
	const notas = [[nota, 1], [nota + late, 0.4]].map(([f, v]) => [(2 * Math.PI * Math.round(f * segundos)) / segundos, v]);
	const corriente = racha(azar, segundos, 0.5);
	const zumba = vacio(segundos).map((_, i) => {
		const t = i / RITMO;
		const giros = (w) =>
			Math.sin(w * t) + 0.75 * Math.sin(2 * w * t) + 0.45 * Math.sin(3 * w * t) + 0.28 * Math.sin(4 * w * t) + 0.12 * Math.sin(6 * w * t);
		return notas.reduce((suma, [w, v]) => suma + v * giros(w), 0) * corriente(t);
	});
	const viento = racha(azar, segundos, 1.5);
	const silbo = [45, 20].reduce((s, q) => filtrar(s, 'banda', cantan, { q, ...EN_BUCLE }), ruido(azar, segundos));
	const canta = conForma(silbo, (t) => Math.max(0, viento(t)) ** 2);
	return zumba.map((m, i) => m * 0.12 + canta[i] * 1.6);
}

/** Chispas en un contacto: chasquidos muy cortos, muchos seguidos y luego casi ninguno. */
function chisporroteo(azar, donde, cuando, segundos, volumen) {
	const chispas = varias(8, () => golpear(azar, [[azar.entre(1500, 3200), 1, 0.004], [azar.entre(700, 1300), 0.6, 0.006]], { blando: 0.15, roce: 0.6, tono: 2600 }));
	for (let t = 0; t < segundos; t += azar.entre(0.006, 0.05) * (1 + (4 * t) / segundos)) {
		donde.poner(chispas[Math.floor(azar.entre(0, 8))], cuando + t, volumen * azar.uno() ** 2 * (1 - t / segundos));
	}
}

/**
 * Un tranvía que toma la curva, lejos: rueda sordo, pasa las juntas de dos en dos y las pestañas de las ruedas gimen
 * contra el raíl. El gemido no llega a ser una nota: sube, tiembla y baja.
 */
function enLaCurva(azar, donde, cuando, segundos) {
	const pasa = porPuntos([[0, 0], [segundos * 0.45, 1], [segundos * 0.7, 0.8], [segundos, 0]]);
	const rueda = entreFrecuencias(ruido(azar, segundos), 70, 260);
	donde.poner(conForma(rueda, pasa), cuando, 1.1);
	const golpes = varias(4, () => golpear(azar, [[104, 1, 0.13], [187, 0.7, 0.09], [342, 0.4, 0.06], [760, 0.15, 0.04]], { blando: 1.5, varia: 0.03 }));
	for (let t = 0.5, i = 0; t < segundos - 0.5; t += 0.94, i++) {
		for (const [mas, cuanto] of [[0, 1], [0.13, 0.7]]) donde.poner(golpes[(2 * i + (mas ? 1 : 0)) % 4], cuando + t + mas, 0.9 * cuanto * pasa(t));
	}
	const gime = barrer(ruido(azar, segundos), (t) => 610 + 130 * Math.sin((Math.PI * t) / segundos) + 14 * Math.sin(2 * Math.PI * 5.3 * t), 34);
	const roza = porPuntos([[0, 0], [segundos * 0.3, 0], [segundos * 0.5, 1], [segundos * 0.62, 0.45], [segundos * 0.74, 0.9], [segundos * 0.92, 0]]);
	donde.poner(conForma(gime, roza), cuando, 2.6);
}

/**
 * Una ola pequeña que llega al muelle: el agua se hincha, da en la piedra, blando y grave, y se escurre entre los pilotes.
 * Lo que se reconoce no es el golpe, sino lo de después: un montón de burbujas, cada vez más separadas.
 */
function ola(azar, sitio, cuando, fuerza, lado) {
	const [sube, baja] = [azar.entre(1, 1.5), azar.entre(1.8, 2.5)];
	const forma = porPuntos([[0, 0], [sube, 1], [sube + 0.35, 0.62], [sube + baja, 0]]);
	const agua = barrer(ruido(azar, sube + baja), (t) => 210 + 380 * forma(t), 0.75);
	sitio.poner(conForma(agua, (t) => forma(t) ** 1.6), cuando, 0.16 * fuerza, lado);
	const golpe = golpear(azar, [[74, 1, 0.24], [121, 0.8, 0.17], [205, 0.45, 0.11], [338, 0.2, 0.07]], { blando: 5, varia: 0.09 });
	sitio.poner(golpe, cuando + sube - 0.06, 0.2 * fuerza, lado);
	const burbujas = varias(16, () => enAgua(azar, azar.entre(330, 1500), azar.entre(0.025, 0.065)));
	for (let i = 0; i < 70; i++) {
		const luego = baja * azar.uno() ** 1.5;
		const donde = Math.min(0.95, Math.max(0.05, lado + azar.entre(-0.18, 0.18)));
		sitio.poner(burbujas[i % 16], cuando + sube - 0.04 + luego, 0.13 * fuerza * azar.uno() ** 2.5 * (1.1 - luego / baja), donde);
	}
}

/** Un cabo que aguanta un barco: las fibras ceden de una en una, y la madera del noray les pone la nota. */
function cabo(azar, donde, cuando, segundos) {
	const cede = tirones(azar, segundos, (t) => 26 + 20 * Math.sin((Math.PI * t) / segundos), 0.35);
	const noray = resonar(cede, [[212, 1, 0.05], [347, 0.8, 0.035], [581, 0.5, 0.022], [940, 0.22, 0.012]]);
	donde.poner(conForma(noray, porPuntos([[0, 0], [segundos * 0.35, 0.7], [segundos * 0.7, 1], [segundos, 0]])), cuando);
}

/** La cadena de una grúa que recoge: eslabones que pasan por la polea, de dos en dos, y al parar uno que se queda bailando. */
function cadena(azar, donde, cuando, eslabones) {
	const hierro = varias(7, () => golpear(azar, modosDe(azar.cerca(690, 0.12), BARRA, 1, 0.13, { baja: 0.9, apaga: 0.8 }), { blando: 0.5, roce: 0.2, tono: 1900 }));
	let t = cuando;
	for (let i = 0; i < eslabones; i++) {
		donde.poner(hierro[i % 7], t, (i % 2 ? 0.55 : 1) * azar.entre(0.6, 1));
		t += i < eslabones - 3 ? azar.cerca(i % 2 ? 0.24 : 0.13, 0.15) : 0.3 + 0.16 * (i - eslabones + 4);
	}
}

/** La sirena de niebla: dos bocinas casi iguales, muy graves, que se dejan caer al quedarse sin aire. */
function sirena(segundos, nota) {
	const aire = porPuntos([[0, 0], [0.3, 0.9], [segundos * 0.5, 1], [segundos - 0.45, 0.85], [segundos, 0]]);
	const cae = porPuntos([[0, 0.985], [0.25, 1], [segundos - 0.6, 1], [segundos, 0.93]]);
	const salida = vacio(segundos);
	for (const [suya, volumen] of [[nota, 1], [nota * 1.006, 0.6]]) {
		let giro = 0;
		for (let i = 0; i < salida.length; i++) {
			const t = i / RITMO;
			giro += (2 * Math.PI * suya * cae(t)) / RITMO;
			for (let n = 1; n <= 7; n++) salida[i] += Math.sin(n * giro) * n ** -0.8 * volumen * aire(t);
		}
	}
	return salida;
}

/**
 * Una hoja que se pasa: los dedos la levantan, cruza el aire y cae sobre las demás. El roce sube de tono mientras la hoja
 * se dobla, y encima van los crujidos del papel, que son lo que se reconoce.
 */
function hoja(azar, donde, cuando, volumen, lado) {
	const dura = azar.entre(0.55, 0.85);
	const forma = porPuntos([[0, 0], [dura * 0.22, 0.55], [dura * 0.42, 0.3], [dura * 0.74, 1], [dura, 0]]);
	const aire = barrer(ruido(azar, dura), (t) => 700 + 1500 * Math.sin((Math.PI * t) / dura / 1.3), 0.8);
	donde.poner(conForma(aire, (t) => forma(t) ** 1.5), cuando, volumen * 0.5, lado);
	const crujidos = varias(6, () => golpear(azar, [[azar.entre(900, 1700), 1, 0.006], [azar.entre(1900, 3300), 0.7, 0.004]], { blando: 0.2, roce: 0.5, tono: 2400 }));
	for (let t = 0.03; t < dura; t += azar.entre(0.008, 0.05)) {
		donde.poner(crujidos[Math.floor(azar.entre(0, 6))], cuando + t, volumen * forma(t) * azar.uno() ** 2, lado);
	}
	const cae = golpear(azar, [[190, 1, 0.03], [420, 0.5, 0.02]], { blando: 3, varia: 0.1 });
	donde.poner(cae, cuando + dura * 0.8, volumen * 0.7, lado);
}

/** Un cajón del fichero: corre por sus guías de madera, se pasan unas cuantas fichas con el dedo, y se cierra. */
function cajon(azar, donde, cuando, fichas, volumen, lado) {
	const correr = (desde, dura) => {
		const guias = tirones(azar, dura, (t) => 60 + 90 * Math.sin((Math.PI * t) / dura), 0.35);
		const madera = resonar(guias, [[168, 1, 0.03], [305, 0.8, 0.022], [590, 0.4, 0.014], [1080, 0.15, 0.008]]);
		donde.poner(conForma(madera, porPuntos([[0, 0], [dura * 0.3, 1], [dura * 0.8, 0.7], [dura, 0]])), desde, volumen * 0.13, lado);
	};
	const tope = (desde, cuanto) =>
		donde.poner(golpear(azar, [[112, 1, 0.12], [214, 0.8, 0.08], [388, 0.45, 0.05], [820, 0.15, 0.02]], { blando: 1.8, varia: 0.05 }), desde, volumen * cuanto, lado);
	correr(cuando, 0.6);
	tope(cuando + 0.56, 0.7);
	let t = cuando + 1;
	for (let i = 0; i < fichas; i++) {
		const carton = golpear(azar, [[azar.entre(480, 640), 1, 0.014], [azar.entre(1100, 1500), 0.6, 0.008]], { blando: 0.6, roce: 0.3, tono: 2000 });
		donde.poner(carton, t, volumen * azar.entre(0.2, 0.36), lado);
		t += azar.entre(0.09, 0.2);
	}
	correr(t + 0.5, 0.45);
	tope(t + 0.92, 1);
}

/** Un sello de goma: primero en el tampón, blando, y luego en el papel, con la mesa debajo. */
function sello(azar, donde, cuando, volumen, lado) {
	donde.poner(golpear(azar, [[150, 1, 0.05], [290, 0.5, 0.035]], { blando: 4, varia: 0.05 }), cuando, volumen * 0.5, lado);
	const mesa = golpear(azar, [[97, 1, 0.15], [182, 0.8, 0.1], [341, 0.45, 0.06], [720, 0.18, 0.025]], { blando: 1.6, roce: 0.12, tono: 1500, varia: 0.03 });
	donde.poner(mesa, cuando + azar.entre(0.42, 0.5), volumen, lado);
}

/**
 * Alguien que escribe a máquina hasta que dan las `hasta`: palabras, un respiro entre una y otra y, al llegar al margen, el
 * carro que vuelve por su cremallera. No suena la campanilla: en la caja quiere decir «no compila», y aquí nadie ha fallado.
 */
function escribir(azar, donde, cuando, hasta, { nota, cada, volumen, lado }) {
	const golpe = (blando, partes) => golpear(azar, partes.map(([p, v, c]) => [nota * p, v, c]), { blando, roce: 0.16, tono: 2100, varia: 0.05 });
	// La palanca, el tipo que da en el rodillo, que es de goma, y la tecla cuando vuelve a su sitio.
	const teclas = varias(10, () => {
		const suena = new Lienzo(0.2);
		suena.poner(golpe(0.5, [[1, 0.7, 0.035], [1.83, 0.7, 0.026], [3.4, 0.8, 0.017], [6.1, 0.55, 0.01], [9.3, 0.25, 0.006]]));
		return suena.poner(golpe(1.6, [[0.8, 1, 0.03], [2.1, 0.35, 0.014]]), azar.entre(0.055, 0.08), 0.22).datos;
	});
	const barra = varias(4, () => golpe(1.8, [[0.6, 1, 0.07], [1.15, 0.6, 0.045], [2.3, 0.2, 0.02]]));
	const poner = (sonido, t, cuanto) => donde.poner(sonido, t, volumen * cuanto, lado);
	for (let t = cuando, renglon = 0; t < hasta; ) {
		for (let letras = Math.round(azar.entre(3, 9)); letras > 0; letras--, renglon++) {
			poner(teclas[Math.floor(azar.entre(0, 10))], t, azar.entre(0.55, 1));
			t += azar.cerca(cada, 0.3);
		}
		poner(barra[Math.floor(azar.entre(0, 4))], t, azar.entre(0.5, 0.7));
		t += cada * azar.entre(1.1, 2.4);
		if (renglon < 34) continue;
		const cremallera = resonar(tirones(azar, 0.5, (x) => 52 + 70 * x, 0.12), [[nota * 1.6, 1, 0.014], [nota * 3.2, 0.7, 0.009], [nota * 5.3, 0.3, 0.005]]);
		poner(conForma(cremallera, porPuntos([[0, 0], [0.12, 0.8], [0.44, 1], [0.5, 0]])), t, 0.2);
		poner(golpe(1.5, [[0.42, 1, 0.13], [0.9, 0.8, 0.09], [1.7, 0.45, 0.05], [3.6, 0.15, 0.02]]), t + 0.5, 0.85);
		t += azar.entre(1.2, 1.7);
		renglon = 0;
	}
}

/** Un teléfono de baquelita en otro despacho: el macillo va y viene entre sus dos campanas, y al segundo timbrazo descuelgan. */
function telefono(azar, donde, cuando) {
	const campanas = [1015, 1262].map((nota) =>
		varias(3, () => golpear(azar, latiendo([[nota, 1, 0.75], [nota * 2.74, 0.3, 0.3], [nota * 0.51, 0.25, 0.2]], 0.003), { blando: 0.6, varia: 0.004 })));
	const caja = varias(3, () => golpear(azar, [[340, 1, 0.03], [690, 0.5, 0.016]], { blando: 1.2, varia: 0.05 }));
	for (const [desde, dura] of [[0, 1.25], [3, 0.7]]) {
		for (let t = 0, i = 0; t < dura; t += azar.cerca(0.043, 0.03), i++) {
			const llega = Math.min(1, 0.5 + t / 0.2);
			donde.poner(campanas[i % 2][i % 3], cuando + desde + t, 0.3 * llega);
			donde.poner(caja[i % 3], cuando + desde + t, 0.2);
		}
	}
	donde.poner(golpear(azar, [[210, 1, 0.07], [455, 0.7, 0.04], [980, 0.3, 0.015]], { blando: 1.2 }), cuando + 3.95, 1.1);
}

/** Lo que resuena en la boca con cada vocal: a, e, i, o, u. */
const VOCALES = [[720, 1180], [480, 1850], [310, 2150], [510, 900], [340, 760]];

/** Una sílaba cualquiera, en esa nota. En una `boca` más pequeña resuena todo más arriba. */
function silaba(azar, dura, nota, boca = 1) {
	const [grave, aguda] = VOCALES[Math.floor(azar.entre(0, 5))];
	const cuerdas = resonar(tirones(azar, dura, () => nota, 0.012), [[grave * boca, 1, 0.022], [aguda * boca, 0.75, 0.016], [2600, 0.2, 0.01]]);
	return conForma(cuerdas, porPuntos([[0, 0], [0.025, 1], [dura * 0.6, 0.8], [dura, 0]]));
}

/**
 * La radio de la policía: el chasquido al abrir, una voz que da un aviso y el chasquido al cerrar. Solo se sabe que alguien
 * habla, no lo que dice: una frase que se entendiera la estaría leyendo también quien lee código.
 */
function aviso(azar, donde, cuando, silabas) {
	const chasquido = (t, volumen) =>
		donde.poner(conForma(entreFrecuencias(ruido(azar, 0.16), 700, 2300), porPuntos([[0, 0], [0.004, 1], [0.1, 0.6], [0.16, 0]])), t, volumen);
	chasquido(cuando, 0.32);
	let t = cuando + 0.24;
	const voz = azar.entre(104, 122);
	for (let i = 0; i < silabas; i++) {
		const dura = azar.entre(0.12, 0.19) * (i === silabas - 1 ? 1.5 : 1);
		// La frase va cayendo, y cada tres o cuatro sílabas una sube.
		const nota = voz * (1.12 - (0.22 * i) / silabas) * (i % 4 === 1 ? 1.12 : 1);
		donde.poner(silaba(azar, dura, nota), t, 0.5);
		if (azar.uno() < 0.45) donde.poner(conForma(entreFrecuencias(ruido(azar, 0.05), 1200, 2600), porPuntos([[0, 0], [0.02, 1], [0.05, 0]])), t - 0.03, 0.22);
		t += dura + azar.entre(0.015, 0.05) + (azar.uno() < 0.14 ? 0.16 : 0);
	}
	// Mientras el canal está abierto, se oye el aire.
	const abierto = t + 0.12 - cuando;
	donde.poner(conForma(entreFrecuencias(ruido(azar, abierto), 700, 2200), porPuntos([[0, 0], [0.05, 1], [abierto - 0.05, 1], [abierto, 0]])), cuando, 0.045);
	chasquido(t + 0.1, 0.26);
}

/** Alguien que charla durante todo el bucle: una frase, escucha un rato, y otra. Muchos a la vez son el murmullo de una sala. */
function charlar(azar, sitio, { voz, boca, volumen, lado }) {
	// Cada cual empieza en un momento del bucle y le da la vuelta entera: así nadie calla a la vez en la costura.
	const empieza = azar.entre(0, sitio.segundos);
	for (let t = empieza; t < empieza + sitio.segundos - 3; t += azar.entre(0.6, 3.4)) {
		const silabas = Math.round(azar.entre(4, 15));
		const animo = azar.entre(0.6, 1);
		for (let i = 0; i < silabas; i++) {
			const dura = azar.entre(0.1, 0.19) * (i === silabas - 1 ? 1.4 : 1);
			const nota = voz * (1.12 - (0.2 * i) / silabas) * azar.cerca(1, 0.07);
			sitio.poner(silaba(azar, dura, nota, boca), t, volumen * animo * azar.entre(0.6, 1), lado);
			t += dura + azar.entre(0.01, 0.05);
		}
	}
}

/**
 * Una tirada de ruleta: la bola corre por el canto de madera, cada vuelta un poco más despacio, y se la oye pasar. Al caer
 * tropieza con los topes de latón, salta de un sitio a otro, cada vez menos, y se queda en uno.
 */
function tirada(azar, sitio, cuando, { gira, volumen, lado }) {
	const [deprisa, despacio] = [1.75, 0.7];
	const vueltas = (t) => deprisa * t + ((despacio - deprisa) * t * t) / (2 * gira);
	const madera = resonar(ruido(azar, gira), [[430, 0.5, 0.014], [860, 1, 0.009], [1490, 0.7, 0.006], [2300, 0.25, 0.004]]);
	const corre = porPuntos([[0, 0], [0.5, 1], [gira * 0.7, 0.75], [gira - 0.15, 0.55], [gira, 0]]);
	// Dos veces, una por cada lado de la rueda: cuando se aleja del uno, llega al otro.
	for (const [fase, separa] of [[0, -0.14], [0.5, 0.14]]) {
		const pasa = (t) => (0.5 + 0.5 * Math.cos(2 * Math.PI * (vueltas(t) + fase))) ** 2;
		sitio.poner(conForma(madera, (t) => corre(t) * (0.18 + 0.82 * pasa(t))), cuando, volumen * 0.045, lado + separa);
	}
	const topes = varias(3, () => golpear(azar, [[640, 0.7, 0.03], [1270, 1, 0.022], [2180, 0.5, 0.013]], { blando: 0.35, roce: 0.15, tono: 2000, varia: 0.06 }));
	const saltos = varias(6, () => golpear(azar, [[480, 0.8, 0.026], [930, 1, 0.018], [1720, 0.45, 0.01]], { blando: 0.5, roce: 0.12, tono: 1700, varia: 0.09 }));
	let t = cuando + gira - 0.1;
	for (const cuanto of [1, 0.75]) {
		sitio.poner(topes[Math.floor(azar.entre(0, 3))], t, volumen * 1.7 * cuanto, lado + azar.entre(-0.1, 0.1));
		t += azar.entre(0.16, 0.26);
	}
	for (let espera = 0.21, i = 0; espera > 0.034; espera *= azar.entre(0.76, 0.9), i++) {
		sitio.poner(saltos[i % 6], t, volumen * (0.4 + 5 * espera) * azar.entre(0.7, 1), lado + azar.entre(-0.06, 0.06));
		t += espera;
	}
	sitio.poner(golpear(azar, [[290, 1, 0.05], [560, 0.6, 0.03], [1150, 0.2, 0.012]], { blando: 1.1 }), t + 0.05, volumen, lado);
}

/** Unas fichas que alguien va dejando caer una sobre otra, en un paño: son de barro, no de metal, y no tintinean. */
function fichas(azar, sitio, cuando, cuantas, { cada, volumen, lado }) {
	let t = cuando;
	for (let i = 0; i < cuantas; i++) {
		const barro = golpear(azar, [[790, 0.5, 0.014], [1540, 1, 0.011], [2460, 0.6, 0.008]], { blando: 0.4, roce: 0.2, tono: 2200, varia: 0.05 });
		sitio.poner(barro, t, volumen * azar.entre(0.55, 1), lado);
		t += azar.cerca(cada, 0.35);
	}
	sitio.poner(golpear(azar, [[128, 1, 0.05], [236, 0.6, 0.035]], { blando: 4, varia: 0.05 }), t + 0.05, volumen * 0.6, lado);
}

/** Un vaso que se deja en la barra, con algo dentro: casi todo es madera. Sin brindis: sonaría a campanilla, y aquí esa avisa. */
function vaso(azar, sitio, cuando, volumen, lado) {
	const cristal = golpear(azar, [[1320, 0.6, 0.12], [2110, 0.3, 0.07], [3050, 0.12, 0.04]], { blando: 0.7, varia: 0.05 });
	const barra = golpear(azar, [[176, 1, 0.08], [338, 0.6, 0.05], [702, 0.25, 0.025]], { blando: 1.6, varia: 0.05 });
	sitio.poner(barra, cuando, volumen, lado);
	sitio.poner(cristal, cuando + 0.004, volumen * 0.5, lado);
}

/** Alguien que cruza un suelo de mármol: el tacón, que es lo que retumba, y la suela detrás. Va de un lado a otro. */
function pasos(azar, sitio, cuando, cuantos, { cada, volumen, de, a, lejos }) {
	const tacon = varias(6, () => golpear(azar, [[186, 0.8, 0.05], [412, 1, 0.034], [905, 0.6, 0.02], [1720, 0.25, 0.01]], { blando: 0.6, roce: 0.16, tono: 1900, varia: 0.05 }));
	const suela = varias(4, () => golpear(azar, [[148, 1, 0.04], [330, 0.5, 0.025]], { blando: 1.8, roce: 0.08, tono: 1400, varia: 0.06 }));
	for (let i = 0; i < cuantos; i++) {
		const camino = i / Math.max(1, cuantos - 1);
		const t = cuando + i * cada + azar.entre(-0.02, 0.02);
		const suena = volumen * lejos(camino) * azar.entre(0.8, 1);
		sitio.poner(tacon[i % 6], t, suena * (i % 2 ? 0.88 : 1), de + (a - de) * camino);
		sitio.poner(suela[i % 4], t + azar.entre(0.07, 0.09), suena * 0.45, de + (a - de) * camino);
	}
}

/** Todo por triplicado: tres veces el tampón y tres veces el papel, y la última con más ganas. */
function triplicado(azar, donde, cuando, volumen, lado) {
	for (const [i, cuanto] of [0.8, 0.85, 1].entries()) sello(azar, donde, cuando + i * 0.94, volumen * cuanto, lado);
}

/** Una ventanilla de guillotina: salta el pestillo, el bastidor sube a tirones, con su cristal temblando, y da arriba. */
function ventanilla(azar, donde, cuando, volumen, lado) {
	donde.poner(golpear(azar, [[620, 1, 0.03], [1390, 0.6, 0.018], [2240, 0.25, 0.01]], { blando: 0.5, roce: 0.1, tono: 2000 }), cuando, volumen * 0.5, lado);
	const dura = 0.8;
	const guias = tirones(azar, dura, (t) => 42 + 95 * Math.sin((Math.PI * t) / dura), 0.35);
	const bastidor = resonar(guias, [[174, 1, 0.035], [342, 0.8, 0.026], [655, 0.45, 0.016], [1480, 0.22, 0.02], [2130, 0.1, 0.014]]);
	donde.poner(conForma(bastidor, porPuntos([[0, 0], [0.2, 0.7], [0.62, 1], [dura, 0]])), cuando + 0.3, volumen * 0.15, lado);
	const tope = [[118, 1, 0.13], [231, 0.8, 0.09], [447, 0.4, 0.05], [1510, 0.12, 0.05]];
	donde.poner(golpear(azar, tope, { blando: 1.5, varia: 0.05 }), cuando + 1.07, volumen, lado);
}

/**
 * El siguiente: zumba la chicharra y caen las tres paletas del número. No es una campanilla a propósito: en la caja, la
 * campanilla quiere decir «no compila».
 */
function turno(azar, donde, cuando, volumen, lado) {
	const dura = 0.46;
	const armadura = resonar(tirones(azar, dura, () => 100, 0.004), [[300, 0.8, 0.012], [610, 1, 0.01], [1120, 0.5, 0.007], [1900, 0.15, 0.004]]);
	donde.poner(conForma(armadura, porPuntos([[0, 0], [0.03, 1], [dura - 0.06, 0.9], [dura, 0]])), cuando, volumen * 0.2, lado);
	for (const [luego, cuanto] of [[0.78, 1], [0.9, 0.8], [0.99, 0.9]]) {
		const paleta = golpear(azar, [[540, 1, 0.02], [1180, 0.7, 0.012], [2050, 0.3, 0.007]], { blando: 0.6, roce: 0.22, tono: 1900, varia: 0.06 });
		donde.poner(paleta, cuando + luego, volumen * 0.55 * cuanto, lado);
	}
}

/**
 * El ascensor de reja. Alguien cierra la reja, que traquetea y se aprieta al llegar al tope; arranca el motor, que zumba en
 * la, como los cables; pasa un piso tras otro, cada vez más lejos, y se para. `sube` son los segundos de viaje. Lo de `aqui`
 * se oye al lado, y lo de `arriba`, por el hueco.
 */
function ascensor(azar, aqui, arriba, cuando, { sube, volumen, lado }) {
	const reja = (donde, desde, dura, cuanto) => {
		const tijeras = tirones(azar, dura, (t) => 17 + (30 * t) / dura, 0.3);
		const laton = resonar(tijeras, [[410, 0.8, 0.034], [830, 1, 0.026], [1420, 0.6, 0.017], [2210, 0.3, 0.01]]);
		donde.poner(conForma(laton, porPuntos([[0, 0], [dura * 0.2, 0.7], [dura * 0.85, 1], [dura, 0]])), desde, volumen * 0.14 * cuanto, lado);
		const tope = [[146, 1, 0.13], [305, 0.8, 0.09], [670, 0.45, 0.06], [1260, 0.2, 0.05]];
		donde.poner(golpear(azar, tope, { blando: 1.3, varia: 0.05 }), desde + dura - 0.02, volumen * cuanto, lado);
	};
	reja(aqui, cuando, 0.85, 1);
	const sale = cuando + 1.7;
	const rele = (donde, desde, cuanto) =>
		donde.poner(golpear(azar, [[92, 1, 0.16], [184, 0.9, 0.11], [372, 0.5, 0.06], [790, 0.2, 0.03]], { blando: 2, varia: 0.04 }), desde, volumen * cuanto, lado);
	rele(aqui, sale, 0.7);
	// El motor coge su nota al arrancar y la suelta al frenar. Mientras, la cabina se aleja.
	const nota = porPuntos([[0, 0.55], [0.9, 1], [sube - 0.8, 1], [sube, 0.5]]);
	const suena = porPuntos([[0, 0], [0.4, 1], [sube * 0.6, 0.7], [sube - 0.5, 0.5], [sube, 0]]);
	const motor = vacio(sube);
	let giro = 0;
	for (let i = 0; i < motor.length; i++) {
		const t = i / RITMO;
		giro += (2 * Math.PI * 110 * nota(t)) / RITMO;
		const late = 1 + 0.16 * Math.sin(2 * Math.PI * 6.3 * t);
		motor[i] = suena(t) * late * [1, 0.8, 0.5, 0.34, 0.2, 0.12].reduce((s, v, n) => s + v * Math.sin((n + 1) * giro), 0);
	}
	aqui.poner(filtrar(motor, 'graves', 620), sale, volumen * 0.13, lado);
	// Las guías rozan, y en cada piso hay un tope que suena al pasar.
	aqui.poner(conForma(entreFrecuencias(ruido(azar, sube), 160, 620), suena), sale, volumen * 0.2, lado);
	for (let t = 1.5; t < sube - 0.7; t += 1.6) {
		const piso = golpear(azar, [[205, 1, 0.06], [440, 0.7, 0.04], [1010, 0.25, 0.022]], { blando: 1, varia: 0.05 });
		aqui.poner(piso, sale + t, volumen * 0.55 * suena(t), lado);
	}
	rele(arriba, sale + sube - 0.05, 0.9);
	reja(arriba, sale + sube + 0.9, 0.95, 0.8);
}

/**
 * El timbre de recepción: el botón, que baja, y la copa. Uno solo y sin brillo. En la caja, dos seguidos son la alarma, y uno
 * agudo quiere decir «no compila»: este es más grave que los dos y viene de la otra punta del vestíbulo.
 */
function timbre(azar, donde, cuando, volumen, lado) {
	donde.poner(golpear(azar, [[310, 1, 0.03], [640, 0.5, 0.018]], { blando: 1.2, varia: 0.05 }), cuando, volumen * 0.5, lado);
	const copa = latiendo(modosDe(698, COPA, 1, 0.8, { baja: 1.5, apaga: 1 }), 0.003);
	donde.poner(golpear(azar, copa, { blando: 0.9, varia: 0.003 }), cuando + 0.012, volumen, lado);
}

/** Alguien que cruza la moqueta: del zapato no queda nada, solo el peso, y de vez en cuando una tabla. */
function pisadas(azar, donde, cuando, cuantas, { cada, volumen, de, a }) {
	const suela = varias(6, () => golpear(azar, [[74, 1, 0.07], [131, 0.8, 0.05], [246, 0.35, 0.03]], { blando: 7, varia: 0.08 }));
	const roce = varias(4, () => conForma(entreFrecuencias(ruido(azar, 0.16), 260, 1100), porPuntos([[0, 0], [0.05, 1], [0.16, 0]])));
	for (let i = 0; i < cuantas; i++) {
		const [t, lado] = [cuando + i * cada + azar.entre(-0.02, 0.02), de + ((a - de) * i) / Math.max(1, cuantas - 1)];
		donde.poner(suela[i % 6], t, volumen * azar.entre(0.75, 1), lado);
		donde.poner(roce[i % 4], t + 0.03, volumen * 0.05 * azar.entre(0.6, 1), lado);
	}
}

/** Una maleta que se deja en el suelo: el cuero, lo que lleva dentro y, detrás, el asa que cae. */
function maleta(azar, donde, cuando, volumen, lado) {
	donde.poner(golpear(azar, [[82, 1, 0.12], [147, 0.8, 0.08], [266, 0.4, 0.05]], { blando: 6, varia: 0.05 }), cuando, volumen, lado);
	for (const [luego, cuanto] of [[0.17, 0.3], [0.24, 0.14]]) {
		donde.poner(golpear(azar, [[520, 1, 0.02], [1130, 0.6, 0.012], [1960, 0.25, 0.007]], { blando: 0.8, varia: 0.08 }), cuando + luego, volumen * cuanto, lado);
	}
}

/** Una llave con su chapa, que vuelve al mostrador: la chapa da en la madera y las dos tintinean, muy poco. */
function llave(azar, donde, cuando, volumen, lado) {
	donde.poner(golpear(azar, [[230, 1, 0.05], [470, 0.7, 0.03]], { blando: 1.4, varia: 0.05 }), cuando, volumen * 0.7, lado);
	for (const [luego, cuanto] of [[0, 1], [0.06, 0.55], [0.1, 0.4], [0.19, 0.3]]) {
		const chapa = modosDe(azar.cerca(1130, 0.1), BARRA, 1, 0.07, { baja: 1.1, apaga: 0.9 });
		donde.poner(golpear(azar, chapa, { blando: 0.5, varia: 0.03 }), cuando + luego, volumen * 0.5 * cuanto, lado);
	}
}

/** La puerta giratoria: entra alguien, y las hojas siguen pasando solas, cada vez más despacio. Sus cepillos barren el aire. */
function giratoria(azar, donde, cuando, volumen, lado) {
	for (let i = 0, t = cuando, dura = 0.55; i < 6; i++, t += dura * 0.92, dura *= 1.17) {
		const aire = barrer(ruido(azar, dura), (x) => 260 + 420 * Math.sin((Math.PI * x) / dura), 0.7);
		donde.poner(conForma(aire, porPuntos([[0, 0], [dura * 0.45, 1], [dura, 0]])), t, volumen * 0.8 ** i, lado);
	}
}

/** Alguien que toca el piano en otra sala. Cada nota es `[cuándo, cuál, cuánto dura, con qué fuerza]`. */
function pianoLejos(azar, segundos, notas) {
	const salon = new Lienzo(segundos, EN_BUCLE);
	for (const [cuando, nota, dura, fuerza = 0.5] of notas) salon.poner(piano(azar, hercios(nota), dura, fuerza), cuando + azar.entre(-0.02, 0.02), fuerza);
	return salon.datos;
}

/**
 * Una clasificadora: a cada vuelta, una uña empuja una carta, los rodillos se la llevan y cae en su casilla. Da `vueltas`
 * enteras en el bucle, y a ratos va más llena: entonces se la oye más.
 */
function clasificadora(azar, sitio, { vueltas, nota, volumen, lado }) {
	const cada = sitio.segundos / vueltas;
	const golpe = (blando, partes) => varias(5, () => golpear(azar, partes.map(([p, v, c]) => [nota * p, v, c]), { blando, roce: 0.1, tono: 1700, varia: 0.04 }));
	const unna = golpe(1.6, [[1, 1, 0.07], [1.9, 0.7, 0.045], [3.7, 0.3, 0.022]]);
	const rodillo = golpe(0.7, [[3.1, 0.8, 0.026], [5.6, 1, 0.018], [9.2, 0.4, 0.01]]);
	const carta = varias(6, () => {
		const cae = golpear(azar, [[azar.entre(520, 700), 1, 0.012], [azar.entre(1200, 1700), 0.6, 0.007]], { blando: 0.7, roce: 0.35, tono: 1900 });
		return new Lienzo(0.12).poner(conForma(entreFrecuencias(ruido(azar, 0.07), 600, 2200), porPuntos([[0, 0], [0.05, 0.3], [0.07, 0]]))).poner(cae, 0.06).datos;
	});
	const carga = racha(azar, sitio.segundos, 0.7);
	for (let i = 0; i < vueltas; i++) {
		const t = i * cada;
		const suena = volumen * Math.max(0.35, carga(t));
		sitio.poner(unna[i % 5], t + azar.entre(-0.006, 0.006), suena * azar.entre(0.8, 1), lado);
		sitio.poner(rodillo[(i * 3) % 5], t + cada * 0.36 + azar.entre(-0.006, 0.006), suena * azar.entre(0.4, 0.6), lado);
		// No siempre hay carta: por eso no parece una máquina de coser.
		if (azar.uno() < 0.72) sitio.poner(carta[Math.floor(azar.entre(0, 6))], t + cada * azar.entre(0.55, 0.72), suena * azar.entre(0.3, 0.75), lado + azar.entre(-0.08, 0.08));
	}
}

/**
 * Alguien que transmite. Un punto dura `punto` segundos, y lo demás sale de ahí, pero es una mano: ninguna señal mide justo
 * lo que tiene que medir. Es un pitido grave, que entra y sale en unos milisegundos para no chasquear. Devuelve cuándo acaba.
 */
function transmitir(azar, donde, cuando, palabra, { punto, nota, volumen, lado }) {
	let acaba = cuando;
	for (const [desde, cuanto] of enMorse(palabra)) {
		const dura = cuanto * punto * azar.cerca(1, 0.06);
		const giro = (2 * Math.PI * hercios(nota)) / RITMO;
		const onda = vacio(dura).map((_, i) => Math.sin(giro * i) + 0.16 * Math.sin(2 * giro * i) + 0.05 * Math.sin(3 * giro * i));
		const empieza = cuando + (desde + azar.entre(-0.1, 0.1)) * punto;
		donde.poner(conForma(onda, porPuntos([[0, 0], [0.012, 1], [dura - 0.016, 0.94], [dura, 0]])), empieza, volumen, lado);
		acaba = empieza + dura;
	}
	return acaba;
}

/**
 * Un cartucho que viaja por el tubo neumático: el aire lo empuja, silba grave en el latón y pasa las uniones, y se le oye
 * cruzar el techo, de `de` a `a`. Si llega aquí, levanta la tapa, cae en su bandeja y el tubo se queda soplando.
 */
function porElTubo(azar, sitio, cuando, { viaja, volumen, de, a, llega = true }) {
	const lado = (t) => ((de + ((a - de) * Math.min(t, viaja)) / viaja) * Math.PI) / 2;
	const poner = (sonido, luego, cuanto) =>
		[Math.cos, Math.sin].forEach((parte, i) => sitio.lados[i].poner(conForma(sonido, (t) => parte(lado(t + luego))), cuando + luego, volumen * cuanto));
	const cerca = llega ? porPuntos([[0, 0], [viaja * 0.5, 0.45], [viaja * 0.92, 1], [viaja, 0]]) : porPuntos([[0, 0], [0.12, 1], [viaja * 0.4, 0.5], [viaja, 0]]);
	const aire = ruido(azar, viaja);
	// Dos notas del mismo tubo, que suben y bajan con la prisa que lleva.
	const prisa = (t) => 0.75 + 0.45 * Math.sin((Math.PI * t) / viaja);
	for (const [nota, cuanto, q] of [[330, 1, 3], [690, 0.45, 4]]) poner(conForma(barrer(aire, (t) => nota * prisa(t), q), cerca), 0, 1.5 * cuanto);
	const roza = resonar(tirones(azar, viaja, (t) => 55 * prisa(t), 0.4), [[410, 1, 0.02], [835, 0.7, 0.013], [1430, 0.3, 0.008]]);
	poner(conForma(roza, cerca), 0, 0.08);
	for (let t = 0.3; t < viaja - 0.15; t += 0.42) {
		poner(golpear(azar, [[268, 1, 0.07], [540, 0.6, 0.05], [1090, 0.25, 0.03]], { blando: 1.2, varia: 0.05 }), t, 0.5 * cerca(t));
	}
	if (!llega) return;
	poner(golpear(azar, [[320, 0.8, 0.05], [655, 1, 0.04], [1240, 0.45, 0.025]], { blando: 0.8, roce: 0.08, tono: 1800, varia: 0.04 }), viaja, 0.8);
	for (const [luego, cuanto] of [[0.2, 1], [0.37, 0.4], [0.47, 0.2]]) {
		poner(golpear(azar, [[128, 1, 0.11], [251, 0.8, 0.09], [585, 0.4, 0.1], [1015, 0.2, 0.08]], { blando: 1.8, varia: 0.04 }), viaja + luego, cuanto);
	}
	poner(conForma(barrer(ruido(azar, 0.9), (t) => 420 - 220 * t, 1.6), porPuntos([[0, 0], [0.06, 0.8], [0.9, 0]])), viaja, 0.55);
}

/** Una saca llena que alguien deja caer en la tarima: cae entera, y luego se le asientan las cartas. */
function saca(azar, donde, cuando, volumen, lado) {
	donde.poner(golpear(azar, [[61, 1, 0.16], [104, 0.9, 0.12], [178, 0.5, 0.07], [330, 0.2, 0.04]], { blando: 7, varia: 0.05 }), cuando, volumen, lado);
	const lona = conForma(entreFrecuencias(ruido(azar, 0.5), 220, 1300), porPuntos([[0, 0], [0.03, 1], [0.12, 0.35], [0.5, 0]]));
	donde.poner(lona, cuando, volumen * 0.22, lado);
}

/**
 * Lo que arde: un fondo grave que tiembla, como tiembla la llama, varias veces por segundo y nunca igual. `aviva(t)` dice
 * cuánto le están soplando en cada momento, y con el aire no solo suena más: también sube.
 */
function lumbre(azar, segundos, aviva) {
	return [0, 1].map(() => {
		const aire = ruido(azar, segundos);
		const temblor = filtrar(filtrar(ruido(azar, segundos), 'graves', 7, EN_BUCLE), 'graves', 11, EN_BUCLE);
		const medio = Math.sqrt(temblor.reduce((s, m) => s + m * m, 0) / temblor.length);
		const tiembla = (i) => Math.max(0.25, 1 + (0.34 * temblor[i]) / medio);
		const fondo = entreFrecuencias(aire, 70, 240, EN_BUCLE);
		const cuerpo = filtrar(entreFrecuencias(aire, 200, 620, EN_BUCLE), 'graves', 520, EN_BUCLE);
		return fondo.map((m, i) => tiembla(i) * (m * (0.7 + 0.3 * aviva(i / RITMO)) + cuerpo[i] * 0.7 * aviva(i / RITMO)));
	});
}

/**
 * Una vuelta de fuelle: se levanta, y cruje el cuero y se abre la válvula; se deja caer, y sopla por la tobera, despacio, lo
 * que tarda en vaciarse. Es el paso de quien respira.
 */
function soplido(azar, donde, cuando, { levanta, sopla, volumen, lado }) {
	const cuero = resonar(tirones(azar, levanta, (t) => 20 + (16 * t) / levanta, 0.4), [[178, 1, 0.045], [312, 0.7, 0.03], [596, 0.3, 0.018]]);
	donde.poner(conForma(cuero, porPuntos([[0, 0], [levanta * 0.35, 1], [levanta * 0.8, 0.5], [levanta, 0]])), cuando, volumen * 0.05, lado);
	const valvula = golpear(azar, [[152, 1, 0.06], [286, 0.6, 0.04], [610, 0.18, 0.02]], { blando: 3, varia: 0.06 });
	donde.poner(valvula, cuando + levanta, volumen * 0.2, lado);
	// Sale por una tobera de hierro y se mete en el carbón: del siseo no queda nada.
	const aire = filtrar(barrer(ruido(azar, sopla), (t) => 230 + 240 * Math.sin((Math.PI * t) / sopla), 0.9), 'graves', 680);
	donde.poner(conForma(aire, porPuntos([[0, 0], [sopla * 0.32, 1], [sopla * 0.6, 0.72], [sopla, 0]])), cuando + levanta, volumen, lado);
}

/** Las brasas: chasquidos muy pequeños que vienen a rachas, y de vez en cuando un carbón que se parte y se asienta. */
function crepitar(azar, sitio, { porSegundo, volumen, aviva }) {
	const chispas = varias(24, () =>
		golpear(azar, [[azar.entre(620, 1500), 1, azar.entre(0.004, 0.01)], [azar.entre(1500, 2900), 0.55, 0.005]], { blando: 0.25, roce: 0.3, tono: 1900 }));
	const carbones = varias(6, () => golpear(azar, [[azar.entre(240, 380), 1, 0.03], [azar.entre(700, 1100), 0.7, 0.016], [azar.entre(1500, 2200), 0.3, 0.008]], { blando: 0.8, roce: 0.12, tono: 1500 }));
	const cerca = () => 0.5 + azar.entre(-0.22, 0.22);
	for (let t = 0; t < sitio.segundos; ) {
		// Una racha de unas cuantas, muy juntas, y luego un rato de nada.
		const lado = cerca();
		for (let quedan = Math.round(azar.entre(1, 7)); quedan > 0; quedan--) {
			sitio.poner(chispas[Math.floor(azar.entre(0, 24))], t, volumen * (0.15 + 0.85 * azar.uno() ** 3) * (0.6 + 0.4 * aviva(t % sitio.segundos)), lado);
			t += azar.entre(0.012, 0.09);
		}
		t += (azar.entre(0.3, 1.7) * 4) / porSegundo;
	}
	for (let t = azar.entre(1, 3); t < sitio.segundos; t += azar.entre(3.2, 6.5)) {
		const lado = cerca();
		sitio.poner(carbones[Math.floor(azar.entre(0, 6))], t, volumen * azar.entre(0.9, 1.4), lado);
		sitio.poner(carbones[Math.floor(azar.entre(0, 6))], t + azar.entre(0.05, 0.14), volumen * azar.entre(0.3, 0.6), lado);
	}
}

/**
 * Unos martillazos. El golpe bueno cae en el hierro caliente, que es blando y casi no suena; lo que canta es el rebote, que
 * da en el yunque pelado, cada vez más flojo y más seguido. El yunque está en la, con su octava y su quinta: la nota que cabe
 * en casi cualquier acorde de la música.
 */
function martillazos(azar, donde, cuando, golpes, { volumen, lado }) {
	const hierro = (cuanto) => [[440, 0.7, 0.95], [441.3, 0.42, 0.7], [880, 0.62, 0.6], [1319, 0.34, 0.34], [1862, 0.08, 0.1]].map(([f, v, c]) => [f, v * cuanto, c]);
	let t = cuando;
	for (const fuerza of golpes) {
		const golpe = golpear(azar, [[84, 1, 0.13], [151, 0.8, 0.09], [268, 0.45, 0.06], [530, 0.2, 0.04]], { blando: 4.5, varia: 0.03 });
		donde.poner(golpe, t, volumen * 0.8 * fuerza, lado);
		donde.poner(golpear(azar, hierro(1), { blando: 1.2, varia: 0.001 }), t, volumen * 0.2 * fuerza, lado);
		for (const [luego, cuanto] of [[0.205, 0.42], [0.335, 0.24], [0.42, 0.13], [0.475, 0.07]]) {
			donde.poner(golpear(azar, hierro(1), { blando: 0.8, varia: 0.001 }), t + azar.cerca(luego, 0.03), volumen * cuanto * fuerza, lado);
		}
		t += azar.cerca(1.08, 0.03);
	}
}

/**
 * El reloj de la torre. El péndulo mide cuatro metros: da un golpe cada dos segundos. En cada uno cae el áncora, que es lo que
 * manda; detrás se acomodan las ruedas, primero la de un lado y luego la del otro, y la más grande se queja al avanzar su medio
 * diente. Entre golpe y golpe se oye pasar la lenteja, que mueve el aire de una punta a la otra.
 */
function maquinaria(azar, sitio, { golpes, volumen }) {
	const cada = sitio.segundos / golpes;
	const ancora = (base, blando) => golpear(azar, [[83, 0.4, 0.3], [132, 0.45, 0.23], [215, 0.7, 0.17], [378, 1, 0.12], [690, 0.65, 0.07], [1230, 0.22, 0.03]].map(([f, v, c]) => [f * base, v, c]), { blando, roce: 0.05, tono: 1200, varia: 0.012 });
	const piezas = varias(6, () => golpear(azar, [[176, 0.6, 0.13], [311, 1, 0.11], [655, 0.65, 0.065], [1190, 0.28, 0.035]], { blando: 1.2, varia: 0.07 }));
	for (let i = 0; i < golpes; i++) {
		const [vuelve, suena] = [i % 2, volumen * azar.entre(0.92, 1)];
		const cuando = 0.25 + i * cada + azar.entre(-0.003, 0.003);
		// A la vuelta suena un poco más abajo: así se sabe cuál es el tic y cuál, el tac.
		const base = vuelve ? 0.86 : 1;
		sitio.poner(ancora(base, 2), cuando, suena, 0.5);
		sitio.poner(ancora(base, 3), cuando + 0.046, suena * 0.5, 0.5);
		for (const [luego, cuanto, lado] of [[0.11, 0.42, 0.2], [0.19, 0.28, 0.8], [0.3, 0.16, 0.24]]) {
			sitio.poner(piezas[Math.floor(azar.entre(0, 6))], cuando + azar.cerca(luego, 0.08), suena * cuanto * azar.entre(0.7, 1), lado);
		}
		const cede = tirones(azar, 0.62, (t) => 34 - 30 * t, 0.3);
		const queja = resonar(cede, [[98, 1, 0.09], [164, 0.85, 0.07], [290, 0.5, 0.05], [548, 0.22, 0.03]]);
		sitio.poner(conForma(queja, porPuntos([[0, 0], [0.12, 1], [0.35, 0.5], [0.62, 0]])), cuando + 0.05, suena * 0.05, 0.22);
		// La lenteja, por en medio cuando más corre: justo entre dos golpes.
		const aire = barrer(ruido(azar, cada), (t) => 150 + 190 * Math.sin((Math.PI * t) / cada), 0.8);
		const [de, a] = vuelve ? [0.75, 0.25] : [0.25, 0.75];
		[Math.cos, Math.sin].forEach((parte, k) =>
			sitio.lados[k].poner(conForma(aire, (t) => Math.sin((Math.PI * t) / cada) ** 2 * parte(((de + ((a - de) * t) / cada) * Math.PI) / 2)), cuando, volumen * 0.2));
	}
}

/**
 * Una paloma que arrulla: «cu-curru-cuu». Es casi solo una nota, porque canta con el pico cerrado, y la del medio va ronca, con
 * el buche temblando. Nunca se queda en un tono: sube y cae.
 */
function arrullo(azar, donde, cuando, { nota, volumen, lado }) {
	for (const [desde, dura, puntos, ronca] of [
		[0, 0.2, [0.84, 0.94, 0.9], 0], [0.28, 0.66, [0.92, 1.09, 0.94], 0.6], [1.04, 0.38, [0.93, 0.88, 0.78], 0.15]
	]) {
		const largo = azar.cerca(dura, 0.06);
		const tono = porPuntos([[0, puntos[0]], [largo * 0.35, puntos[1]], [largo, puntos[2]]]);
		const forma = porPuntos([[0, 0], [largo * 0.25, 0.9], [largo * 0.6, 1], [largo, 0]]);
		let giro = 0;
		const canta = vacio(largo).map((_, i) => {
			const t = i / RITMO;
			giro += (2 * Math.PI * nota * tono(t)) / RITMO;
			const buche = 1 - ronca * (0.5 + 0.5 * Math.sin(2 * Math.PI * 23 * t));
			return forma(t) * buche * (Math.sin(giro) + 0.24 * Math.sin(2 * giro) + 0.07 * Math.sin(3 * giro));
		});
		const soplo = conForma(entreFrecuencias(ruido(azar, largo), nota * 0.8, nota * 2.2), forma);
		donde.poner(canta.map((m, i) => m + soplo[i] * 0.16), cuando + desde, volumen, lado);
	}
}

/** Una que cambia de viga: las dos primeras palmadas, que dan una con otra, y luego el aire, cada vez más despacio y más lejos. */
function aleteo(azar, donde, cuando, { palmadas, volumen, de, a }) {
	const pluma = varias(6, () => conForma(entreFrecuencias(ruido(azar, 0.1), 200, 1500), porPuntos([[0, 0], [0.02, 1], [0.055, 0.35], [0.1, 0]])));
	for (let i = 0, t = cuando; i < palmadas; i++, t += azar.cerca(0.098 + 0.004 * i, 0.06)) {
		const camino = i / (palmadas - 1);
		const [lado, suena] = [de + (a - de) * camino, volumen * (1 - 0.75 * camino) * azar.entre(0.8, 1)];
		donde.poner(pluma[i % 6], t, suena, lado);
		if (i < 2) donde.poner(golpear(azar, [[310, 1, 0.02], [720, 0.7, 0.013], [1480, 0.25, 0.007]], { blando: 1, varia: 0.08 }), t, suena * 0.7, lado);
	}
}

/**
 * Una campana grande, en otra torre: un golpe solo, que es un cuarto y no dice qué hora es. Está en re, con su tercera menor, fa,
 * y su quinta, la: las notas del acorde de casa, porque la música suena encima. Desde tan lejos el golpe no llega, solo lo de después.
 */
function campanada(azar, donde, cuando, volumen, lado) {
	const re = hercios('re3');
	const bronce = [[re / 2, 0.3, 7], [re, 0.8, 5.5], [re * 1.189, 0.5, 4.2], [re * 1.5, 0.22, 3], [re * 2, 1, 3.6], [re * 3, 0.36, 1.9], [re * 4, 0.16, 1.2]];
	const toca = golpear(azar, latiendo(bronce, 0.0018), { blando: 4, varia: 0.0008 });
	donde.poner(conForma(toca, (t) => Math.min(1, t / 0.05)), cuando, volumen, lado);
}

/**
 * Una gota gorda en el cubo de una gotera. Lo que se oye es el agua, que ya cubre el fondo; el cinc contesta detrás, bajo y corto, y
 * enseguida cae la salpicadura, que es otra gota más pequeña.
 */
function enElCubo(azar, nota) {
	const suena = new Lienzo(0.75);
	suena.poner(enAgua(azar, nota, azar.entre(0.08, 0.11)), 0, 0.75);
	suena.poner(golpear(azar, [[286, 0.7, 0.3], [447, 1, 0.34], [742, 0.45, 0.2], [1130, 0.16, 0.1]], { blando: 1.3, varia: 0.012 }), 0.004, 0.3);
	suena.poner(enAgua(azar, nota * azar.entre(1.3, 1.5), 0.05), azar.entre(0.13, 0.19), azar.entre(0.1, 0.24));
	return suena.datos;
}

/**
 * Una tiza que raya el cemento: cada trazo empieza al apoyarla, roza a tirones muy seguidos y acaba en cuanto se levanta. Es sorda,
 * porque la tiza es blanda y el suelo, basto: nada del chirrido de una pizarra. `trazos` dice lo que dura cada uno.
 */
function rayar(azar, donde, cuando, trazos, volumen, lado) {
	for (const dura of trazos) {
		donde.poner(golpear(azar, [[340, 1, 0.012], [820, 0.6, 0.008], [1650, 0.25, 0.004]], { blando: 0.9, roce: 0.12, tono: 1500, varia: 0.08 }), cuando, volumen * 0.8, lado);
		const granos = tirones(azar, dura, (t) => 210 + 130 * Math.sin((Math.PI * t) / dura), 0.55);
		const raya = resonar(granos, [[690, 0.5, 0.007], [1240, 1, 0.005], [2050, 0.55, 0.003]]);
		const polvo = entreFrecuencias(ruido(azar, dura), 900, 2600);
		const forma = porPuntos([[0, 0.3], [dura * 0.3, 1], [dura * 0.85, 0.8], [dura, 0]]);
		donde.poner(raya.map((m, i) => (m * 0.16 + polvo[i] * 0.3) * forma(i / RITMO)), cuando + 0.012, volumen, lado);
		cuando += dura + azar.entre(0.24, 0.42);
	}
}

/** Una tabla que cede al enfriarse la noche: unos pocos tirones, cada vez más separados, en madera gruesa. */
function crujido(azar, donde, cuando, segundos, volumen, lado) {
	const cede = tirones(azar, segundos, (t) => 40 - (30 * t) / segundos, 0.4);
	const viga = resonar(cede, [[121, 1, 0.09], [213, 0.9, 0.07], [366, 0.5, 0.045], [640, 0.2, 0.02]]);
	donde.poner(conForma(viga, porPuntos([[0, 0], [segundos * 0.2, 0.8], [segundos * 0.5, 1], [segundos, 0]])), cuando, volumen, lado);
}

/**
 * Una cinta transportadora en marcha. Debajo de la goma hay una fila de rodillos, cada uno con su holgura, y cada uno da un toque
 * sordo por vuelta. Ninguno tiene la misma prisa que el de al lado: juntos no llevan compás, y por eso traquetean y no hacen tictac.
 * De fondo, la goma que pasa. `vueltas` es lo que da de media un rodillo en todo el bucle; siempre enteras, para que no haya costura.
 */
function rodar(azar, sitio, { rodillos, vueltas, nota, volumen, de, a }) {
	const { segundos } = sitio;
	for (let i = 0; i < rodillos; i++) {
		const suya = azar.cerca(nota, 0.13);
		const toques = varias(4, () =>
			golpear(azar, [[suya, 1, 0.06], [suya * 1.93, 0.75, 0.04], [suya * 3.7, 0.42, 0.022], [suya * 6.4, 0.14, 0.011]], { blando: 1.7, roce: 0.04, tono: 1300, varia: 0.03 }));
		const suyas = Math.round(vueltas * azar.entre(0.82, 1.18));
		const [empieza, gasto, lado] = [azar.entre(0, segundos), azar.entre(0.35, 1), de + ((a - de) * i) / (rodillos - 1)];
		for (let v = 0; v < suyas; v++) {
			const cuando = empieza + ((v + azar.entre(-0.04, 0.04)) * segundos) / suyas;
			sitio.poner(toques[v % 4], cuando, volumen * gasto * azar.entre(0.55, 1), lado);
		}
	}
	// La goma, que arrastra y tiembla un poco al paso de cada grapa.
	const goma = entreFrecuencias(ruido(azar, segundos), nota * 0.55, nota * 2.6, EN_BUCLE);
	const grapa = (2 * Math.PI * Math.round(vueltas * 1.6)) / segundos;
	sitio.poner(conForma(filtrar(goma, 'graves', nota * 1.8, EN_BUCLE), (t) => 1 + 0.18 * Math.sin(grapa * t)), 0, volumen * 0.5, (de + a) / 2);
}

/**
 * Un escape de vapor. La válvula se levanta, sopla y vuelve a su asiento. No asusta porque no empieza de golpe: tarda dos décimas en
 * coger fuerza, baja de tono según pierde presión y se va apagando sola.
 */
function vapor(azar, donde, cuando, { sopla, volumen, lado }) {
	const valvula = (cuanto) => golpear(azar, [[338, 1, 0.04], [702, 0.7, 0.03], [1390, 0.3, 0.018]], { blando: 1.4, varia: 0.05 }).map((m) => m * cuanto);
	donde.poner(valvula(0.5), cuando, volumen, lado);
	const aire = barrer(ruido(azar, sopla), (t) => 640 + 1150 * Math.exp((-2.2 * t) / sopla), 0.8);
	donde.poner(conForma(aire, porPuntos([[0, 0], [0.22, 1], [sopla * 0.4, 0.62], [sopla * 0.75, 0.2], [sopla, 0]])), cuando + 0.03, volumen, lado);
	donde.poner(valvula(0.8), cuando + sopla * 0.93, volumen, lado);
}

/** Unas latas vacías que se alcanzan en la cinta y se dan unas con otras: cada una, su nota, corta y hueca, y la fila se aprieta. */
function latas(azar, donde, cuando, cuantas, { volumen, de, a }) {
	for (let i = 0, t = cuando; i < cuantas; i++, t += azar.entre(0.13, 0.34)) {
		const nota = azar.entre(470, 690);
		const chapa = golpear(azar, [[nota * 0.58, 0.55, 0.05], [nota, 1, 0.11], [nota * 1.62, 0.6, 0.07], [nota * 2.7, 0.3, 0.035]], { blando: 0.8, roce: 0.08, tono: 1900, varia: 0.02 });
		const suena = volumen * azar.entre(0.5, 1) * (1 - 0.4 * (i / cuantas));
		donde.poner(chapa, t, suena, de + ((a - de) * i) / Math.max(1, cuantas - 1));
		if (azar.uno() < 0.5) donde.poner(chapa, t + azar.entre(0.045, 0.07), suena * 0.35, de);
	}
}

/**
 * El gran mecanismo del Banco, detrás de un metro de acero: no se oye, se nota. Cada cuatro segundos caen quince pestillos a la vez,
 * que es un solo peso, y al momento se asientan, más abajo y más flojo. La puerta entera se queda sonando un poco.
 */
function latir(azar, sitio, { cada, volumen }) {
	const peso = (base, blando) => golpear(azar, [[62, 0.6, 0.6], [93, 0.8, 0.5], [139, 1, 0.4], [208, 0.75, 0.28], [317, 0.42, 0.17], [476, 0.16, 0.09], [790, 0.06, 0.05]].map(([f, v, c]) => [f * base, v, c]), { blando, varia: 0.006 });
	for (let t = 0.2; t < sitio.segundos; t += cada) {
		sitio.poner(peso(1, 2.4), t + azar.entre(-0.004, 0.004), volumen * azar.entre(0.94, 1));
		sitio.poner(peso(0.86, 3.2), t + 0.5, volumen * 0.62 * azar.entre(0.92, 1));
		// Los que llegan un suspiro tarde, uno por cada lado.
		for (const [luego, lado] of [[0.05, 0.24], [0.085, 0.76], [0.55, 0.3]]) {
			sitio.poner(golpear(azar, [[226, 1, 0.12], [371, 0.8, 0.09], [742, 0.35, 0.05], [1310, 0.12, 0.03]], { blando: 1, varia: 0.05 }), t + azar.cerca(luego, 0.1), volumen * 0.5, lado);
		}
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
	},
	/**
	 * El Mercado de Pesos y Medidas, de noche y cerrado: el viento en los toldos, que son de lona mojada y gotean, un
	 * farol, una báscula que alguien dejó sin sujetar y pasos en la otra punta. Ha dejado de llover hace un rato.
	 */
	p02: {
		nombre: 'p02_ambiente',
		subtitulo: 'viento en los toldos; una báscula que se asienta',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 34;
			const s = new Sitio(T);
			// El agua que se ha quedado en los toldos: unas gotas caen al empedrado y otras, a los charcos.
			gotera(azar, s, varias(6, () => enAgua(azar, azar.cerca(620, 0.08), azar.entre(0.06, 0.09))), 1.9, 0.11, 0.2);
			gotera(azar, s, varias(6, () => enAgua(azar, azar.cerca(480, 0.08), azar.entre(0.07, 0.1))), 2.6, 0.1, 0.78);
			gotera(azar, s, varias(5, () => enAgua(azar, azar.cerca(910, 0.08), azar.entre(0.05, 0.07))), 3.7, 0.06, 0.5);
			// Los pasos de alguien que cruza el fondo, despacio, y se va.
			const zapato = varias(6, () => golpear(azar, [[128, 1, 0.07], [247, 0.7, 0.05], [610, 0.35, 0.03]], { blando: 1.4, roce: 0.3, tono: 1300 }));
			for (let i = 0; i < 11; i++) {
				const lejos = Math.sin((Math.PI * (i + 0.7)) / 11.4);
				s.poner(zapato[i % 6], 12.3 + i * 0.68 + azar.entre(-0.03, 0.03), 0.1 * lejos, 0.72 - i * 0.045);
			}
			// La báscula: el plato va tocando su tope cada vez más flojo y más seguido, hasta que se queda quieto.
			for (const [cuando, volumen, lado] of [[5.1, 0.075, 0.7], [23.4, 0.06, 0.66], [30.2, 0.035, 0.7]]) {
				let t = cuando;
				for (let i = 0; i < 6; i++) {
					const plato = golpear(azar, modosDe(410, DISCO, 1, 0.42, { baja: 1.1, apaga: 1 }), { blando: 1.1, roce: 0.1, tono: 1500, varia: 0.012 });
					s.poner(plato, t, volumen * 0.66 ** i, lado);
					t += 0.46 * 0.8 ** i;
				}
			}
			// Una nave abierta por los lados, con techo alto.
			conEco(s, { cola: 1.4, brillo: 1900 }, 0.4);
			gotas(azar, s, varias(40, () => suelta(azar)), 46, 0.085);
			// La lona: el viento la hincha, con un fondo sordo, y los bordes sueltos aletean cuando arrecia.
			for (const lado of [0, 1]) {
				const viento = racha(azar, T, 0.7);
				const fondo = filtrar(entreFrecuencias(ruido(azar, T), 90, 420, EN_BUCLE), 'graves', 300, EN_BUCLE);
				s.lados[lado].poner(conForma(fondo, viento), 0, 0.17);
				const aletazos = varias(9, () => {
					const dura = azar.entre(0.09, 0.2);
					const forma = porPuntos([[0, 0], [dura * 0.3, 1], [dura, 0]]);
					return conForma(entreFrecuencias(ruido(azar, dura), azar.entre(180, 320), azar.entre(800, 1500)), forma);
				});
				for (let t = 0; t < T; t += azar.entre(0.08, 0.6)) {
					const fuerza = azar.uno() ** 2 * Math.max(0, viento(t) - 0.75);
					s.poner(aletazos[Math.floor(azar.entre(0, 9))], t, 0.45 * fuerza, 0.25 + lado * 0.5);
				}
			}
			// El farol zumba en la, la nota que menos estorba a la música del Mercado, y a ratos le falta corriente.
			const corriente = racha(azar, T, 0.8);
			const zumbido = Float64Array.from({ length: s.lados[0].datos.length }, (_, i) => {
				const giro = (2 * Math.PI * 110 * i) / RITMO;
				return (Math.sin(giro) + 0.5 * Math.sin(2 * giro) + 0.22 * Math.sin(3 * giro) + 0.12 * Math.sin(5 * giro)) * corriente(i / RITMO);
			});
			s.poner(zumbido, 0, 0.0035, 0.3);
			// Lo que llueve lejos, encima del puerto, y la ciudad.
			s.sumar(cortina(azar, T, 350, 3000, 0.4), 0.022);
			s.sumar(cortina(azar, T, 70, 230, 0.5), 0.07);
			return s.canales;
		}
	},
	/**
	 * La Calle de los Oficios: el escaparate de una relojería, con seis relojes que nadie ha puesto de acuerdo, así que
	 * no llevan entre todos un compás que se pueda seguir. Detrás de una pared, alguien lima un rato y alguien cose.
	 * Ninguno da la hora: una campanada en un bucle se espera, y entonces ya no se lee.
	 */
	p03: {
		nombre: 'p03_ambiente',
		subtitulo: 'relojes de pared; una lima y una máquina de coser',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// El regulador del fondo, de péndulo largo, manda. Los demás van más deprisa y más flojos cuanto más pequeños.
			reloj(azar, s, { golpes: 36, caja: [[196, 1, 0.07], [342, 0.7, 0.05], [735, 0.4, 0.026], [1480, 0.2, 0.012]], volumen: 0.14, lado: 0.42 });
			reloj(azar, s, { golpes: 44, caja: [[262, 1, 0.055], [451, 0.6, 0.04], [990, 0.4, 0.02], [1910, 0.25, 0.01]], volumen: 0.13, lado: 0.74, cojea: 0.05 });
			reloj(azar, s, { golpes: 58, caja: [[334, 1, 0.045], [602, 0.6, 0.03], [1310, 0.35, 0.014]], volumen: 0.085, lado: 0.2, cojea: -0.04 });
			reloj(azar, s, { golpes: 74, caja: [[480, 1, 0.03], [905, 0.6, 0.02], [1840, 0.35, 0.01]], volumen: 0.075, lado: 0.88, cojea: 0.03 });
			reloj(azar, s, { golpes: 98, caja: [[655, 1, 0.022], [1250, 0.6, 0.014], [2400, 0.35, 0.007]], volumen: 0.06, lado: 0.6, cojea: 0.06 });
			reloj(azar, s, { golpes: 166, caja: [[1150, 1, 0.012], [2050, 0.6, 0.008]], volumen: 0.04, lado: 0.34 });
			// Una tienda con madera por todas partes.
			conEco(s, { cola: 0.6, brillo: 2400 }, 0.42);
			// El taller de al lado y el de más allá, detrás de la pared: solo pasan los graves y un poco de roce.
			const lejos = new Lienzo(T, EN_BUCLE);
			limar(azar, lejos, 4.3, 5);
			limar(azar, lejos, 24.6, 4);
			const cose = new Lienzo(T, EN_BUCLE);
			for (const [cuando, segundos] of [[11.4, 3.4], [16.2, 2.1], [31.1, 2.8]]) coser(azar, cose, cuando, segundos);
			for (const [taller, hasta, volumen, lado] of [[lejos.datos, 1500, 0.013, 0.86], [cose.datos, 800, 0.042, 0.14]]) {
				const apagado = filtrar(filtrar(taller, 'graves', hasta, EN_BUCLE), 'graves', hasta * 1.3, EN_BUCLE);
				s.poner(apagado, 0, volumen, lado);
				s.sumar(eco(apagado, { cola: 0.9, brillo: 1200, ...EN_BUCLE }), volumen * 0.5);
			}
			// La calle, sin lluvia: algo de aire y la ciudad.
			s.sumar(cortina(azar, T, 300, 2600, 0.35), 0.02);
			s.sumar(cortina(azar, T, 70, 230, 0.5), 0.07);
			return s.canales;
		}
	},
	/**
	 * Las Cocheras del Tranvía, de noche: una nave grande de hierro y cristal. Los cables zumban, uno a cada lado, y el
	 * lucernario, que ha cogido agua, gotea en las vías. Fuera, el tranvía circular pasa por la curva dos veces, y en una
	 * toca la campana, de lejos y detrás de los portones: si se oyera bien, a la tercera vuelta ya se estaría esperando.
	 */
	p04: {
		nombre: 'p04_ambiente',
		subtitulo: 'cables que zumban; un tranvía en la curva, a lo lejos',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// Las goteras: en el raíl, en el foso y en un cubo.
			gotera(azar, s, varias(5, () => enChapa(azar, azar.cerca(1080, 0.03), 0.09)), 2.6, 0.085, 0.76);
			gotera(azar, s, varias(6, () => enAgua(azar, azar.cerca(520, 0.09), azar.entre(0.07, 0.1))), 1.9, 0.11, 0.24);
			gotera(azar, s, varias(6, () => enAgua(azar, azar.cerca(780, 0.09), azar.entre(0.05, 0.08))), 3.4, 0.08, 0.6);
			// El trole de un coche que sigue encendido, y el taller.
			const contacto = new Lienzo(T, EN_BUCLE);
			for (const [cuando, segundos, volumen] of [[3.2, 0.7, 0.5], [9.6, 0.4, 0.35], [17.1, 0.9, 0.55], [27.4, 0.5, 0.4], [33.3, 0.6, 0.35]]) {
				chisporroteo(azar, contacto, cuando, segundos, volumen);
			}
			s.poner(filtrar(contacto.datos, 'graves', 3400, EN_BUCLE), 0, 0.42, 0.3);
			// Mucho hierro y mucho cristal, y el techo muy alto.
			conEco(s, { cola: 2.1, brillo: 2100 }, 0.36);
			// Los cables, por encima de todo lo demás: son el sitio.
			s.poner(cable(azar, T, 110, 0.25, 880), 0, 0.036, 0.22);
			s.poner(cable(azar, T, 110, 0.36, 660), 0, 0.031, 0.8);
			// Lo de fuera, detrás de los portones: solo pasan los graves y un poco del gemido.
			const curva = new Lienzo(T, EN_BUCLE);
			enLaCurva(azar, curva, 11.2, 6.4);
			enLaCurva(azar, curva, 28.6, 5.2);
			const campana = new Lienzo(T, EN_BUCLE);
			const gong = latiendo([[534, 0.8, 1.6], [823, 0.8, 1.2], [1258, 0.5, 0.8], [1810, 0.2, 0.5]], 0.0031);
			for (const [cuando, volumen] of [[12.9, 1], [13.31, 0.8]]) {
				campana.poner(golpear(azar, gong, { blando: 0.9, varia: 0.004 }), cuando, volumen);
			}
			for (const [fuera, hasta, volumen, lado] of [[curva.datos, 1100, 0.034, 0.7], [campana.datos, 1300, 0.0125, 0.66]]) {
				const apagado = filtrar(filtrar(fuera, 'graves', hasta, EN_BUCLE), 'graves', hasta * 1.3, EN_BUCLE);
				s.poner(apagado, 0, volumen, lado);
				s.sumar(eco(apagado, { cola: 2.4, brillo: 1300, ...EN_BUCLE }), volumen * 0.6);
			}
			// La ciudad por el lucernario.
			s.sumar(cortina(azar, T, 300, 2600, 0.35), 0.02);
			s.sumar(cortina(azar, T, 70, 230, 0.5), 0.08);
			return s.canales;
		}
	},
	/**
	 * El Puerto, de noche y con niebla: el agua contra el muelle, a un lado y a otro y nunca a compás. Los cabos crujen
	 * cuando el barco tira, una grúa recoge su cadena y, muy lejos, suena la sirena de niebla. Suena una vez por vuelta, y
	 * no importa que se espere: las de verdad también repiten siempre el mismo aviso, cada tantos segundos.
	 */
	p05: {
		nombre: 'p05_ambiente',
		subtitulo: 'agua contra el muelle; una sirena de niebla, a lo lejos',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 35;
			const s = new Sitio(T);
			// Las olas llegan cada tres segundos y pico, pero cada una cuando quiere, y casi nunca dos seguidas por el mismo lado.
			for (let i = 0; i < 11; i++) {
				const lado = i % 2 ? azar.entre(0.6, 0.88) : azar.entre(0.12, 0.42);
				ola(azar, s, ((i + azar.entre(-0.25, 0.25)) * T) / 11, azar.entre(0.7, 1), lado);
			}
			// Lo que no para nunca: el agua que da vueltas debajo, entre los pilotes.
			const debajo = new Lienzo(T, EN_BUCLE);
			const burbujas = varias(40, () => enAgua(azar, azar.entre(240, 980), azar.entre(0.03, 0.07)));
			for (let i = 0; i < T * 26; i++) {
				debajo.poner(burbujas[Math.floor(azar.entre(0, 40))], azar.entre(0, T), 0.1 + 0.9 * azar.uno() ** 3);
			}
			const vaiven = racha(azar, T, 0.7);
			s.poner(conForma(filtrar(debajo.datos, 'graves', 1300, EN_BUCLE), vaiven), 0, 0.18, 0.5);
			// La niebla se junta en la grúa y gotea en las losas.
			gotera(azar, s, varias(5, () => enAgua(azar, azar.cerca(860, 0.08), azar.entre(0.05, 0.08))), 2.7, 0.14, 0.7);
			gotera(azar, s, varias(5, () => enChapa(azar, azar.cerca(980, 0.03), 0.07)), 4.1, 0.13, 0.28);
			// Los cabos, y el barco que se arrima.
			const tenso = new Lienzo(T, EN_BUCLE);
			for (const [cuando, segundos] of [[4.3, 1.1], [5.7, 0.7], [15.8, 1.3], [26.1, 0.9], [27.3, 1.2]]) cabo(azar, tenso, cuando, segundos);
			s.poner(filtrar(tenso.datos, 'graves', 1200, EN_BUCLE), 0, 0.013, 0.62);
			// Por debajo del muelle todo retumba un poco.
			conEco(s, { cola: 1.3, brillo: 1500 }, 0.32);
			// Lo de lejos: la niebla se come los agudos y deja mucha cola.
			const grua = new Lienzo(T, EN_BUCLE);
			cadena(azar, grua, 9.6, 14);
			cadena(azar, grua, 31.2, 9);
			const aviso = new Lienzo(T, EN_BUCLE);
			aviso.poner(sirena(3.1, 110), 19.4);
			for (const [lejos, hasta, volumen, lado] of [[grua.datos, 1700, 0.05, 0.8], [aviso.datos, 420, 0.005, 0.24]]) {
				const apagado = filtrar(filtrar(lejos, 'graves', hasta, EN_BUCLE), 'graves', hasta * 1.3, EN_BUCLE);
				s.poner(apagado, 0, volumen, lado);
				s.sumar(eco(apagado, { cola: 3.6, brillo: 1100, ...EN_BUCLE }), volumen * 0.4);
			}
			// El mar abierto, detrás del espigón.
			s.sumar(cortina(azar, T, 180, 1500, 0.5), 0.11);
			s.sumar(cortina(azar, T, 60, 200, 0.5), 0.26);
			return s.canales;
		}
	},
	/**
	 * El Archivo Municipal, para sus dos salas: el silencio de una biblioteca, que está hecho de cosas pequeñas. Alguien pasa
	 * páginas, alguien abre un cajón del fichero y en una ventanilla sellan un papel. Un reloj de pared, en la otra punta, va
	 * a segundo por golpe, y las lámparas verdes zumban en la, tan flojo que solo se nota cuando faltan.
	 */
	p06: {
		nombre: 'p06_ambiente',
		subtitulo: 'silencio de biblioteca; páginas y un reloj de pared, a lo lejos',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// Dos que leen, uno a cada lado. Ninguno lleva un paso que se pueda seguir, y están a unas mesas de aquí: el
			// papel de cerca es todo siseo, y despertaría a cualquiera.
			const papel = new Sitio(T);
			for (const [cuando, volumen, lado] of [
				[1.8, 0.2, 0.3], [6.1, 0.16, 0.74], [8.3, 0.19, 0.32], [15.2, 0.2, 0.27], [16.4, 0.14, 0.3],
				[20.9, 0.17, 0.78], [27.2, 0.2, 0.3], [31.6, 0.16, 0.72], [34.1, 0.18, 0.34]
			]) hoja(azar, papel, cuando, volumen, lado);
			s.sumar(papel.canales.map((c) => filtrar(filtrar(c, 'graves', 2100, EN_BUCLE), 'graves', 3200, EN_BUCLE)), 0.5);
			cajon(azar, s, 10.7, 9, 0.12, 0.14);
			cajon(azar, s, 29.1, 4, 0.05, 0.6);
			sello(azar, s, 18.3, 0.13, 0.82);
			sello(azar, s, 19.4, 0.11, 0.82);
			// Lo que está en la otra punta: el reloj, y alguien que cruza sobre el mármol.
			const lejos = new Sitio(T);
			reloj(azar, lejos, { golpes: 36, caja: [[242, 1, 0.07], [418, 0.7, 0.05], [905, 0.4, 0.024], [1760, 0.2, 0.012]], volumen: 0.16, lado: 0.62, cojea: 0.015 });
			const suela = varias(5, () => golpear(azar, [[156, 1, 0.05], [330, 0.6, 0.035], [790, 0.3, 0.018]], { blando: 1, roce: 0.2, tono: 1500, varia: 0.05 }));
			for (let i = 0; i < 9; i++) {
				lejos.poner(suela[i % 5], 22.6 + i * 0.61 + azar.entre(-0.025, 0.025), 0.13 * Math.sin((Math.PI * (i + 0.8)) / 9.6), 0.2 + i * 0.06);
			}
			s.sumar(lejos.canales.map((c) => filtrar(c, 'graves', 1700, EN_BUCLE)), 0.45);
			const [izquierda, derecha] = lejos.canales;
			const junto = izquierda.map((m, i) => (m + derecha[i]) / 2);
			s.sumar(eco(junto, { cola: 2.6, brillo: 1500, ...EN_BUCLE }), 0.6);
			// Techos altos, mármol y mucho papel, que se come los agudos.
			conEco(s, { cola: 1.9, brillo: 1700 }, 0.3);
			// Las lámparas: dos notas casi iguales, una a cada lado, con vueltas enteras en el bucle.
			for (const [nota, volumen, lado] of [[110, 0.0045, 0.32], [110.25, 0.0038, 0.7]]) {
				const giro = (2 * Math.PI * Math.round(nota * T)) / (T * RITMO);
				const zumba = vacio(T).map((_, i) => Math.sin(giro * i) + 0.7 * Math.sin(2 * giro * i) + 0.35 * Math.sin(4 * giro * i) + 0.12 * Math.sin(6 * giro * i));
				s.poner(zumba, 0, volumen, lado);
			}
			// El aire de una sala grande y, detrás de los ventanales, la ciudad.
			s.sumar(cortina(azar, T, 180, 1500, 0.3), 0.034);
			s.sumar(cortina(azar, T, 70, 230, 0.4), 0.07);
			return s.canales;
		}
	},
	/**
	 * La Jefatura, en el turno de noche: tres que escriben a máquina, dos en la sala y otro al otro lado del tabique, y cada uno
	 * a su paso. De lejos ya no son golpes, sino un repiqueteo, casi una lluvia. En otro despacho suena un teléfono y lo cogen,
	 * y la radio da un aviso y, al rato, alguien contesta.
	 */
	p07: {
		nombre: 'p07_ambiente',
		subtitulo: 'máquinas de escribir; un teléfono y una radio, a lo lejos',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 34;
			const s = new Sitio(T);
			// Los de la sala, a unas mesas de aquí: el papel, las carpetas y las persianas se comen lo que chasquea.
			const sala = new Sitio(T);
			escribir(azar, sala, 0.4, 11.6, { nota: 262, cada: 0.165, volumen: 0.2, lado: 0.26 });
			escribir(azar, sala, 15.2, 31.4, { nota: 262, cada: 0.165, volumen: 0.2, lado: 0.26 });
			escribir(azar, sala, 5.2, 19.8, { nota: 318, cada: 0.205, volumen: 0.17, lado: 0.76 });
			escribir(azar, sala, 24.1, 35.6, { nota: 318, cada: 0.205, volumen: 0.17, lado: 0.76 });
			s.sumar(sala.canales.map((c) => filtrar(filtrar(c, 'graves', 2300, EN_BUCLE), 'graves', 3400, EN_BUCLE)), 0.6);
			// Techo bajo, muchos muebles y papeles por todas partes: el eco se acaba enseguida.
			conEco(s, { cola: 0.75, brillo: 1600 }, 0.34);
			// Lo de detrás del tabique.
			const tabique = new Lienzo(T, EN_BUCLE);
			escribir(azar, tabique, 0, 33, { nota: 236, cada: 0.185, volumen: 0.5 });
			const llaman = new Lienzo(T, EN_BUCLE);
			telefono(azar, llaman, 12.7);
			const radio = new Lienzo(T, EN_BUCLE);
			aviso(azar, radio, 8.1, 13);
			aviso(azar, radio, 27.4, 7);
			// La radio sale por un altavoz pequeño, que no da graves y satura un poco.
			const altavoz = saturar(entreFrecuencias(radio.datos, 420, 1900, EN_BUCLE), 2.5);
			for (const [lejos, hasta, volumen, lado] of [
				[tabique.datos, 850, 0.11, 0.52], [llaman.datos, 1150, 0.042, 0.14], [altavoz, 1500, 0.016, 0.86]
			]) {
				const apagado = filtrar(filtrar(lejos, 'graves', hasta, EN_BUCLE), 'graves', hasta * 1.3, EN_BUCLE);
				s.poner(apagado, 0, volumen, lado);
				s.sumar(eco(apagado, { cola: 1.4, brillo: 1200, ...EN_BUCLE }), volumen * 0.6);
			}
			// El aire de la sala y, por las rendijas de las persianas, la ciudad.
			s.sumar(cortina(azar, T, 180, 1500, 0.3), 0.05);
			s.sumar(cortina(azar, T, 70, 230, 0.4), 0.11);
			return s.canales;
		}
	},
	/**
	 * El Casino Oriente, con la sala llena: dieciocho personas que charlan, cada una a lo suyo y todas demasiado lejos para que se
	 * entienda nada. En la mesa hay dos tiradas por vuelta, una más larga que la otra; entre tirada y tirada se recogen y se
	 * ponen fichas, y en la barra alguien deja un vaso. Las tragaperras están calladas: las monedas quieren decir otra cosa.
	 */
	p08: {
		nombre: 'p08_ambiente',
		subtitulo: 'murmullo de sala; la ruleta gira y se para',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// La mesa, a unos pasos: el paño, la alfombra y las cortinas se comen lo que chasquea.
			const mesa = new Sitio(T);
			tirada(azar, mesa, 3.2, { gira: 6.8, volumen: 0.34, lado: 0.62 });
			tirada(azar, mesa, 20.4, { gira: 8.3, volumen: 0.3, lado: 0.62 });
			for (const [cuando, cuantas, cada, volumen, lado] of [
				[0.9, 5, 0.13, 0.4, 0.72], [12.9, 11, 0.055, 0.34, 0.55], [15.6, 4, 0.16, 0.42, 0.76], [17.8, 7, 0.1, 0.36, 0.48],
				[31.8, 12, 0.055, 0.34, 0.56], [34.3, 4, 0.15, 0.4, 0.74]
			]) fichas(azar, mesa, cuando, cuantas, { cada, volumen, lado });
			s.sumar(mesa.canales.map((c) => filtrar(filtrar(c, 'graves', 2400, EN_BUCLE), 'graves', 3600, EN_BUCLE)), 0.6);
			// La barra, a la izquierda.
			for (const [cuando, volumen] of [[7.4, 0.13], [14.6, 0.1], [18.9, 0.14], [29.9, 0.11]]) vaso(azar, s, cuando, volumen, 0.14);
			conEco(s, { cola: 1, brillo: 1500 }, 0.32);
			// La gente. De lejos se pierden las consonantes y casi todas las vocales: queda la música de las frases.
			const gente = new Sitio(T);
			for (let i = 0; i < 18; i++) {
				const [voz, boca] = i % 2 ? [azar.entre(178, 226), 1.16] : [azar.entre(98, 136), 1];
				charlar(azar, gente, { voz, boca, volumen: azar.entre(0.5, 1), lado: 0.08 + (0.84 * ((i * 5) % 18)) / 17 });
			}
			const lejos = gente.canales.map((c) => filtrar(filtrar(c, 'graves', 600, EN_BUCLE), 'graves', 1100, EN_BUCLE));
			s.sumar(lejos, 0.028);
			const junto = lejos[0].map((m, i) => (m + lejos[1][i]) / 2);
			s.sumar(eco(junto, { cola: 1.7, brillo: 1300, ...EN_BUCLE }), 0.028);
			// Y los que ya ni se distinguen, en los salones de al lado.
			s.sumar(cortina(azar, T, 190, 900, 0.35), 0.035);
			s.sumar(cortina(azar, T, 70, 230, 0.4), 0.03);
			return s.canales;
		}
	},
	/**
	 * El Ayuntamiento: un vestíbulo de mármol, donde cada ruido tarda tres segundos en irse. En una vuelta pasa una historia muy
	 * pequeña: a la derecha se abre una ventanilla, zumba el turno, alguien cruza hasta ella y le sellan lo suyo por
	 * triplicado. A la izquierda sellan a su ritmo, y otro sube la escalera sin prisa. Los que esperan hablan bajo.
	 */
	p09: {
		nombre: 'p09_ambiente',
		subtitulo: 'un vestíbulo de mármol; pasos y sellos de goma',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// Lo de cerca. El mármol devuelve los chasquidos, pero las ventanillas están a unos pasos.
			const sala = new Sitio(T);
			triplicado(azar, sala, 1.2, 0.2, 0.2);
			ventanilla(azar, sala, 8.3, 0.15, 0.74);
			turno(azar, sala, 10.7, 0.16, 0.7);
			pasos(azar, sala, 12.6, 9, { cada: 0.57, volumen: 0.3, de: 0.38, a: 0.72, lejos: () => 1 });
			hoja(azar, sala, 18.6, 0.075, 0.74);
			triplicado(azar, sala, 20.1, 0.22, 0.75);
			triplicado(azar, sala, 31.7, 0.17, 0.22);
			hoja(azar, sala, 5.7, 0.07, 0.24);
			s.sumar(sala.canales.map((c) => filtrar(filtrar(c, 'graves', 2500, EN_BUCLE), 'graves', 3800, EN_BUCLE)), 0.62);
			// La escalera, al fondo: catorce peldaños, cada vez más lejos.
			const lejos = new Sitio(T);
			pasos(azar, lejos, 23.4, 14, { cada: 0.63, volumen: 0.26, de: 0.46, a: 0.34, lejos: (camino) => 1 - 0.7 * camino });
			reloj(azar, lejos, { golpes: 30, caja: [[176, 1, 0.09], [305, 0.7, 0.06], [690, 0.35, 0.03]], volumen: 0.07, lado: 0.5, cojea: 0.015 });
			s.sumar(lejos.canales.map((c) => filtrar(c, 'graves', 1500, EN_BUCLE)), 0.5);
			// El eco, que es el sitio: piedra por todas partes y una cúpula encima.
			conEco(s, { cola: 3.1, brillo: 1800 }, 0.45);
			// La cola: seis personas que hablan bajo, y la piedra, que las junta.
			const gente = new Sitio(T);
			for (let i = 0; i < 6; i++) {
				const [voz, boca] = i % 2 ? [azar.entre(178, 226), 1.16] : [azar.entre(98, 136), 1];
				charlar(azar, gente, { voz, boca, volumen: azar.entre(0.5, 1), lado: 0.15 + 0.14 * ((i * 5) % 6) });
			}
			const bajo = gente.canales.map((c) => filtrar(filtrar(c, 'graves', 520, EN_BUCLE), 'graves', 900, EN_BUCLE));
			s.sumar(bajo, 0.011);
			const junto = bajo[0].map((m, i) => (m + bajo[1][i]) / 2);
			s.sumar(eco(junto, { cola: 3.1, brillo: 1300, ...EN_BUCLE }), 0.02);
			// El aire de la cúpula y, detrás del cristal, la ciudad.
			s.sumar(cortina(azar, T, 180, 1100, 0.3), 0.024);
			s.sumar(cortina(azar, T, 70, 230, 0.4), 0.06);
			return s.canales;
		}
	},
	/**
	 * El Gran Hotel Continental: un vestíbulo con moqueta, que se come los pasos. En una vuelta llega alguien, llama una vez al
	 * timbre y le dan su llave; sube en el ascensor, que se oye irse y pararse arriba; el mozo deja una maleta, y al final gira
	 * la puerta y entra otro. En el salón, detrás de dos paredes, alguien toca el piano para sí: solo cinco notas, las que caben
	 * en cualquier acorde de la música, porque las dos cosas suenan a la vez.
	 */
	p10: {
		nombre: 'p10_ambiente',
		subtitulo: 'un piano en el salón; el ascensor de reja sube y se para',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// Lo del vestíbulo, a unos pasos: moqueta, cortinas y sillones. Nada chasquea.
			const sala = new Sitio(T);
			pisadas(azar, sala, 1.4, 5, { cada: 0.6, volumen: 0.13, de: 0.6, a: 0.34 });
			hoja(azar, sala, 6.6, 0.1, 0.24);
			llave(azar, sala, 8.4, 0.14, 0.26);
			pisadas(azar, sala, 9.4, 5, { cada: 0.62, volumen: 0.13, de: 0.32, a: 0.5 });
			pisadas(azar, sala, 22.6, 6, { cada: 0.56, volumen: 0.15, de: 0.8, a: 0.42 });
			maleta(azar, sala, 26.2, 0.13, 0.38);
			hoja(azar, sala, 28.9, 0.09, 0.22);
			giratoria(azar, sala, 30.6, 0.1, 0.86);
			s.sumar(sala.canales.map((c) => filtrar(filtrar(c, 'graves', 2300, EN_BUCLE), 'graves', 3400, EN_BUCLE)), 0.6);
			// El ascensor, al fondo, y lo que baja por su hueco. Y el timbre, en la otra punta.
			const [fondo, hueco] = [new Sitio(T), new Sitio(T)];
			ascensor(azar, fondo, hueco, 12.8, { sube: 6.6, volumen: 0.11, lado: 0.54 });
			timbre(azar, fondo, 4.9, 0.06, 0.2);
			s.sumar(fondo.canales.map((c) => filtrar(filtrar(c, 'graves', 1500, EN_BUCLE), 'graves', 2300, EN_BUCLE)), 0.62);
			s.sumar(hueco.canales.map((c) => filtrar(filtrar(c, 'graves', 620, EN_BUCLE), 'graves', 1000, EN_BUCLE)), 0.6);
			// Una sala grande, pero llena de tela: el eco se acaba pronto.
			conEco(s, { cola: 0.95, brillo: 1500 }, 0.34);
			// El piano del salón. Las paredes le quitan el ataque y dejan la nota.
			const salon = pianoLejos(azar, T, [
				[0.6, 'fa2', 3.4, 0.4], [0.9, 'la3', 3, 0.35], [1.2, 'do4', 2.8, 0.35], [2, 'la4', 0.7], [2.6, 'do5', 1.8, 0.55], [4.4, 'sol4', 0.6, 0.45], [5, 'la4', 2.4],
				[8, 're3', 3.4, 0.4], [8.3, 'fa3', 3, 0.35], [8.6, 'do4', 2.8, 0.35], [9.4, 'fa4', 0.7, 0.45], [10, 'la4', 0.7], [10.6, 're5', 1.7, 0.55], [12.4, 'do5', 0.6, 0.45], [13, 'la4', 2.6, 0.45],
				[19.8, 'sol2', 3.6, 0.38], [20.1, 're3', 3.2, 0.35], [20.4, 'la3', 3, 0.35], [21.2, 're4', 0.7, 0.45], [21.8, 'la4', 0.7], [22.4, 'sol4', 2, 0.5],
				[25.4, 'do3', 3.4, 0.4], [25.7, 'sol3', 3, 0.35], [26.6, 're4', 0.7, 0.45], [27.2, 'sol4', 0.7], [27.8, 'do5', 1.7, 0.5], [29.6, 'la4', 0.6, 0.45], [30.2, 'fa4', 3.4, 0.45], [30.4, 'fa2', 3.8, 0.36]
			]);
			const detras = filtrar(filtrar(salon, 'graves', 780, EN_BUCLE), 'graves', 1200, EN_BUCLE);
			s.poner(detras, 0, 0.065, 0.12);
			s.sumar(eco(detras, { cola: 1.9, brillo: 1300, ...EN_BUCLE }), 0.06);
			// Cinco personas en los sillones, que hablan bajo, y el aire.
			const gente = new Sitio(T);
			for (let i = 0; i < 5; i++) {
				const [voz, boca] = i % 2 ? [azar.entre(178, 226), 1.16] : [azar.entre(98, 136), 1];
				charlar(azar, gente, { voz, boca, volumen: azar.entre(0.5, 1), lado: 0.2 + 0.15 * ((i * 2) % 5) });
			}
			s.sumar(gente.canales.map((c) => filtrar(filtrar(c, 'graves', 560, EN_BUCLE), 'graves', 950, EN_BUCLE)), 0.018);
			s.sumar(cortina(azar, T, 180, 1000, 0.3), 0.03);
			s.sumar(cortina(azar, T, 70, 230, 0.4), 0.06);
			return s.canales;
		}
	},
	/**
	 * Correos y Telégrafos: una sala que no para. Dos clasificadoras traquetean, cada una a su paso; llega un cartucho por el
	 * tubo y cae en su bandeja, y otro sale. El telégrafo dice, en morse de verdad, a catorce palabras por minuto:
	 *
	 *   .... . .-. .-. ..- -- -... .-. .        HERRUMBRE, el nombre de la ciudad
	 *   .-.                                     R, «recibido», que contestan desde más lejos
	 *
	 * Pita en la, que cabe en casi cualquier acorde de la música: suenan a la vez. Quien no sepa morse no se pierde nada.
	 */
	p11: {
		nombre: 'p11_ambiente',
		subtitulo: 'clasificadoras que traquetean; un telégrafo, a lo lejos',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// Lo de la sala, a unos pasos: las máquinas, los tubos y quien trabaja entre ellos.
			const sala = new Sitio(T);
			clasificadora(azar, sala, { vueltas: 101, nota: 148, volumen: 0.1, lado: 0.2 });
			clasificadora(azar, sala, { vueltas: 77, nota: 121, volumen: 0.085, lado: 0.82 });
			porElTubo(azar, sala, 15.4, { viaja: 2.9, volumen: 0.15, de: 0.9, a: 0.36 });
			porElTubo(azar, sala, 27.2, { viaja: 2.2, volumen: 0.1, de: 0.4, a: 0.05, llega: false });
			hoja(azar, sala, 19.9, 0.1, 0.38);
			pisadas(azar, sala, 20.8, 5, { cada: 0.58, volumen: 0.15, de: 0.4, a: 0.66 });
			saca(azar, sala, 24, 0.17, 0.68);
			pisadas(azar, sala, 30.6, 6, { cada: 0.55, volumen: 0.13, de: 0.7, a: 0.34 });
			s.sumar(sala.canales.map((c) => filtrar(filtrar(c, 'graves', 2100, EN_BUCLE), 'graves', 3200, EN_BUCLE)), 0.6);
			// Azulejo hasta arriba y techo de cristal: la sala devuelve bastante, pero está llena de papel.
			conEco(s, { cola: 1.25, brillo: 1500 }, 0.32);
			// El telégrafo, por los auriculares que alguien ha dejado en la mesa. Y quien contesta, a muchos kilómetros.
			const linea = new Sitio(T);
			const acaba = transmitir(azar, linea, 4.6, 'HERRUMBRE', { punto: 0.086, nota: 'la4', volumen: 1, lado: 0.6 });
			transmitir(azar, linea, acaba + 0.9, 'R', { punto: 0.1, nota: 'la4', volumen: 0.45, lado: 0.54 });
			s.sumar(linea.canales.map((c) => entreFrecuencias(c, 260, 1300, EN_BUCLE)), 0.011);
			const [izquierda, derecha] = linea.canales;
			s.sumar(eco(izquierda.map((m, i) => (m + derecha[i]) / 2), { cola: 1.1, brillo: 1200, ...EN_BUCLE }), 0.004);
			// El motor de las cintas, en la, y el aire que sopla en los tubos.
			const giro = (2 * Math.PI * Math.round(110 * T)) / (T * RITMO);
			const empuja = racha(azar, T, 0.4);
			const motor = vacio(T).map((_, i) => empuja(i / RITMO) * (Math.sin(giro * i) + 0.6 * Math.sin(2 * giro * i) + 0.25 * Math.sin(3 * giro * i) + 0.1 * Math.sin(5 * giro * i)));
			s.poner(motor, 0, 0.0045, 0.5);
			s.sumar(cortina(azar, T, 240, 1300, 0.35), 0.03);
			s.sumar(cortina(azar, T, 70, 230, 0.4), 0.07);
			return s.canales;
		}
	},
	/**
	 * El Barrio de los Gremios: un patio con la fragua encendida. Alguien le da al fuelle sin prisa, a cuatro segundos y medio la
	 * vuelta, y el fuego respira con él. Cuando el hierro está a punto lo deja, y se oyen unos martillazos, tres y, más tarde,
	 * dos; mientras, el fuego baja solo. Las brasas crepitan todo el rato, pero hay que buscarlas.
	 */
	p12: {
		nombre: 'p12_ambiente',
		subtitulo: 'el fuego respira con el fuelle; un yunque, a lo lejos',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// Ocho vueltas caben justas. En la cuarta y en la octava no hay fuelle: quien le daba está en el yunque.
			const [cada, levanta] = [T / 8, 1.5];
			const vueltas = [0, 1, 2, 4, 5, 6].map((i) => ({ cuando: i * cada + azar.entre(-0.12, 0.12), sopla: azar.entre(2.4, 2.8), cuanto: azar.entre(0.85, 1) }));
			// Lo vivo que está el fuego: sube con cada soplido, tarda en bajar y nunca se apaga.
			const aviva = (t) =>
				vueltas.reduce((suma, { cuando, sopla, cuanto }) => {
					const desde = (((t - cuando - levanta) % T) + T) % T;
					return suma + 0.6 * cuanto * porPuntos([[0, 0], [sopla * 0.45, 1], [sopla, 0.65], [sopla + 5, 0]])(desde);
				}, 0.55);
			const taller = new Sitio(T);
			for (const { cuando, sopla, cuanto } of vueltas) soplido(azar, taller, cuando, { levanta, sopla, volumen: 0.56 * cuanto, lado: 0.36 });
			crepitar(azar, taller, { porSegundo: 7, volumen: 0.15, aviva });
			s.sumar(taller.canales.map((c) => filtrar(filtrar(c, 'graves', 2300, EN_BUCLE), 'graves', 3400, EN_BUCLE)), 0.6);
			// El yunque está al otro lado del patio.
			const herrero = new Sitio(T);
			martillazos(azar, herrero, 3 * cada + 0.9, [0.9, 1, 0.8], { volumen: 0.2, lado: 0.7 });
			martillazos(azar, herrero, 7 * cada + 1.7, [0.9, 0.75], { volumen: 0.2, lado: 0.7 });
			s.sumar(herrero.canales.map((c) => filtrar(filtrar(c, 'graves', 1800, EN_BUCLE), 'graves', 2700, EN_BUCLE)), 0.62);
			// Un patio: paredes de ladrillo cerca y el cielo encima, por donde se va la mitad.
			conEco(s, { cola: 1.05, brillo: 1500 }, 0.34);
			s.sumar(lumbre(azar, T, aviva), 0.17);
			// El aire y, por encima de los tejados, la ciudad.
			s.sumar(cortina(azar, T, 180, 1100, 0.3), 0.024);
			s.sumar(cortina(azar, T, 70, 230, 0.4), 0.06);
			return s.canales;
		}
	},
	/**
	 * La Torre del Reloj, por dentro: un solo reloj, y es el más grande y el más lento de la ciudad. Da un golpe cada dos segundos,
	 * dieciocho por vuelta, justo lo que dura medio compás de la música: suenan a la vez, y así no se cruzan nunca. En las vigas
	 * hay palomas; dos se contestan y una se muda. Una vez por vuelta, a lo lejos, otra campana da un cuarto.
	 */
	p13: {
		nombre: 'p13_ambiente',
		subtitulo: 'engranajes enormes y un tictac muy grave; palomas en las vigas',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// La máquina, a unos pasos. Es hierro engrasado: pesa, pero no chasquea.
			const reloj = new Sitio(T);
			maquinaria(azar, reloj, { golpes: 18, volumen: 0.42 });
			// La cuerda de la pesa cede un poco cada vez que baja.
			const cuerda = new Lienzo(T, EN_BUCLE);
			cabo(azar, cuerda, 20.6, 1.7);
			reloj.poner(cuerda.datos, 0, 0.035, 0.72);
			s.sumar(reloj.canales.map((c) => filtrar(filtrar(c, 'graves', 1700, EN_BUCLE), 'graves', 2600, EN_BUCLE)), 0.62);
			// Las palomas, arriba.
			const vigas = new Sitio(T);
			arrullo(azar, vigas, 5.2, { nota: 415, volumen: 0.046, lado: 0.2 });
			arrullo(azar, vigas, 7, { nota: 409, volumen: 0.04, lado: 0.2 });
			arrullo(azar, vigas, 9.4, { nota: 372, volumen: 0.038, lado: 0.78 });
			aleteo(azar, vigas, 15.1, { palmadas: 13, volumen: 0.3, de: 0.24, a: 0.66 });
			arrullo(azar, vigas, 29.3, { nota: 366, volumen: 0.042, lado: 0.74 });
			arrullo(azar, vigas, 31.2, { nota: 372, volumen: 0.036, lado: 0.74 });
			s.sumar(vigas.canales.map((c) => filtrar(filtrar(c, 'graves', 1300, EN_BUCLE), 'graves', 2000, EN_BUCLE)), 0.7);
			// Piedra por los cuatro lados y mucho hueco hacia arriba y hacia abajo.
			conEco(s, { cola: 2.4, brillo: 1500 }, 0.42);
			// La otra campana, al otro lado del cristal y de media ciudad.
			const fuera = new Lienzo(T, EN_BUCLE);
			campanada(azar, fuera, 23.2, 1);
			const lejos = filtrar(filtrar(fuera.datos, 'graves', 520, EN_BUCLE), 'graves', 800, EN_BUCLE);
			s.poner(lejos, 0, 0.042, 0.8);
			s.sumar(eco(lejos, { cola: 4, brillo: 1000, ...EN_BUCLE }), 0.042);
			// El viento, que se cuela por la escalera, y la plaza.
			s.sumar(cortina(azar, T, 160, 900, 0.4), 0.036);
			s.sumar(cortina(azar, T, 60, 200, 0.5), 0.05);
			return s.canales;
		}
	},
	/**
	 * La Maqueta: un almacén vacío. Ha dejado de llover, pero el tejado no se ha enterado: gotea en un cubo, y más lejos en el cemento
	 * y en una chapa. Ninguna gota lleva compás, y entre una y otra pasa de uno a tres segundos: no es un reloj. El almacén es tan
	 * grande que cada una se oye dos veces, la gota y lo que contestan las paredes. De vez en cuando alguien marca algo en el suelo con
	 * tiza, y una vez por vuelta se queja una viga.
	 */
	p14: {
		nombre: 'p14_ambiente',
		subtitulo: 'un almacén vacío; goteras en un cubo y una tiza en el suelo',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			// El cubo. Siempre la misma agua, pero cada gota es de su padre y de su madre.
			const cubo = varias(7, () => enElCubo(azar, azar.cerca(590, 0.1)));
			for (let t = 0.8, i = 0; t < T - 0.7; t += azar.entre(0.95, 2.9), i++) s.poner(cubo[i % 7], t, 0.16 * azar.entre(0.55, 1), 0.36);
			// Las otras dos: una da en el suelo mojado, y otra, muy de tarde en tarde, en una chapa.
			const suelo = varias(6, () => enAgua(azar, azar.cerca(980, 0.14), azar.entre(0.03, 0.05)));
			for (let t = 1.7, i = 0; t < T - 0.7; t += azar.entre(1.3, 3.9), i++) s.poner(suelo[i % 6], t, 0.07 * azar.entre(0.4, 1), 0.78);
			for (const [t, volumen] of [[6.3, 0.05], [14.9, 0.04], [19.7, 0.05], [33.1, 0.045]]) s.poner(enChapa(azar, azar.cerca(740, 0.03), 0.12), t, volumen, 0.88);
			// La tiza: una equis, una flecha y, casi al final, un tachón.
			const tiza = new Sitio(T);
			rayar(azar, tiza, 9.3, [0.42, 0.38], 0.5, 0.62);
			rayar(azar, tiza, 21.4, [0.95, 0.26, 0.24], 0.45, 0.68);
			rayar(azar, tiza, 30.4, [0.36], 0.4, 0.58);
			s.sumar(tiza.canales.map((c) => filtrar(filtrar(c, 'graves', 2300, EN_BUCLE), 'graves', 3400, EN_BUCLE)), 0.12);
			const madera = new Sitio(T);
			crujido(azar, madera, 16.6, 1.3, 0.01, 0.2);
			crujido(azar, madera, 26.3, 0.8, 0.007, 0.24);
			s.sumar(madera.canales.map((c) => filtrar(c, 'graves', 900, EN_BUCLE)), 0.6);
			// Una nave vacía: mucha cola, y oscura, que las paredes son de chapa pero hay cajones por todas partes.
			conEco(s, { cola: 2.9, brillo: 1500 }, 0.55);
			// El aire, que entra por las rendijas y no para, y la calle, que está lejos.
			s.sumar(cortina(azar, T, 170, 1000, 0.35), 0.085);
			s.sumar(cortina(azar, T, 60, 210, 0.4), 0.17);
			return s.canales;
		}
	},
	/**
	 * La Conservera: dos cintas en marcha, la de las latas, que pasa por delante, y la que baja del techo, al fondo. Es un traqueteo
	 * suave que no para ni lleva compás: a los dos minutos ya no se oye, y se echa de menos si se corta. Encima, sin que se repita la
	 * distancia, la caldera suelta vapor tres veces y las latas se dan unas con otras. El motor gira en re, que es la nota de la música.
	 */
	p15: {
		nombre: 'p15_ambiente',
		subtitulo: 'cintas transportadoras; un escape de vapor y latas que chocan',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			const nave = new Sitio(T);
			rodar(azar, nave, { rodillos: 15, vueltas: 58, nota: 205, volumen: 0.095, de: 0.24, a: 0.76 });
			rodar(azar, nave, { rodillos: 9, vueltas: 74, nota: 290, volumen: 0.04, de: 0.95, a: 0.6 });
			for (const [cuando, cuantas, volumen, de, a] of [[3.4, 3, 0.15, 0.6, 0.72], [9.1, 2, 0.11, 0.34, 0.3], [13.7, 4, 0.14, 0.68, 0.78], [20.2, 2, 0.1, 0.44, 0.5], [24.9, 3, 0.15, 0.74, 0.64], [33.6, 2, 0.11, 0.3, 0.36]]) {
				latas(azar, nave, cuando, cuantas, { volumen, de, a });
			}
			vapor(azar, nave, 6.2, { sopla: 2.1, volumen: 0.16, lado: 0.14 });
			vapor(azar, nave, 17.5, { sopla: 1.5, volumen: 0.12, lado: 0.18 });
			vapor(azar, nave, 28.3, { sopla: 2.5, volumen: 0.145, lado: 0.12 });
			s.sumar(nave.canales.map((c) => filtrar(filtrar(c, 'graves', 1700, EN_BUCLE), 'graves', 2500, EN_BUCLE)), 0.62);
			// Azulejo, cemento mojado y un techo de chapa muy alto, pero con el portón abierto.
			conEco(s, { cola: 1.6, brillo: 1600 }, 0.34);
			// El motor de las cintas, en re, con vueltas enteras.
			const giro = (2 * Math.PI * Math.round(hercios('re2') * T)) / (T * RITMO);
			const empuja = racha(azar, T, 0.3);
			const motor = vacio(T).map((_, i) => empuja(i / RITMO) * (Math.sin(giro * i) + 0.7 * Math.sin(2 * giro * i) + 0.22 * Math.sin(3 * giro * i) + 0.12 * Math.sin(4 * giro * i)));
			s.poner(motor, 0, 0.0055, 0.5);
			// El aire de la nave y, por el portón, el muelle.
			s.sumar(cortina(azar, T, 180, 1100, 0.3), 0.022);
			s.sumar(cortina(azar, T, 60, 220, 0.5), 0.06);
			return s.canales;
		}
	},
	/**
	 * El Banco Central, de madrugada: no hay nadie, y aun así algo respira. La ventilación no para, y debajo va un zumbido en re con su
	 * quinta que casi no se mueve: es silencio, pero aprieta. Cada cuatro segundos late el gran mecanismo de la cámara; son dos
	 * compases de la música, así que caen juntos. Solo pasan dos cosas más: una chapa del conducto se acomoda, y alguien cruza el
	 * mármol muy lejos.
	 */
	banco: {
		nombre: 'banco_ambiente',
		subtitulo: 'silencio y ventilación; el latido de un gran mecanismo',
		opus: '40k',
		aac: '64k',
		hacer(azar) {
			const T = 36;
			const s = new Sitio(T);
			const puerta = new Sitio(T);
			latir(azar, puerta, { cada: 4, volumen: 0.2 });
			s.sumar(puerta.canales.map((c) => filtrar(filtrar(c, 'graves', 1100, EN_BUCLE), 'graves', 1900, EN_BUCLE)), 0.7);
			const lejos = new Sitio(T);
			for (const [cuando, volumen] of [[10.6, 0.05], [10.83, 0.03], [26.9, 0.04]]) {
				lejos.poner(golpear(azar, [[268, 0.7, 0.16], [431, 1, 0.13], [905, 0.5, 0.07], [1530, 0.2, 0.04]], { blando: 1.1, varia: 0.05 }), cuando, volumen, 0.8);
			}
			const suela = varias(4, () => golpear(azar, [[190, 0.6, 0.06], [420, 1, 0.05], [980, 0.6, 0.03]], { blando: 0.9, varia: 0.07 }));
			for (let i = 0; i < 7; i++) lejos.poner(suela[i % 4], 17.4 + i * 0.62 + azar.entre(-0.02, 0.02), 0.05 * Math.sin((Math.PI * (i + 0.7)) / 7.4), 0.2 + i * 0.06);
			s.sumar(lejos.canales.map((c) => filtrar(c, 'graves', 1500, EN_BUCLE)), 0.6);
			// Mármol y techos de tres pisos, y todo cerrado: lo que entra en ese eco tarda en salir.
			conEco(s, { cola: 3.2, brillo: 1100 }, 0.5);
			// El aire a presión: re y la, y cada una, dos notas tan juntas que tardan en separarse. Todas con vueltas enteras.
			const aprieta = racha(azar, T, 0.35);
			const giros = [['re2', 1], ['re2', 0.8, 3], ['la2', 0.5], ['la2', 0.4, -4], ['re3', 0.3, 5], ['la3', 0.1, 7]].map(([nota, cuanto, vueltas = 0]) =>
				[(2 * Math.PI * (Math.round(hercios(nota) * T) + vueltas)) / (T * RITMO), cuanto]);
			s.poner(vacio(T).map((_, i) => aprieta(i / RITMO) * giros.reduce((suma, [giro, cuanto]) => suma + cuanto * Math.sin(giro * i), 0)), 0, 0.013, 0.5);
			// Y la ventilación: el soplo de la rejilla y el conducto, que lo ahueca. Sube justo cuando el mecanismo calla: por eso respira.
			const respira = (t) => 1 - 0.4 * Math.cos((2 * Math.PI * (t - 0.8)) / 4);
			for (const [desde, hasta, cuanto, volumen] of [[150, 560, 0.25, 0.15], [70, 210, 0.35, 0.24]]) {
				s.sumar(cortina(azar, T, desde, hasta, cuanto).map((c) => conForma(c, respira)), volumen);
			}
			return s.canales;
		}
	}
};
