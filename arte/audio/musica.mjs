// La música (plan 5.13.4): diecinueve piezas, escritas aquí nota a nota, y el remate que suena al abrir una caja. Las de las paradas
// van enteras y, además, separadas en tres capas.
//
// Todas salen del mismo motivo, el de «El golpe del siglo»: re, la, mi, fa. Son los cuatro números de una combinación,
// así que va a un lado, vuelve, y se queda en el último: tic, tic, tic y clac. Encaja en casi cualquier acorde de re
// menor y de fa mayor, y por eso cada lugar puede vestirlo a su manera. En esa misma tonalidad están la luz de la caja
// abierta y las trompetas de las insignias (`efectos.mjs`), que suenan encima sin desafinar.
//
// Quien las oye está leyendo código. Por eso son lentas, dejan huecos, no suben de golpe y no tienen un final: el último
// compás pide el primero.
import {
	bandoneon,
	barrido,
	bombo,
	bufido,
	caja,
	carillon,
	casco,
	celesta,
	clarinete,
	contrabajo,
	enMorse,
	espanola,
	flauta,
	fuelle,
	guitarra,
	hembra,
	hercios,
	junta,
	lata,
	lima,
	macho,
	manipulador,
	maracas,
	marimba,
	martillo,
	maza,
	organillo,
	PERCUSION,
	piano,
	rodillo,
	saxo,
	tac,
	tacDeTorre,
	tic,
	ticDeTorre,
	toque,
	trombon,
	trompeta,
	tuba,
	vibrafono,
	vibrafonoConArco,
	viola,
	violin,
	violines,
	violonchelo,
	violonchelos,
	yunque
} from './instrumentos.mjs';
import { sonoridad } from './medidas.mjs';
import { acercar, db, eco, EN_BUCLE, filtrar, Lienzo, Sitio } from './sintesis.mjs';

// --- Cómo se escriben ---------------------------------------------------------------------------------------------

/**
 * Lee lo que toca un instrumento. Los compases van entre barras, y cada cosa dentro es `nota:pulsos`:
 *
 *   re4:1.5    una nota            fa3+la3:2    varias a la vez    -:1    silencio
 *   re4:1*0.6  esa, más floja      %            lo mismo que en el compás de antes
 *
 * Si las cuentas de un compás no salen, lo dice: es la errata más fácil de cometer y la más difícil de oír.
 */
export function leer(texto, { pulsos, compases }) {
	const escritos = texto.trim().split('|').map((c) => c.trim());
	if (escritos.length !== compases) throw new Error(`hay ${escritos.length} compases, y son ${compases}`);
	const notas = [];
	let deAntes = '';
	escritos.forEach((escrito, compas) => {
		if (escrito !== '%') deAntes = escrito;
		let pulso = 0;
		for (const cosa of deAntes.split(/\s+/)) {
			const partes = /^([^:]+):([\d.]+)(?:\*([\d.]+))?$/.exec(cosa);
			if (!partes) throw new Error(`compás ${compas + 1}: no entiendo «${cosa}»`);
			const [, que, dura, fuerza = 1] = partes;
			if (que !== '-') {
				for (const [orden, nota] of que.split('+').entries()) {
					notas.push({ nota, orden, compas, pulso, dura: Number(dura), fuerza: Number(fuerza) });
				}
			}
			pulso += Number(dura);
		}
		if (Math.abs(pulso - pulsos) > 1e-9) throw new Error(`el compás ${compas + 1} tiene ${pulso} pulsos: ${deAntes}`);
	});
	return notas;
}

/** Un acorde tocado nota a nota, a medio pulso si no se dice otra cosa: cada cifra es una de sus notas, y un punto deja sonar la de antes. */
function arpegio(acorde, dibujo, cada = 0.5) {
	const notas = acorde.split(' ');
	return dibujo.match(/\d\.*/g).map((trozo) => `${notas[trozo[0]]}:${trozo.length * cada}`).join(' ');
}

const juntos = (...compases) => compases.join(' | ');
const veces = (cuantas, compas) => Array(cuantas).fill(compas).join(' | ');

// --- Cómo se tocan ------------------------------------------------------------------------------------------------

/** Lo que dura una pieza, en segundos. */
export const cuantoDura = ({ ppm, pulsos, compases }) => (60 / ppm) * pulsos * compases;

/** El eco se queda a estos decibelios de lo que suena. */
const ECO = -13;
/** Los pasajes fuertes y los flojos se acercan a la mitad de lo que los separa. */
const CONTENIDA = 0.5;

/**
 * Cuándo empieza y cuánto dura cada nota de una voz, en segundos. Las corcheas de atrás llegan tarde si la pieza lleva
 * balanceo (`swing`): 0.5 es a compás y 0.67, de jazz del todo.
 */
export function enSegundos({ que, pedal, ligado = 1 }, { ritmo, balanceo = 0.5 }) {
	const pulso = 60 / ritmo.ppm;
	const sitio = (p) => Math.floor(p) + (p % 1 === 0.5 ? balanceo : p % 1);
	return leer(que, ritmo).map((n) => {
		const empieza = sitio(n.pulso);
		const acaba = pedal ? ritmo.pulsos : sitio(n.pulso + n.dura);
		return { ...n, cuando: (n.compas * ritmo.pulsos + empieza) * pulso, segundos: (acaba - empieza) * pulso * ligado };
	});
}

/** Toca una voz ella sola y la deja a su volumen, medido: aquí no hay quien ajuste la mezcla de oído. */
function tocar(azar, voz, pieza, segundos) {
	const { instrumento, lado = 0.5, abre = 0, nivel, torpe = 0.008 } = voz;
	const sinNota = esPercusion(voz);
	const sitio = new Sitio(segundos);
	for (const n of enSegundos(voz, pieza)) {
		const f = sinNota ? 0 : hercios(n.nota);
		// El primer pulso pesa un poco más, y nadie toca dos veces igual ni clavado al compás.
		const pesa = (n.pulso === 0 ? 1 : n.pulso % 1 === 0 ? 0.93 : 0.84) * azar.cerca(1, 0.06);
		const cuando = n.cuando + azar.entre(-torpe, torpe) + n.orden * 0.014;
		const donde = lado + (sinNota ? 0 : abre * Math.log2(f / 262));
		const sonido = instrumento(azar, f, n.segundos, 0.75 * n.fuerza * pesa);
		sitio.poner(sonido, cuando, pesa * n.fuerza, Math.min(0.85, Math.max(0.15, donde)));
	}
	const volumen = db(nivel - sonoridad(sitio.canales));
	return sitio.canales.map((c) => c.map((m) => m * volumen));
}

const esPercusion = ({ instrumento }) => PERCUSION.includes(instrumento);

/**
 * Las parejas de notas que suenan a la vez más de un cuarto de segundo a un semitono, o a un semitono y una octava: es lo
 * que más chirría, y en estas piezas solo puede ser una errata.
 */
export function choques(pieza) {
	const notas = pieza.voces.filter((v) => !esPercusion(v)).flatMap((v) => enSegundos(v, pieza));
	const altura = ({ nota }) => Math.round(12 * Math.log2(hercios(nota)));
	const juntas = (a, b) => Math.min(a.cuando + a.segundos, b.cuando + b.segundos) - Math.max(a.cuando, b.cuando);
	return notas.flatMap((a, i) =>
		notas
			.slice(i + 1)
			.filter((b) => [1, 13].includes(Math.abs(altura(a) - altura(b))) && juntas(a, b) > 0.25)
			.map((b) => `compás ${a.compas + 1}, ${a.nota} con ${b.nota}`)
	);
}

/** Las tres partes en las que se separa una pieza, en el orden en que entran (5.13.4). */
export const CAPAS = ['base', 'armonia', 'melodia'];

/**
 * La pieza entera, con sus notas del final sonando todavía al principio: así el bucle no tiene costura. Y, aparte, cada una de sus
 * capas, con el eco que le toca: sumadas dan la misma pieza.
 */
export function componer(azar, pieza) {
	const segundos = cuantoDura(pieza.ritmo);
	const parte = () => ({ mezcla: new Sitio(segundos), alEco: new Lienzo(segundos, EN_BUCLE) });
	const todo = parte();
	const capas = Object.fromEntries(CAPAS.filter((c) => pieza.voces.some((v) => (v.capa ?? 'base') === c)).map((c) => [c, parte()]));
	for (const voz of pieza.voces) {
		const canales = tocar(azar, voz, pieza, segundos);
		for (const { mezcla, alEco } of [todo, capas[voz.capa ?? 'base']]) {
			mezcla.sumar(canales, 1);
			for (const c of canales) alEco.poner(c, 0, (voz.eco ?? 1) / 2);
		}
	}
	// Al eco no le llegan los graves, que lo embarran todo.
	const salaDe = ({ alEco }) => eco(filtrar(alEco.datos, 'agudos', 170, EN_BUCLE), { ...pieza.sala, ...EN_BUCLE });
	const sala = salaDe(todo);
	const cuanta = db(ECO + sonoridad(todo.mezcla.canales) - sonoridad(sala));
	todo.mezcla.sumar(sala, cuanta);
	for (const capa of Object.values(capas)) capa.mezcla.sumar(salaDe(capa), cuanta);
	// Por debajo de 38 hercios no hay música, solo trabajo para el altavoz.
	const limpios = ({ mezcla }) => mezcla.canales.map((c) => filtrar(c, 'agudos', 38, EN_BUCLE));
	const pista = limpios(todo);
	const { contenida = CONTENIDA } = pieza;
	return {
		pista: acercar(pista, contenida),
		capas: Object.fromEntries(Object.entries(capas).map(([capa, suya]) => [capa, acercar(limpios(suya), contenida, pista)]))
	};
}

// --- Las piezas ---------------------------------------------------------------------------------------------------

/** Los acordes de las Cocheras, uno por compás. De uno al siguiente, cada nota se mueve lo menos posible. */
const RUEDA = ['fa3+la3+re4', 'fa3+sib3+re4', 'mi3+sib3+re4', 'mi3+la3+do4', 're3+la3+do4', 're3+sol3+sib3', 'do#3+sol3+sib3', 're3+fa3+la3'];

/** El dibujo del bajo de la Jefatura, cinco pulsos: siempre los mismos huecos, y cada vez se rellenan con otras notas. */
const formulario = (notas, cuanto = 1) => {
	const [a, b, c, d, e] = notas.split(' ');
	return `${a}:1*${cuanto} ${b}:1*${cuanto * 0.9} ${c}:1.5*${cuanto} ${d}:1*${cuanto * 0.9} ${e}:.5*${cuanto * 0.6}`;
};

/** Y lo que contesta la caja: las corcheas que ese bajo deja libres. */
const CONTESTA = '-:.5 x:.5*0.6 -:.5 x:.5*0.7 -:.5 x:.5*0.55 x:.5 -:.5 x:.5*0.75 -:.5';

/** Los acordes del bolero del Casino, uno por compás: los de la frase que da la vuelta. */
const VUELTA = ['re3 fa3 la3 re4', 'do3 fa3 la3 re4', 'sib2 fa3 sol3 re4', 'sib2 re3 sol3 sib3', 'do3 mi3 sol3 sib3', 'la2 fa3 la3 do4', 'sib2 fa3 la3 re4', 'la2 mi3 sol3 do#4'];
/** Lo que hace la mano con cada uno: el bajo, que se queda, y las demás, que suben y bajan. */
const rasgueo = (acordes, dibujo = '0.123121') => juntos(...acordes.map((a) => arpegio(a, dibujo)));

/** La marcha del Ayuntamiento. El «chin» del segundo pulso y el del cuarto: dos acordes cortos por compás, y `-` es ninguno. */
const chines = (compases) =>
	juntos(...compases.map((c) => {
		const [segundo, cuarto = segundo] = c.split(' ');
		return `-:1 ${segundo}:.5 -:1.5 ${cuarto}:.5*0.85 -:.5`;
	}));
/** El discurso, desde esa octava: siete compases. El octavo es distinto cada vez. */
const discurso = (o, cuanto = 1) => {
	const [f, g] = [cuanto, cuanto * 0.8];
	return `
	fa${o}:1*${f} fa${o}:.75*${g} sol${o}:.25*${g} la${o}:1.5*${f} -:.5 | sol${o}:1*${f} mi${o}:.75*${g} sol${o}:.25*${g} fa${o}:1.5*${f} -:.5 |
	re${o}:1*${f} fa${o}:.75*${g} sib${o}:.25*${g} re${o + 1}:1.5*${f} do${o + 1}:.5*${g} | sib${o}:.75*${f} la${o}:.25*${g} sol${o}:1*${f} do${o}:1.5*${f} -:.5 |
	fa${o}:1*${f} fa${o}:.75*${g} sol${o}:.25*${g} la${o}:1.5*${f} -:.5 | do${o + 1}:1*${f} sib${o}:.75*${g} sol${o}:.25*${g} la${o}:1.5*${f} -:.5 |
	sib${o}:1*${f} re${o + 1}:.75*${f} do${o + 1}:.25*${g} sib${o}:1*${f} sol${o}:1*${g}`;
};
/** Los acordes de esos siete compases. */
const DE_ACOMPANNAR = ['fa3+la3+re4', 'sol3+sib3+do4 fa3+la3+do4', 'fa3+sib3+re4', 'mi3+sib3+do4', 'fa3+la3+re4', 'sol3+sib3+do4 fa3+la3+do4', 'fa3+sib3+re4 mi3+sib3+do4'];
/** El paso de la caja, y el del bombo, que en el cuarto compás entra tarde: siempre hay uno que pierde el paso. */
const PASO = 'x:1 x:.5*0.45 x:.5*0.6 x:1*0.85 x:.25*0.4 x:.25*0.5 x:.5*0.65';
const BOMBO = juntos(veces(3, 'x:2 x:2*0.7'), 'x:2 -:.5 x:1.5*0.7', veces(3, 'x:2 x:2*0.7'));

/** La mano izquierda del Gran Hotel: cada acorde, dos toques cortos, y nunca donde se esperan. Cada letra es un compás distinto. */
const TOQUES = { a: 'A:1*0.9 -:.5 A:1*0.7 -:1.5', b: '-:1.5 A:.5*0.8 -:1.5 A:.5*0.7', c: '-:.5 A:1*0.8 -:2.5', d: 'A:2*0.7 -:2' };
const deSalon = (dibujo, acordes) =>
	juntos(...acordes.split(' ').map((acorde, i) => TOQUES[dibujo[i]].replaceAll('A', acorde)));
/** Las cuatro notas del motivo, desde el bajo de cada acorde: el estante lleno, que va de un sitio a otro. */
const ESTANTE = 're2 la2 mi2 fa2 | sol2 re3 la2 si2 | do2 sol2 re2 mi2 | fa2 do3 sol2 la2 | sib1 fa2 do2 re2';

/** Lo que no para en La Maqueta: diez corcheas por compás, de cinco en cinco, que suben y bajan por las tres notas de cada acorde. */
const quintillos = (acordes) => juntos(...acordes.map((a) => arpegio(a, '0121201212', 1)));

/**
 * La cinta de La Conservera: doce corcheas por compás que no paran, y el paso de la máquina, tres, tres, dos, dos y dos, que solo se
 * nota en cuáles pesan más. `dibujo` dice qué nota del acorde va en cada una; donde pone `-`, alguien ha retirado la lata.
 */
const enMarcha = (acordes, dibujo = '012012021202') =>
	juntos(...acordes.map((acorde) => {
		const notas = acorde.split(' ');
		return [...dibujo].map((d, i) => (d === '-' ? '-:.5' : `${notas[d]}:.5${[0, 3, 6, 8, 10].includes(i) ? '' : '*0.6'}`)).join(' ');
	}));
/**
 * Lata a lata: cada nota del motivo ocupa tres corcheas, una por estación. La primera la pone en la cinta, la segunda la transforma
 * y la tercera la recoge, y hasta que no ha pasado por las tres no entra la siguiente. `estacion` es 0, 1 o 2.
 */
const porEstaciones = (estacion, ...compases) =>
	juntos(...compases.map((notas) => notas.split(' ').map((n) => `${estacion ? `-:${estacion / 2} ` : ''}${n}:${1.5 - estacion / 2}`).join(' ')));
/** Y ese mismo paso en el bajo, con dos notas. */
const paso = (notas) => {
	const [a, b] = notas.split(' ');
	return `${a}:1.5 ${a}:1.5*0.7 ${b}:1*0.8 ${a}:1*0.8 ${b}:1*0.7`;
};

/**
 * Una palabra en morse, escrita como ritmo: un punto dura una semicorchea y lo demás sale de ahí. Da para esos compases, y
 * `notas` dice qué se toca en cada uno, en los puntos y en las rayas. «HERRUMBRE» llena cinco y ninguna raya se parte.
 */
function alTelegrafo(palabra, compases, notas = () => ['x']) {
	const senales = enMorse(palabra);
	return juntos(...Array.from({ length: compases }, (_, compas) => {
		const [punto, raya = punto] = notas(compas);
		const escrito = [];
		let ahora = 0;
		for (const [cuando, dura] of senales.map(([t, d]) => [t - compas * 16, d]).filter(([t]) => t >= 0 && t < 16)) {
			if (cuando > ahora) escrito.push(`-:${(cuando - ahora) / 4}`);
			escrito.push(dura === 3 ? `${raya}:.75` : `${punto}:.25*0.8`);
			ahora = cuando + dura;
		}
		if (ahora < 16) escrito.push(`-:${(16 - ahora) / 4}`);
		return escrito.join(' ');
	}));
}
/** Lo mismo para la viola: por compás, lo que toca en los puntos y, si es otra cosa, en las rayas. En el sexto calla. */
const conAcordes = (...acordes) => alTelegrafo('HERRUMBRE', 6, (compas) => (acordes[compas] ?? '').split(' '));

/**
 * El molde de los Gremios: un golpe entero, dos cortos y otro que se queda, que es como se forja. El hueco son las cuatro
 * notas: cada vez se rellena con otras, y siempre es el mismo compás.
 */
const molde = (notas, cuanto = 1) => {
	const [a, b, c, d] = notas.split(' ');
	return `${a}:1*${cuanto} ${b}:.5*${cuanto * 0.85} ${c}:.5*${cuanto * 0.8} ${d}:2*${cuanto}`;
};
/** El martillo que se deja caer y rebota en esa nota: cada vez más seguido y más flojo. Llena medio compás. */
const rebote = (nota, cuanto = 1) => `${nota}:1*${0.6 * cuanto} ${nota}:.5*${0.4 * cuanto} ${nota}:.25*${0.28 * cuanto} ${nota}:.25*${0.18 * cuanto}`;
/** Tres herreros en el mismo hierro: dan por turnos, a corcheas, y en ocho corcheas no caben justas las vueltas. */
const aTres = (notas, cuanto = 1) => {
	const [a, b, c] = notas.split(' ');
	const f = cuanto * 0.75;
	return [`${a}:1.5*${cuanto} ${a}:1.5*${f} ${a}:1*${f}`, `-:.5 ${b}:1.5*${f} ${b}:1.5*${f} ${b}:.5*${f * 0.8}`, `-:1 ${c}:1.5*${f} ${c}:1.5*${f}`];
};
const A_TRES = [aTres('fa4 re4 sib3'), aTres('fa4 do4 la3', 0.95), aTres('sol4 re4 sib3')];

/** Un compás de la mano izquierda en El Puerto: el acorde, tres veces, y la última más corta. */
const pasoLento = (acorde) => `${acorde}:1.5 ${acorde}:1.5*0.7 ${acorde}:1*0.6`;

/** Lo que canta una sección al unísono: cada nota, con la de una octava más abajo. */
const enOctavas = (texto) => texto.trim().replace(/([a-z]+[#b]?)(\d):/g, (_, nota, octava) => `${nota}${octava}+${nota}${octava - 1}:`);
/** La guitarra de la orquesta: el acorde de cada compás, en los cuatro pulsos. Si hay dos, cada uno ocupa la mitad, y `-` es ninguno. */
const aCuatro = (texto) =>
	juntos(...texto.trim().split('|').map((compas) => {
		const [a, b = a] = compas.trim().split(/\s+/);
		return a === '-' ? '-:4' : `${a}:1*0.8 ${a}:1 ${b}:1*0.8 ${b}:1`;
	}));

/**
 * Cada voz es un instrumento y lo que toca (`que`). `nivel` es lo fuerte que suena ella sola, en LUFS; `lado`, dónde
 * está, de 0 a 1, y `abre`, cuánto se separan las notas graves de las agudas, como en un teclado. `eco` es la parte que
 * va a la sala (1 si no se dice); `ligado`, qué parte de su tiempo dura cada nota; `torpe`, los segundos que se
 * adelanta o se atrasa como mucho, y con `pedal` las notas suenan hasta el final del compás.
 *
 * `capa` dice cuándo entra: la `armonia`, al empezar una caja; la `melodia`, con la mitad de las ruedas, y si no se dice, está en la
 * base, que suena siempre. En la base va también quien acompaña: el contrabajo y las escobillas solos, en un altavoz pequeño, casi no
 * se oyen. Una pieza sin `entradas`, que son los subtítulos de cada capa, va siempre entera: la de la portada, que es el tema, y la de
 * la cámara.
 */
export const PIEZAS = {
	/**
	 * El tema, entero: suena en la portada y en el despacho. El piano dice el motivo, el bajo baja de re a la y sigue
	 * hasta sol, como quien baja a un sótano, y en la vuelta lo coge la trompeta con sordina.
	 */
	plano: {
		nombre: 'comun_musica-portada',
		subtitulo: 'música: piano, contrabajo y trompeta con sordina',
		ritmo: { ppm: 72, pulsos: 4, compases: 20 },
		balanceo: 0.62,
		sala: { cola: 1.5, brillo: 1900 },
		voces: [
			{
				instrumento: piano, lado: 0.56, abre: 0.05, nivel: -20,
				que: `
					-:1 re4:.5 la4:.5 mi4:.5 fa4:1.5 | -:1.5 la4:.5 sol4:1 mi4:1 |
					-:1 re4:.5 la4:.5 mi4:.5 fa4:1.5 | -:1 sol4:.5 fa4:.5 mi4:1 do#4:1 |
					-:1 sol4:.5 re5:.5 la4:.5 sib4:1.5 | -:1.5 sib4:.5 la4:1 sol4:1 |
					-:1 fa4:.5 do5:.5 sol4:.5 la4:1.5 | -:1 re4:.5 mi4:.5 sol4:1 sib4:1*0.8 |
					-:4 | -:2 do5:.5*0.8 la4:.5*0.8 sol4:1*0.8 | -:4 | -:4 |
					-:4 | -:2 mi5:.5*0.7 re5:.5*0.7 do5:1*0.7 | -:4 | -:4 |
					re4:1 la4:1 mi4:1 fa4:1 | -:2 sib4:1*0.8 la4:1*0.8 |
					sol4:2*0.8 -:2 | -:1 mi4:.5*0.7 la4:.5*0.7 -:2`
			},
			{
				// La mano izquierda: tres notas que se mueven lo menos posible de un acorde al siguiente.
				instrumento: piano, lado: 0.42, abre: 0.05, nivel: -23,
				que: `
					do3+fa3+la3:4 | do3+fa3+la3:2.5 fa3+la3:1.5*0.6 | re3+fa3+la3:4 | do#3+sol3+sib3:4 |
					re3+fa3+sib3:4 | mi3+sib3+re4:2.5 sib3+re4:1.5*0.6 | re3+la3+do4:4 | re3+sol3+sib3:2 do#3+sol3+sib3:2 |
					do3+fa3+la3:2.5 fa3+la3:1.5*0.7 | % | re3+fa3+la3:2.5 fa3+la3:1.5*0.7 | do#3+sol3+sib3:2.5 sol3+sib3:1.5*0.7 |
					re3+fa3+sib3:2.5 fa3+sib3:1.5*0.7 | mi3+sib3+re4:4 | re3+la3+do4:2 re3+fa3+la3:2 | re3+sol3+sib3:2 do#3+sol3+sib3:2 |
					re3+fa3+la3:4 | re3+fa3+sib3:4 | re3+sol3+sib3:4 | re3+sol3+sib3:2 do#3+sol3:2*0.8`
			},
			{
				instrumento: trompeta, lado: 0.36, nivel: -23.5, eco: 2, ligado: 0.96,
				que: `
					${veces(8, '-:4')} |
					-:1 re4:.5 la4:.5 mi4:.5 fa4:1.5 | fa4:1*0.8 -:3 | -:1 fa4:.5 la4:.5 re5:1 do5:1 | sib4:1 la4:2*0.9 -:1 |
					-:1 sol4:.5 re5:.5 la4:.5 sib4:1.5 | sib4:1*0.8 -:3 | -:1 la4:.5 do5:.5 sol4:.5 fa4:1.5 | mi4:2.5*0.9 -:1.5 |
					${veces(4, '-:4')}`
			},
			{
				instrumento: contrabajo, nivel: -22, eco: 0.3, ligado: 0.97,
				que: `
					re2:2 la1:1.5 re2:.5*0.7 | do2:2 sol2:1.5 do2:.5*0.7 | sib1:2 fa2:1.5 sib1:.5*0.7 | la1:2 mi2:1 do#2:1 |
					sol1:2 re2:1.5 sol1:.5*0.7 | do2:2 sol2:1 mi2:1 | fa2:2 do2:1.5 fa2:.5*0.7 | mi2:2 la1:1 do#2:1 |
					re2:1.5 re2:.5*0.7 la1:1 re2:1 | do2:2 sol2:1 do2:1 | sib1:1.5 sib1:.5*0.7 fa2:1 re2:1 | la1:2 la1:1 mi2:1 |
					sol2:2 re2:1 sol1:1 | do2:1.5 do2:.5*0.7 mi2:1 do2:1 | fa2:2 sib1:2 | mi2:2 la1:1.5 la1:.5*0.7 |
					sib1:2 fa2:2 | sol1:2 re2:2 | mi2:2 sib1:2 | la1:2 la1:1 do#2:1`
			},
			{
				instrumento: barrido, lado: 0.6, nivel: -39, eco: 0.5,
				que: `${veces(8, 'x:2*0.7 x:2*0.7')} | ${veces(8, 'x:1 x:1 x:1 x:1')} | ${veces(4, 'x:2*0.7 x:2*0.7')}`
			},
			{
				instrumento: toque, lado: 0.6, nivel: -36, eco: 0.5,
				que: `${veces(8, '-:4')} | ${veces(8, '-:1 x:1 -:1 x:1')} | ${veces(4, '-:4')}`
			}
		]
	},

	/**
	 * La Estación del Norte: un piano solo, en fa mayor, con las corcheas de un tren que no tiene prisa. El motivo sale
	 * seis veces, casi siempre desde otra nota. En el compás 15, el acorde se pone menor un momento, y vuelve.
	 */
	p00: {
		nombre: 'p00_musica',
		subtitulo: 'música: piano solo',
		entradas: { base: 'música: un piano, solo con la mano izquierda', melodia: 'entra la mano derecha' },
		ritmo: { ppm: 64, pulsos: 4, compases: 18 },
		sala: { cola: 1.9, brillo: 2100 },
		voces: [
			{
				capa: 'melodia', instrumento: piano, lado: 0.57, abre: 0.05, nivel: -19, ligado: 1.02,
				que: `
					fa4:.5 do5:.5 sol4:.5 la4:2.5 | -:2 do5:.5*0.8 la4:.5*0.8 sol4:1*0.8 |
					re4:.5 la4:.5 mi4:.5 fa4:2.5 | -:2 la4:.5*0.8 fa4:.5*0.8 mi4:1*0.8 |
					sib4:.5 fa5:.5 do5:.5 re5:2.5 | -:1.5 fa5:.5*0.9 re5:1*0.9 do5:1*0.9 |
					sib4:1 la4:1 sol4:1 re4:1 | sol4:3*0.8 -:1 |
					do5:.5 sol5:.5*0.9 re5:.5 mi5:2.5 | -:1 fa5:.5*0.9 mi5:.5*0.8 re5:1*0.9 la4:1*0.9 |
					sol4:.5 re5:.5 la4:.5 sib4:2.5 | -:1 re5:.5*0.9 do5:.5*0.8 sib4:1*0.9 sol4:1*0.9 |
					la4:1 do5:1 mi5:2 | re5:3 do5:1*0.8 | reb5:3*0.9 do5:1*0.8 | la4:2 sol4:1*0.8 fa4:1*0.8 |
					fa4:.5*0.9 do5:.5*0.9 sol4:.5*0.9 sib4:2.5*0.9 | -:4`
			},
			{
				instrumento: piano, lado: 0.45, abre: 0.05, nivel: -22, pedal: true,
				que: juntos(
					arpegio('fa2 do3 sol3 la3', '012.31..'), arpegio('fa2 do3 sol3 la3', '013.21..'),
					arpegio('re2 la2 do3 fa3', '012.31..'), arpegio('re2 la2 do3 fa3', '013.21..'),
					arpegio('sib1 fa2 re3 la3', '012.31..'), arpegio('sib1 fa2 re3 la3', '013.21..'),
					arpegio('sol2 re3 fa3 sib3', '012.31..'), arpegio('do2 sol2 fa3 sib3', '013.21..'),
					arpegio('la2 mi3 sol3 do4', '012.31..'), arpegio('re2 la2 do3 fa3', '013.21..'),
					arpegio('sol2 re3 fa3 sib3', '012.31..'), arpegio('do2 sol2 mi3 sib3', '013.21..'),
					arpegio('la1 la2 do3 fa3', '012.31..'), arpegio('sib1 fa2 re3 la3', '013.21..'),
					arpegio('sib1 fa2 reb3 sol3', '012.31..'), arpegio('do2 do3 fa3 la3', '013.21..'),
					arpegio('do2 sol2 fa3 sib3', '012.31..'), arpegio('do2 sol2 fa3 re3', '01..2...')
				)
			}
		]
	},

	/**
	 * El Barrio de los Casilleros: un blues menor de doce compases, dos veces, a contrabajo y escobillas. En la primera
	 * vuelta el motivo es la frase del bajo; en la segunda el bajo camina y lo contesta un vibráfono, que son casilleros
	 * de metal al fin y al cabo.
	 */
	p01: {
		nombre: 'p01_musica',
		subtitulo: 'música: contrabajo y escobillas',
		entradas: { base: 'música: contrabajo y escobillas', melodia: 'entra el vibráfono' },
		ritmo: { ppm: 90, pulsos: 4, compases: 24 },
		balanceo: 0.63,
		sala: { cola: 1.1, brillo: 1800 },
		voces: [
			{
				instrumento: contrabajo, nivel: -19, eco: 0.4, ligado: 0.97,
				que: `
					re2:.5 la2:.5 mi2:1 fa2:1.5 la1:.5*0.7 | sol2:.5 re3:.5 la2:1 sib2:1.5 sol2:.5*0.7 |
					re2:.5 la2:.5 mi2:1 fa2:2 | re2:1.5 mi2:.5*0.7 fa2:1 fa#2:1 |
					sol2:.5 re3:.5 la2:1 sib2:1.5 la2:.5*0.7 | sol2:1 fa2:1 mi2:1 mib2:1 |
					re2:.5 la2:.5 mi2:1 fa2:1.5 mi2:.5*0.7 | re2:1 re2:.5*0.7 do2:.5 la1:1 si1:1 |
					sib1:1.5 fa2:.5*0.7 re2:1 sib1:1 | la1:1.5 mi2:.5*0.7 do#2:1 la1:1 |
					re2:.5 la2:.5 mi2:1 fa2:2 | mi2:1 sib1:1 la1:1 do#2:1 |
					re2:1 mi2:1 fa2:1 la2:1 | sol2:1 la2:1 sib2:1 re3:1 | re3:1 do3:1 la2:1 fa2:1 | re2:1 do3:1 la2:1 fa#2:1 |
					sol2:1 sib2:1 re3:1 sib2:1 | sol2:1 re3:1 sib2:1 mi2:1 | re2:.5 la2:.5 mi2:1 fa2:1 do2:1 | re2:1 la1:1 re2:1 si1:1 |
					sib1:1 fa2:1 re2:1 sib1:1 | la1:1 do#2:1 mi2:1 la1:1 | re2:.5 la2:.5 mi2:1 fa2:2 | mi2:1 la1:2 la1:1*0.8`
			},
			{
				capa: 'melodia', instrumento: vibrafono, lado: 0.62, abre: 0.1, nivel: -22, eco: 2,
				que: `
					-:4 | -:4 | -:2.5 fa3+do4+mi4:1.5*0.8 | -:4 | -:4 | -:1.5 sib3+re4:2.5*0.8 |
					-:4 | -:1.5 fa3+la3+mi4:2.5*0.8 | lab3+re4:4*0.8 | sol3+do#4:4*0.8 | -:4 | -:4 |
					-:1 re4:.5 la4:.5 mi4:.5 fa4:1.5 | -:4 | -:1.5 la4:.5*0.9 sol4:.5*0.8 fa4:1.5*0.9 | do4+fa#4:4*0.7 |
					-:1 sol4:.5 re5:.5 la4:.5 sib4:1.5 | -:4 | -:2.5 la3+do4+mi4:1.5*0.7 | -:4 |
					lab3+re4:4*0.8 | sol3+do#4:4*0.8 | la3+do4+mi4:3*0.8 -:1 | -:4`
			},
			{
				instrumento: barrido, lado: 0.4, nivel: -34, eco: 0.5, torpe: 0.012,
				que: veces(24, 'x:1 x:1*0.8 x:1 x:1*0.8')
			},
			{
				instrumento: toque, lado: 0.4, nivel: -30, eco: 0.5,
				que: veces(6, '-:1 x:1 -:1 x:1 | -:1 x:1 -:1 x:.5 x:.5*0.5 | -:1 x:1 -:1 x:1 | -:1 x:1 -:.5 x:.5*0.5 x:1')
			}
		]
	},

	/**
	 * El Mercado de Pesos y Medidas: un organillo que alguien toca a tres por cuatro cuando los puestos ya han cerrado.
	 * En la parte del medio el mismo motivo se pone en mayor. El bajo es el contrabajo de las otras piezas.
	 */
	p02: {
		nombre: 'p02_musica',
		subtitulo: 'música: un organillo',
		entradas: { base: 'música: un organillo que lleva el compás', melodia: 'entra la melodía del organillo' },
		ritmo: { ppm: 96, pulsos: 3, compases: 36 },
		sala: { cola: 1.7, brillo: 1700 },
		voces: [
			{
				capa: 'melodia', instrumento: organillo, lado: 0.55, abre: 0.06, nivel: -21, eco: 1.3, ligado: 0.97, torpe: 0.012,
				que: `
					re4:1 la4:1 mi4:1 | fa4:3 | sol4:1 re5:1 la4:1 | sib4:3 | do5:2 sib4:1 | sol4:2 mi4:1 | fa4:2 la4:1 | sol4:1 mi4:1 do#4:1 |
					re4:1 la4:1 mi4:1 | fa4:3 | sib4:1 re5:1 do5:1 | sib4:2 la4:1 | sol4:2 sib4:1 | la4:1 sol4:1 mi4:1 | re4:2.5 -:.5 | -:3 |
					fa4:1 do5:1 sol4:1 | la4:3 | sib4:2 la4:1 | sol4:2.5 -:.5 | la4:1 do5:1 fa5:1*0.9 | re5:2*0.9 do5:1 | sib4:2 re5:1 | do#5:1 la4:1 sol4:1 |
					re4:1 la4:1 mi4:1 | fa4:2 -:1 | sol4:1 re5:1 la4:1 | sib4:2 -:1 | sol4:1 sib4:1 la4:1 | sol4:1 fa4:1 mi4:1 | re4:2.5 -:.5 | -:3 |
					fa4:3*0.8 | re4:3*0.8 | mi4:2.5*0.8 -:.5 | -:3`
			},
			{
				// El «pa, pa» del vals, cortito. De vez en cuando se salta uno, para que no canse.
				instrumento: organillo, lado: 0.42, abre: 0.06, nivel: -27, ligado: 0.5, torpe: 0.012,
				que: `
					-:1 fa3+la3:1 fa3+la3:1*0.8 | % | -:1 sol3+sib3:1 sol3+sib3:1*0.8 | % | -:1 mi3+sib3:1 mi3+sib3:1*0.8 | % | -:1 fa3+la3:1 fa3+la3:1*0.8 | -:1 mi3+sol3:1 -:1 |
					-:1 fa3+la3:1 fa3+la3:1*0.8 | % | -:1 sol3+sib3:1 sol3+sib3:1*0.8 | % | -:1 sol3+sib3:1 -:1 | -:1 mi3+sol3:1 -:1 | -:1 fa3+la3:1 fa3+la3:1*0.8 | -:1 fa3+la3:1*0.8 -:1 |
					-:1 la3+do4:1 la3+do4:1*0.8 | % | -:1 sol3+sib3:1 sol3+sib3:1*0.8 | -:1 mi3+sib3:1 mi3+sib3:1*0.8 | -:1 la3+do4:1 la3+do4:1*0.8 | -:1 fa#3+do4:1 fa#3+do4:1*0.8 | -:1 sol3+sib3:1 sol3+sib3:1*0.8 | -:1 mi3+sol3:1 -:1 |
					-:1 fa3+la3:1 fa3+la3:1*0.8 | % | -:1 sol3+sib3:1 sol3+sib3:1*0.8 | % | -:1 sol3+sib3:1 -:1 | -:2 mi3+sol3:1*0.8 | -:1 fa3+la3:1 fa3+la3:1*0.8 | -:1 fa3+la3:1*0.8 -:1 |
					-:1 re3+fa3:1*0.9 -:1 | -:1 sol3+sib3:1*0.9 -:1 | -:1 re3+sol3:1*0.8 -:1 | -:1 do#3+sol3:1*0.7 -:1`
			},
			{
				instrumento: contrabajo, nivel: -24, eco: 0.3, ligado: 0.8,
				que: `
					re2:3 | la1:3*0.9 | sol2:3 | re2:3*0.9 | do2:3 | sol2:3*0.9 | fa2:3 | la1:2 do#2:1*0.8 |
					re2:3 | la1:3*0.9 | sol2:3 | re2:3*0.9 | mi2:3 | la1:3*0.9 | re2:3 | re2:2*0.9 mi2:1*0.8 |
					fa2:3 | do2:3*0.9 | sol2:3 | do2:3*0.9 | fa2:3 | re2:3*0.9 | sol2:3 | la1:2 do#2:1*0.8 |
					re2:3 | la1:3*0.9 | sol2:3 | re2:3*0.9 | mi2:3 | la1:3*0.9 | re2:3 | re2:2*0.9 do2:1*0.8 |
					sib1:3 | sol1:3 | la1:3 | la1:2*0.9 do#2:1*0.8`
			}
		]
	},

	/**
	 * La Calle de los Oficios: dos marimbas, un oficial a cada lado del banco, que se pasan el motivo como se pasa una
	 * pieza a medio hacer. Una propone y la otra contesta una octava por debajo; en la tercera vuelta lo parten a medias.
	 * Al final suena a negras, despacio, como quien prueba el mecanismo antes de cerrarlo. Debajo, un reloj a compás, un
	 * martillo pequeño y una lima.
	 */
	p03: {
		nombre: 'p03_musica',
		subtitulo: 'música: marimba y percusión de taller',
		entradas: { base: 'música: contrabajo, marimba y percusión de taller', armonia: 'entran otra marimba y un martillo', melodia: 'entra la marimba de la melodía' },
		ritmo: { ppm: 100, pulsos: 4, compases: 28 },
		sala: { cola: 1.2, brillo: 1700 },
		voces: [
			{
				capa: 'melodia', instrumento: marimba, lado: 0.66, abre: 0.05, nivel: -20.5, eco: 1.2, ligado: 1.05,
				que: `
					re4:.5 la4:.5 mi4:.5 fa4:1.5 -:1 | -:4 | sib4:.5*0.9 fa5:.5*0.8 do5:.5*0.8 re5:1.5*0.9 -:1 | -:1.5 do#5:.5*0.8 la4:1*0.8 sol4:1*0.8 |
					re4:.5 la4:.5 mi4:.5 fa4:.5 la4:1 re5:1*0.9 | do5:1.5*0.9 la4:.5*0.8 -:2 | sol4:.5 re5:.5 la4:.5 sib4:1.5 -:1 | -:1 la4:.5*0.9 sol4:.5*0.8 mi4:1*0.9 do#4:1*0.8 |
					fa4:.5 do5:.5 sol4:.5 la4:1.5 do5:1*0.9 | sib4:1.5*0.9 sol4:.5*0.8 -:2 | re5:1*0.9 la4:.5*0.8 fa4:.5*0.8 -:1 la4:1*0.8 | sol4:2*0.9 -:2 |
					sib4:.5*0.9 fa5:.5*0.8 do5:.5*0.8 re5:1.5*0.9 -:1 | do5:1*0.9 la4:1*0.8 -:1 fa4:.5*0.8 sol4:.5*0.8 | sib4:1.5*0.9 la4:.5*0.8 sol4:1*0.8 re4:1*0.8 | mi4:1*0.9 sol4:1*0.8 -:2 |
					re4:.5 la4:.5 -:3 | -:4 | -:1 do5:.5*0.8 re5:1.5*0.9 -:1 | -:2 mi5:.5*0.7 do#5:.5*0.7 la4:1*0.8 |
					sol4:.5 re5:.5 la4:.5 sib4:1.5 -:1 | -:1 sib4:.5*0.9 sol4:.5*0.8 mi4:1*0.8 -:1 | re4:.5 la4:.5 mi4:.5 fa4:.5 -:.5 la4:.5*0.8 re5:1*0.9 | do#5:1*0.8 la4:1*0.8 -:2 |
					re4:1 la4:1 mi4:1 fa4:1 | -:4 | sol4:1*0.9 re5:1*0.9 la4:1*0.8 sib4:1*0.8 | la4:2*0.7 -:2`
			},
			{
				// El otro oficial, a la izquierda: contesta cuando el primero calla.
				capa: 'armonia', instrumento: marimba, lado: 0.3, abre: 0.05, nivel: -23, ligado: 1.05,
				que: `
					-:4 | re3:.5 la3:.5 mi3:.5 fa3:1.5 -:1 | -:4 | -:4 |
					-:4 | -:2 fa3:.5 do4:.5 la3:1 | -:4 | -:4 |
					-:4 | -:2 sol3:.5 do4:.5 mi4:1*0.9 | -:4 | -:2 mi3:.5 sol3:.5 do4:1*0.9 |
					-:4 | -:4 | -:4 | -:2 mi3:.5 la3:.5 do#4:1*0.9 |
					-:1 mi3:.5 fa3:1.5 -:1 | re3:.5 la3:.5 mi3:.5 fa3:1.5 la3:1*0.8 | sib3:.5*0.9 fa4:.5*0.8 -:3 | -:4 |
					-:4 | -:4 | -:4 | -:2 mi3:.5*0.9 sol3:.5*0.8 la3:1*0.9 |
					-:4 | re3:1*0.9 la3:1*0.9 mi3:1*0.9 fa3:1*0.9 | -:4 | -:4`
			},
			{
				// El mecanismo: el mismo diente que vuelve a pasar, con el acorde que va cambiando debajo.
				instrumento: marimba, lado: 0.46, abre: 0.05, nivel: -26.5, eco: 0.8, ligado: 0.95, torpe: 0.005,
				que: juntos(
					arpegio('re3 la3 do4', '0.12.12.'), arpegio('do3 la3 re4', '0.12.12.'),
					arpegio('sib2 fa3 do4', '0.12.12.'), arpegio('la2 sol3 do#4', '0.12.12.'),
					arpegio('re3 la3 do4', '0.12.12.'), arpegio('la2 fa3 do4', '0.12.12.'),
					arpegio('sol2 re3 fa3', '0.12.12.'), arpegio('la2 sol3 do#4', '0.12.1..'),
					arpegio('fa2 do3 la3 do4', '01213121'), arpegio('mi2 do3 sol3 sib3', '01213121'),
					arpegio('re2 la2 fa3 do4', '01213121'), arpegio('do2 sol2 mi3 re4', '01213121'),
					arpegio('sib1 fa2 re3 do4', '01213121'), arpegio('la1 fa2 do3 la3', '01213121'),
					arpegio('sol1 re2 sib2 fa3', '01213121'), arpegio('la1 mi2 do#3 sol3', '012131..'),
					arpegio('re3 la3 do4', '0.12.12.'), arpegio('do3 la3 re4', '0.12.12.'),
					arpegio('sib2 fa3 do4', '0.12.12.'), arpegio('la2 sol3 do#4', '0.12.12.'),
					arpegio('sol2 re3 fa3', '0.12.12.'), arpegio('mi2 re3 sol3', '0.12.12.'),
					arpegio('re2 la2 fa3 do4', '0.12.32.'), arpegio('la1 mi3 sol3', '0.12....'),
					arpegio('sib2 fa3 re4', '0..1..2.'), arpegio('fa2 do3 la3', '0..1..2.'),
					arpegio('mi2 re3 sol3', '0..1..2.'), arpegio('la1 mi3 do#4', '0..1..2.')
				)
			},
			{
				instrumento: contrabajo, nivel: -25, eco: 0.3, ligado: 0.85,
				que: `
					re2:2 la1:1.5*0.8 re2:.5*0.6 | do2:2 la1:2*0.8 | sib1:2 fa2:2*0.8 | la1:2 mi2:1*0.8 do#2:1*0.8 |
					re2:2 la1:1.5*0.8 re2:.5*0.6 | fa2:2 do2:2*0.8 | sol1:2 re2:2*0.8 | la1:3 -:1 |
					fa2:2 do2:2*0.8 | mi2:2 do2:2*0.8 | re2:2 la1:2*0.8 | do2:2 sol2:2*0.8 |
					sib1:2 fa2:2*0.8 | la1:2 do2:2*0.8 | sol1:2 re2:2*0.8 | la1:2 do#2:2*0.8 |
					re2:2 la1:1.5*0.8 re2:.5*0.6 | do2:2 la1:2*0.8 | sib1:2 fa2:2*0.8 | la1:2 mi2:1*0.8 do#2:1*0.8 |
					sol1:2 re2:2*0.8 | mi2:2 sib1:2*0.8 | re2:2 la1:2*0.8 | la1:3*0.9 -:1 |
					sib1:4 | fa2:4*0.9 | mi2:4*0.9 | la1:2.5*0.9 -:1.5`
			},
			{ instrumento: tic, lado: 0.56, nivel: -34, eco: 0.6, torpe: 0.002, que: `${veces(24, 'x:2 x:2*0.9')} | ${veces(4, 'x:2*0.9 x:2*0.8')}` },
			{ instrumento: tac, lado: 0.56, nivel: -35, eco: 0.6, torpe: 0.002, que: `${veces(24, '-:1 x:2 x:1*0.9')} | ${veces(4, '-:1 x:2*0.9 x:1*0.8')}` },
			{
				capa: 'armonia', instrumento: martillo, lado: 0.36, nivel: -29.5, eco: 0.8,
				que: `
					${veces(4, '-:4 | -:3 x:.5 x:.5*0.6')} |
					${veces(2, '-:1 x:1*0.8 -:1 x:1 | -:1 x:1*0.8 -:1 x:.5 x:.5*0.6 | -:1 x:1*0.8 -:1 x:1 | -:1 x:1*0.8 -:2')} |
					${veces(4, '-:4 | -:3 x:.5 x:.5*0.6')} | -:4 | -:4 | -:4 | -:4`
			},
			{
				capa: 'armonia', instrumento: lima, lado: 0.74, nivel: -35, eco: 0.6, torpe: 0.012,
				que: `${veces(4, '-:4')} | ${veces(4, 'x:1 -:.5 x:.5*0.6 x:1 -:1')} | ${veces(8, 'x:1 x:.5*0.6 -:.5 x:1 x:.5*0.6 -:.5')} | ${veces(7, 'x:1 -:.5 x:.5*0.6 x:1 -:1')} | ${veces(5, '-:4')}`
			}
		]
	},

	/**
	 * Las Cocheras del Tranvía: un swing que da vueltas. Los acordes van de quinta en quinta, re, sol, do, fa, si bemol, mi,
	 * la, y al octavo compás están otra vez en re: es la vía circular, y son cuatro vueltas. En la primera, el clarinete
	 * dice el motivo cada vez un escalón más abajo; en la segunda pasea por encima; en la tercera lo coge el vibráfono, que
	 * lo canta en cada parada; y en la cuarta alguien echa el freno: el motivo a negras, y el último acorde pide otra vuelta.
	 */
	p04: {
		nombre: 'p04_musica',
		subtitulo: 'música: clarinete, vibráfono y guitarra de swing',
		entradas: { base: 'música: guitarra de swing, contrabajo y escobillas', armonia: 'entra el vibráfono', melodia: 'entra el clarinete' },
		ritmo: { ppm: 120, pulsos: 4, compases: 32 },
		balanceo: 0.62,
		sala: { cola: 1.4, brillo: 1800 },
		voces: [
			{
				capa: 'melodia', instrumento: clarinete, lado: 0.4, nivel: -21, eco: 1.4, ligado: 0.97,
				que: `
					re4:.5 la4:.5 mi4:.5 fa4:1.5 -:1 | -:2 re4:.5*0.8 fa4:.5*0.8 re4:1*0.8 |
					do4:.5 sol4:.5 re4:.5 mi4:1.5 -:1 | -:2 do4:.5*0.8 mi4:.5*0.8 do4:1*0.8 |
					sib3:.5 fa4:.5 do4:.5 re4:1.5 -:1 | -:2 sib3:.5*0.8 re4:.5*0.8 sib3:1*0.8 |
					la3:.5 mi4:.5 sib3:.5 do#4:1.5 -:1 | re4:2.5*0.9 -:1.5 |
					la4:1.5*0.9 fa4:.5*0.8 re4:1*0.8 -:1 | sib4:1.5*0.9 sol4:.5*0.8 re4:1*0.8 -:1 |
					-:1 sol4:.5*0.8 mi4:.5*0.8 do4:1*0.8 re4:.5*0.7 mi4:.5*0.7 | fa4:2.5*0.9 -:1.5 |
					re5:1.5*0.9 sib4:.5*0.8 fa4:1*0.8 -:1 | -:1 sib4:.5*0.8 sol4:.5*0.8 mi4:1*0.8 sol4:1*0.7 |
					la4:1*0.9 sol4:.5*0.8 mi4:.5*0.8 do#4:1*0.8 -:1 | re4:2*0.9 -:2 |
					${veces(4, '-:4')} |
					-:1 fa3:3*0.7 | -:1 sol3:3*0.7 | -:1 sol3:3*0.7 | fa3:2.5*0.7 -:1.5 |
					re4:1 la4:1 mi4:1 fa4:1 | fa4:1.5*0.8 -:2.5 | do4:1 sol4:1 re4:1 mi4:1 | mi4:1.5*0.8 -:2.5 |
					sib3:1 fa4:1 do4:1 re4:1 | re4:1.5*0.8 -:2.5 | la3:1*0.9 mi4:1*0.9 sib3:1*0.8 do#4:1*0.8 | la3:2*0.7 -:2`
			},
			{
				capa: 'armonia', instrumento: vibrafono, lado: 0.66, abre: 0.08, nivel: -23.5, eco: 1.6, ligado: 0.9,
				que: `
					-:4 | -:4 | -:4 | -:4 | -:4 | -:4 | -:4 | -:1.5 re4:.5*0.7 fa4:.5*0.7 la4:1.5*0.7 |
					-:3 fa4:1*0.7 | -:4 | -:4 | -:1.5 la4:.5*0.8 do5:.5*0.8 mi5:1.5*0.7 |
					-:3 re4:1*0.7 | -:4 | -:4 | -:1.5 fa4:.5*0.7 la4:.5*0.7 do#5:1.5*0.7 |
					re4:.5 la4:.5 mi4:.5 fa4:1.5 -:1 | sol4:.5 re5:.5 la4:.5 sib4:1.5 -:1 |
					do4:.5 sol4:.5 re4:.5 mi4:1.5 -:1 | fa4:.5 do5:.5 sol4:.5 la4:1.5 -:1 |
					sib3:.5 fa4:.5 do4:.5 re4:1.5 -:1 | mi4:.5 sib4:.5 fa4:.5 sol4:1.5 -:1 |
					la3:.5 mi4:.5 sib3:.5 do#4:1.5 -:1 | re4:1*0.9 fa4:1*0.8 -:2 |
					-:4 | -:2 sib4:.5*0.8 re5:1.5*0.7 | -:4 | -:2 la4:.5*0.8 do5:1.5*0.7 |
					-:4 | -:2 sol4:.5*0.8 sib4:1.5*0.7 | -:4 | -:2 sol4:2*0.6`
			},
			{
				// El ritmo: en la primera vuelta solo a contratiempo, luego los cuatro golpes y, al frenar, uno por compás. Ahí el
				// último acorde no llega a re: se queda en la, para que vuelva a empezar.
				instrumento: guitarra, lado: 0.58, nivel: -27.5, eco: 0.7, ligado: 0.42, torpe: 0.005,
				que: `
					${juntos(...RUEDA.map((a) => `-:1 ${a}:1 -:1 ${a}:1*0.9`))} |
					${veces(2, juntos(...RUEDA.map((a) => `${a}:1*0.55 ${a}:1 ${a}:1*0.55 ${a}:1*0.9`)))} |
					${juntos(...RUEDA.with(-1, RUEDA.at(-2)).map((a) => `-:1 ${a}:1*0.9 -:2`))}`
			},
			{
				instrumento: contrabajo, nivel: -23.5, eco: 0.3, ligado: 0.93,
				que: `
					re2:2 la1:1.5*0.8 re2:.5*0.6 | sol2:2 re2:2*0.8 | do2:2 sol1:1.5*0.8 do2:.5*0.6 | fa2:2 do2:2*0.8 |
					sib1:2 fa2:1.5*0.8 sib1:.5*0.6 | mi2:2 sib1:2*0.8 | la1:2 mi2:1*0.8 do#2:1*0.8 | re2:2 la1:1*0.8 do#2:1*0.8 |
					re2:1 mi2:1*0.8 fa2:1*0.9 fa#2:1*0.8 | sol2:1 fa2:1*0.8 re2:1*0.9 si1:1*0.8 | do2:1 mi2:1*0.8 sol2:1*0.9 mi2:1*0.8 | fa2:1 mi2:1*0.8 do2:1*0.9 la1:1*0.8 |
					sib1:1 re2:1*0.8 fa2:1*0.9 re2:1*0.8 | mi2:1 sol2:1*0.8 sib2:1*0.9 sol2:1*0.8 | la2:1 sol2:1*0.8 mi2:1*0.9 do#2:1*0.8 | re2:1 fa2:1*0.8 la1:1*0.9 do#2:1*0.8 |
					re2:1 la2:1*0.8 fa2:1*0.9 re2:1*0.8 | sol2:1 re2:1*0.8 sib1:1*0.9 re2:1*0.8 | do2:1 mi2:1*0.8 sol2:1*0.9 sib2:1*0.8 | la2:1 fa2:1*0.8 do2:1*0.9 la1:1*0.8 |
					sib1:1 fa2:1*0.8 re2:1*0.9 fa2:1*0.8 | mi2:1 sib1:1*0.8 sol2:1*0.9 mi2:1*0.8 | la1:1 do#2:1*0.8 mi2:1*0.9 sol2:1*0.8 | fa2:1 re2:1*0.8 la1:1*0.9 do#2:1*0.8 |
					re2:4 | sol2:4*0.9 | do2:4 | fa2:4*0.9 | sib1:4 | mi2:4*0.9 | la1:4 | la1:2.5*0.9 -:.5 do#2:1*0.7`
			},
			{
				instrumento: barrido, lado: 0.52, nivel: -39.5, eco: 0.5, torpe: 0.012,
				que: `${veces(8, 'x:2*0.8 x:2*0.8')} | ${veces(16, 'x:1 x:1*0.8 x:1 x:1*0.8')} | ${veces(8, 'x:2*0.7 x:2*0.7')}`
			},
			{
				instrumento: toque, lado: 0.52, nivel: -36, eco: 0.5, torpe: 0.004,
				que: `${veces(8, '-:4')} | ${veces(16, '-:1 x:.5 x:.5*0.45 -:1 x:.5 x:.5*0.45')} | ${veces(8, '-:4')}`
			},
			{
				// Las ruedas en las juntas de la vía: dos por compás y, cuando el tranvía frena, una.
				instrumento: junta, lado: 0.5, nivel: -31, eco: 0.6, torpe: 0.004,
				que: `${veces(24, 'x:2 x:2*0.7')} | ${veces(7, 'x:4*0.9')} | -:4`
			}
		]
	},

	/**
	 * El Puerto: un tango muy lento, casi sin andar. En los cuatro primeros compases el bajo no se mueve de re, como un
	 * barco amarrado, y es la armonía la que sube y baja por encima, como la marea. El bandoneón dice el motivo; los
	 * metales entran por debajo, uno solo y largo, que podría ser una sirena, y luego los tres; en la tercera frase el
	 * trombón coge el motivo una octava más abajo y el bandoneón le contesta. Al final vuelve a negras, y nadie lo cierra.
	 */
	p05: {
		nombre: 'p05_musica',
		subtitulo: 'música: bandoneón lento y metales graves',
		entradas: { base: 'música: bandoneón lento', armonia: 'entran los trombones', melodia: 'entra la melodía del bandoneón' },
		ritmo: { ppm: 60, pulsos: 4, compases: 16 },
		sala: { cola: 2.1, brillo: 1600 },
		voces: [
			{
				capa: 'melodia', instrumento: bandoneon, lado: 0.42, nivel: -20.5, eco: 1.3, ligado: 0.98, torpe: 0.014,
				que: `
					re4:.5 la4:.5 mi4:.5 fa4:2.5 | -:1 fa4:.5*0.8 sol4:.5*0.8 sib4:1*0.9 la4:1*0.8 |
					sol4:1.5*0.9 mi4:.5*0.8 do#4:1*0.8 mi4:1*0.8 | re4:3*0.9 -:1 |
					sol4:.5 re5:.5 la4:.5 sib4:2.5 | -:1 sib4:.5*0.8 do5:.5*0.8 mi5:1*0.9 re5:1*0.8 |
					do5:1.5*0.9 la4:.5*0.8 fa4:2*0.8 | -:.5 mi4:.5*0.7 sol4:.5*0.8 la4:1*0.9 sol4:.5*0.8 do#4:1*0.8 |
					-:4 | -:4 | -:2 sol4:.5*0.7 sib4:.5*0.8 mib5:1*0.8 | do#5:1.5*0.8 sib4:.5*0.7 la4:1*0.8 sol4:1*0.7 |
					sib4:1.5*0.9 la4:.5*0.8 sol4:1*0.8 re4:1*0.8 | fa4:1.5*0.9 mi4:.5*0.8 re4:2*0.8 |
					re4:1 la4:1 mi4:1 fa4:1 | mi4:2.5*0.8 -:1.5`
			},
			{
				// La mano izquierda, que casi solo respira: tres, tres y dos, el paso del tango a esta velocidad.
				instrumento: bandoneon, lado: 0.58, nivel: -28, eco: 0.9, ligado: 0.72, torpe: 0.012,
				que: `
					${juntos(...['fa3+la3', 'sol3+sib3', 'mi3+sol3', 'fa3+la3', 'sol3+sib3', 'mi3+sib3', 'la3+do4', 'sol3+do#4'].map(pasoLento))} |
					${juntos(...['la3+re4', 'fa3+re4', 'sib3+mib4', 'sol3+do#4'].map(pasoLento))} |
					re4+sol4:4*0.9 | la3+re4:4*0.9 | fa3+sib3:4*0.9 | sol3+do#4:3.5*0.9 -:.5`
			},
			{
				capa: 'armonia', instrumento: trombon, lado: 0.34, nivel: -22.5, eco: 1.8, ligado: 0.97, torpe: 0.016,
				que: `
					-:4 | -:4 | -:4 | -:1 la2:3*0.7 |
					-:4 | -:4 | -:4 | -:4 |
					re3:.5 la3:.5 mi3:.5 fa3:2.5 | -:1 fa3:.5*0.8 sol3:.5*0.8 sib3:1*0.9 la3:1*0.8 |
					sol3:1.5*0.9 mib3:.5*0.8 sib2:2*0.9 | la2:1*0.8 do#3:1*0.8 mi3:2*0.8 |
					-:4 | -:4 | -:4 | -:4`
			},
			{
				// Los otros metales: acordes de compás entero, abiertos, para que abajo no se amontone todo.
				capa: 'armonia', instrumento: trombon, lado: 0.66, abre: 0.06, nivel: -25.5, eco: 1.5, ligado: 0.96, torpe: 0.02,
				que: `
					-:4 | -:4 | -:4 | -:4 |
					re3+sol3:4*0.7 | mi3+sol3:4*0.8 | do3+fa3:4*0.9 | do#3+sol3:3*0.8 -:1 |
					-:4 | -:4 | -:4 | -:4 |
					sib2+re3+sol3:4*0.9 | la2+re3+fa3:4*0.9 | sib2+re3+fa3:4*0.8 | la2+do#3+sol3:3*0.7 -:1`
			},
			{
				instrumento: contrabajo, nivel: -23, eco: 0.3, ligado: 0.95,
				que: `
					re2:1.5 re2:1.5*0.7 la1:1*0.7 | re2:1.5 re2:1.5*0.7 la1:1*0.7 | re2:1.5 re2:1.5*0.7 la1:1*0.7 | re2:1.5 re2:1.5*0.7 fa2:1*0.7 |
					sol2:1.5 re2:1.5*0.8 sol1:1*0.8 | do2:1.5 sol2:1.5*0.8 do2:1*0.8 | fa2:1.5 do2:1.5*0.8 fa2:1*0.8 | la1:1.5 mi2:1.5*0.8 do#2:1*0.8 |
					re2:1.5 la2:1.5*0.8 re2:1*0.8 | sib1:1.5 fa2:1.5*0.8 sib1:1*0.8 | mib2:1.5 sib1:1.5*0.8 mib2:1*0.8 | la1:1.5 mi2:1.5*0.8 la1:1*0.8 |
					sol1:4 | la1:4*0.9 | sib1:4 | la1:3*0.9 do#2:1*0.7`
			},
			{
				// El agua: una escobilla que tarda un compás entero en ir y volver.
				instrumento: barrido, lado: 0.5, nivel: -38, eco: 0.8, torpe: 0.08,
				que: veces(8, 'x:4 | x:4*0.7')
			},
			{
				instrumento: casco, lado: 0.72, nivel: -34, eco: 0.8, torpe: 0.03,
				que: `${veces(6, 'x:4 | -:1.5 x:2.5*0.6')} | ${veces(2, 'x:4*0.8 | -:4')}`
			}
		]
	},

	/**
	 * El Archivo Municipal: un cuarteto de cuerda sin arcos, para no molestar. Primero se pasan el motivo de uno a otro
	 * mientras el violonchelo baja por medios tonos, como quien busca en un cajón. Luego lo leen todos a la vez, cada uno
	 * empezando un compás más tarde: es un canon, y ninguno estorba a los demás. En el medio, el violonchelo se queda solo y
	 * lo cambia de sitio, y hasta que no acaba no toca nadie más. Son los dos pases de la parada, el de visita y el de obra.
	 * Al final vuelven todos, y el último acorde pide el primero.
	 */
	p06: {
		nombre: 'p06_musica',
		subtitulo: 'música: cuarteto de cuerda en pizzicato',
		entradas: { base: 'música: viola y violonchelo en pizzicato', armonia: 'entra un violín', melodia: 'entra el primer violín' },
		ritmo: { ppm: 80, pulsos: 4, compases: 22 },
		sala: { cola: 1.9, brillo: 2000 },
		voces: [
			{
				capa: 'melodia', instrumento: violin, lado: 0.26, nivel: -21.5, eco: 1.3, ligado: 1.3,
				que: `
					-:4 | -:4 | fa4:.5 do5:.5 sol4:.5 la4:1.5 -:1 | -:2 re5:.5*0.8 si4:.5*0.8 sol4:1*0.8 |
					sib4:.5 fa5:.5 do5:.5 re5:1.5 -:1 | -:2 la4:.5*0.8 re5:.5*0.8 fa5:1*0.8 |
					mi5:1*0.9 re5:.5*0.8 sib4:.5*0.8 sol4:1*0.8 -:1 | -:1 do#5:.5*0.9 mi5:.5*0.8 sol5:1*0.8 mi5:1*0.7 |
					re4:1 la4:1 mi4:1 fa4:1 | la4:1 fa4:1 sol4:1 la4:1 | re5:.5 mi5:.5*0.8 fa5:.5 re5:.5*0.8 do#5:1 re5:1 | re4:1 la4:1 mi4:1 fa4:1 |
					-:4 | -:4 | -:4 | -:2 la4:.5*0.7 do#5:.5*0.7 mi5:1*0.8 |
					re5:1 la5:1*0.9 mi5:1 fa5:1 | mi5:1.5*0.9 do#5:.5*0.8 la4:2*0.8 |
					fa4:1 do5:1 sol4:1 la4:1 | si4:1.5*0.9 re5:.5*0.8 sol5:1*0.8 -:1 |
					sib4:1 fa5:1*0.9 do5:1 re5:1 | do#5:1*0.8 la4:1*0.7 -:2`
			},
			{
				capa: 'armonia', instrumento: violin, lado: 0.42, nivel: -23, eco: 1.2, ligado: 1.3,
				que: `
					re4:.5 la4:.5 mi4:.5 fa4:1.5 -:1 | -:2 mi4:.5*0.7 sol4:.5*0.7 la4:1*0.7 | -:1 fa4:1*0.6 -:1 fa4:1*0.6 | sol4:.5 re5:.5 la4:.5 si4:1.5 -:1 |
					-:1 fa4:1*0.6 -:1 fa4:1*0.6 | re4:.5 la4:.5 mi4:.5 fa4:1.5 -:1 | -:1 sol4:1*0.6 -:1 sol4:1*0.6 | do#4:1*0.8 -:1 mi4:1*0.7 do#4:1*0.7 |
					-:4 | re4:1 la4:1 mi4:1 fa4:1 | la4:1 fa4:1 sol4:1 la4:1 | re5:.5 mi5:.5*0.8 fa5:.5 re5:.5*0.8 do#5:1 re5:1 |
					-:4 | -:4 | -:4 | -:3 sol4:1*0.7 |
					-:.5 fa4:.5*0.7 -:.5 fa4:.5*0.6 -:.5 fa4:.5*0.7 -:.5 la4:.5*0.6 | -:.5 sol4:.5*0.7 -:.5 sol4:.5*0.6 -:.5 mi4:.5*0.7 -:.5 sol4:.5*0.6 |
					-:.5 la4:.5*0.7 -:.5 fa4:.5*0.6 -:.5 do4:.5*0.7 -:.5 fa4:.5*0.6 | -:.5 sol4:.5*0.7 -:.5 sol4:.5*0.6 -:.5 si4:.5*0.7 -:.5 sol4:.5*0.6 |
					-:.5 fa4:.5*0.7 -:.5 sib4:.5*0.6 -:.5 fa4:.5*0.7 -:.5 fa4:.5*0.6 | mi4:1*0.8 mi4:1*0.7 -:2`
			},
			{
				instrumento: viola, lado: 0.6, nivel: -23.5, eco: 1.1, ligado: 1.3,
				que: `
					-:1 la3:1*0.6 -:1 la3:1*0.6 | la3:.5 mi4:.5 si3:.5 do#4:1.5 -:1 | -:1 do4:1*0.6 -:1 do4:1*0.6 | -:1 re4:1*0.6 -:1 re4:1*0.6 |
					-:1 sib3:1*0.6 -:1 sib3:1*0.6 | -:1 la3:1*0.6 -:1 la3:1*0.6 | sol3:.5 re4:.5 la3:.5 sib3:1.5 -:1 | sol3:1*0.8 -:1 la3:1*0.7 sol3:1*0.7 |
					-:4 | -:4 | re3:1 la3:1 mi3:1 fa3:1 | la3:1 fa3:1 sol3:1 la3:1 |
					-:4 | -:4 | -:4 | -:3 do#4:1*0.7 |
					la3:1*0.8 re4:1*0.7 la3:1*0.8 re4:1*0.7 | la3:1*0.8 mi4:1*0.7 la3:1*0.8 mi4:1*0.7 | la3:1*0.8 do4:1*0.7 la3:1*0.8 do4:1*0.7 |
					sol3:1*0.8 re4:1*0.7 sol3:1*0.8 re4:1*0.7 | re4:1*0.8 sib3:1*0.7 re4:1*0.8 sib3:1*0.7 | do#4:1*0.8 sol3:1*0.7 -:2`
			},
			{
				instrumento: violonchelo, lado: 0.74, nivel: -22, eco: 0.8, ligado: 1.15,
				que: `
					re3:2 la2:2*0.7 | do#3:2 la2:2*0.7 | do3:2 fa2:2*0.7 | si2:2 sol2:2*0.7 |
					sib2:2 fa2:2*0.7 | la2:2 re3:2*0.7 | sol2:2 mi2:2*0.7 | la2:2 la2:1*0.6 do#3:1*0.7 |
					re3:2 la2:1*0.8 re3:1*0.7 | re3:1 fa3:1*0.7 la2:1*0.8 re2:1*0.7 | re3:2 la2:1*0.8 re3:1*0.7 | re3:1 re2:1*0.7 la2:1*0.8 re3:1*0.7 |
					re3:.5 la3:.5 mi3:.5 fa3:1.5 re3:.5*0.8 fa3:.5*0.8 | sol2:.5 re3:.5 la2:.5 sib2:1.5 re3:.5*0.8 sol3:.5*0.8 |
					do3:.5 sol3:.5 re3:.5 mi3:1.5 sol3:.5*0.8 do4:.5*0.8 | la2:.5 mi3:.5 si2:.5 do#3:1.5 -:1 |
					re3:2 re2:2*0.8 | do#3:2 la2:2*0.8 | do3:2 fa2:2*0.8 | si2:2 sol2:2*0.8 |
					sib2:2 fa2:2*0.8 | la2:1.5 la2:.5*0.6 mi2:1*0.7 do#3:1*0.7`
			}
		]
	},

	/**
	 * La Jefatura: un bajo que va y viene por el pasillo, en cinco pulsos. Da siempre la misma vuelta: es un formulario, con los
	 * mismos huecos en cada compás, y cada compás lo rellena con otras notas. La caja va justo por donde el bajo calla, y entre
	 * los dos no queda un hueco: es la sala entera, escribiendo a máquina. El motivo lo dice primero un clarinete muy grave y
	 * luego, en mayor, el piano. En la cuarta frase el formulario cambia de mesa: lo copia el piano mientras el bajo se queda
	 * quieto y el clarinete no quita la vista de una nota. Y al final lo rellenan los tres a la vez, letra por letra.
	 */
	p07: {
		nombre: 'p07_musica',
		subtitulo: 'música: contrabajo y caja con escobilla',
		entradas: { base: 'música: contrabajo y caja con escobilla', armonia: 'entra el piano', melodia: 'entra el clarinete' },
		ritmo: { ppm: 96, pulsos: 5, compases: 20 },
		sala: { cola: 1.2, brillo: 1700 },
		voces: [
			{
				instrumento: contrabajo, nivel: -20, eco: 0.35, ligado: 0.92, torpe: 0.006,
				que: juntos(
					formulario('re2 la2 mi2 fa2 re2'), '%', '%', formulario('la1 mi2 sib1 do#2 mi2'),
					formulario('re2 la2 mi2 fa2 re2'), formulario('sib1 fa2 do2 re2 sib1'),
					formulario('sol2 re3 la2 sib2 sol2'), formulario('la1 mi2 sib1 do#2 mi2'),
					formulario('fa2 do3 sol2 la2 fa2'), formulario('do2 sol2 re2 mi2 do2'),
					formulario('sol2 re3 la2 sib2 sol2'), formulario('la1 mi2 sib1 do#2 mi2'),
					're2:4.5*0.9 -:.5', 'sib1:4.5*0.9 -:.5', 'sol1:4.5*0.9 -:.5', 'la1:3*0.9 do#2:1*0.7 mi2:1*0.7',
					formulario('re2 la2 mi2 fa2 re2'), formulario('sib1 fa2 do2 re2 sib1'),
					formulario('sol2 re3 la2 sib2 sol2'), 'la1:1 mi2:1*0.9 la1:1.5 do#2:1*0.8 -:.5'
				)
			},
			{
				// Los golpes flojos son la escobilla que rebota; el fuerte cae a contratiempo, donde nadie lo espera.
				instrumento: caja, lado: 0.42, nivel: -29.5, eco: 0.6, torpe: 0.004,
				que: juntos(
					veces(3, juntos(veces(3, CONTESTA), '-:.5 x:.5*0.6 -:.5 x:.5*0.7 -:.5 x:.25*0.5 x:.25*0.6 x:.5 -:.5 x:.25*0.75 x:.25*0.6 x:.25*0.5 x:.25*0.45')),
					veces(4, '-:1.5 x:.5*0.6 -:1 x:.5*0.85 -:1 x:.5*0.6'),
					veces(3, CONTESTA),
					'-:.5 x:.5*0.6 -:.5 x:.5*0.7 -:1 x:.5 -:1.5'
				)
			},
			{
				instrumento: barrido, lado: 0.42, nivel: -39, eco: 0.5, torpe: 0.012,
				que: veces(20, 'x:2*0.8 x:1.5 x:1.5*0.8')
			},
			{
				capa: 'melodia', instrumento: clarinete, lado: 0.62, nivel: -23, eco: 1.4, ligado: 0.97, torpe: 0.012,
				que: `
					-:5 | -:5 | -:5 | -:5 |
					-:1.5 re3:.5 la3:.5 mi3:1 fa3:1.5 | fa3:1*0.8 -:1.5 re4:.5*0.8 do4:.5*0.8 la3:1.5*0.8 |
					-:1.5 sol3:.5 re4:.5 la3:1 sib3:1.5 | sib3:1*0.8 la3:1*0.8 sol3:1*0.8 mi3:1.5*0.8 -:.5 |
					-:5 | -:5 | -:5 | -:5 |
					re4:4.5*0.7 -:.5 | re4:4.5*0.75 -:.5 | re4:4.5*0.8 -:.5 | do#4:3.5*0.8 -:1.5 |
					re3:1 la3:1*0.9 mi3:1.5 fa3:1.5 | sib2:1 fa3:1*0.9 do3:1.5 re3:1.5 | sol3:1 re4:1*0.9 la3:1.5 sib3:1.5 | la3:2*0.7 -:3`
			},
			{
				capa: 'armonia', instrumento: piano, lado: 0.34, abre: 0.05, nivel: -23, eco: 1.1,
				que: juntos(
					veces(8, '-:5'),
					'-:1.5 fa4:.5 do5:.5 sol4:1 la4:1.5', 'sib4:1.5*0.8 sol4:1*0.8 mi4:2*0.8 -:.5',
					'-:1.5 sol4:.5 re5:.5 la4:1 sib4:1.5', 'la4:1.5*0.9 sol4:1*0.8 mi4:1*0.8 do#4:1.5*0.8',
					formulario('re3 la3 mi3 fa3 re3', 0.9), formulario('sib2 fa3 do3 re3 sib2', 0.9),
					formulario('sol3 re4 la3 sib3 sol3', 0.9), formulario('la2 mi3 sol3 do#3 mi3', 0.9),
					're4:1 la4:1*0.9 mi4:1.5 fa4:1.5', 'sib3:1 fa4:1*0.9 do4:1.5 re4:1.5',
					'sol4:1 re5:1*0.9 la4:1.5 sib4:1.5', 'do#4+sol4:2.5*0.7 -:2.5'
				)
			},
			{
				// Los acordes, cortos y a contratiempo: alguien que sella lo que le van pasando.
				capa: 'armonia', instrumento: piano, lado: 0.42, abre: 0.05, nivel: -28, eco: 1, ligado: 0.8,
				que: `
					-:5 | -:3.5 la3+re4:1*0.6 -:.5 | -:5 | -:3.5 sol3+do#4:1*0.7 -:.5 |
					-:3.5 la3+re4:1*0.8 -:.5 | -:3.5 fa3+re4:1*0.8 -:.5 | -:3.5 re4+fa4:1*0.8 -:.5 | -:3.5 sol3+do#4:1*0.8 -:.5 |
					la3+do4:1*0.8 -:2.5 la3+do4:1*0.7 -:.5 | sol3+sib3:1*0.8 -:2.5 sol3+sib3:1*0.7 -:.5 |
					sib3+re4:1*0.8 -:2.5 sib3+re4:1*0.7 -:.5 | sol3+do#4:1*0.8 -:2.5 sol3:1*0.7 -:.5 |
					${veces(8, '-:5')}`
			}
		]
	},

	/**
	 * El Casino Oriente: un bolero. La trompeta tiene las cuatro notas del motivo y ninguna más, y las hace girar: empieza cada
	 * frase por la siguiente, re, la, mi, fa; la, mi, fa, re; mi, fa, re, la; y cada vez se para en otra. En medio, en fa mayor,
	 * dos guitarras cantan en terceras y entran los bongós. Luego la rueda se oye girar en la guitarra, que va frenando, y la
	 * trompeta dice en qué nota ha caído la bola. La última es mi, con la dominante debajo: hay que volver a tirar.
	 */
	p08: {
		nombre: 'p08_musica',
		subtitulo: 'música: bolero de trompeta con sordina y guitarra española',
		entradas: { base: 'música: guitarra española, contrabajo y maracas', armonia: 'entra otra guitarra', melodia: 'entra la trompeta con sordina' },
		ritmo: { ppm: 90, pulsos: 4, compases: 24 },
		sala: { cola: 1.6, brillo: 1800 },
		voces: [
			{
				capa: 'melodia', instrumento: trompeta, lado: 0.42, nivel: -20.5, eco: 1.8, ligado: 0.97, torpe: 0.014,
				que: `
					-:.5 re4:1 la4:.5 mi4:2*0.9 | fa4:3 -:1 | -:.5 la4:1 mi4:.5 fa4:2*0.9 | re4:3 -:1 |
					-:.5 mi4:1 fa4:.5 re4:2*0.9 | la4:3 -:1 | -:.5 fa4:1 re4:.5 la4:2*0.9 | mi4:2.5*0.9 -:1.5 |
					-:4 | -:4 | -:4 | -:2 re4:1*0.7 la4:1*0.7 |
					re4:3*0.6 -:1 | -:4 | -:4 | -:4 |
					-:4 | fa4:3*0.9 -:1 | -:4 | re4:3*0.9 -:1 |
					-:4 | la4:3*0.9 -:1 | -:4 | mi4:2.5*0.8 -:1.5`
			},
			{
				// La primera guitarra: el acorde, nota a nota, todo el rato.
				instrumento: espanola, lado: 0.62, abre: 0.05, nivel: -25, eco: 0.9, ligado: 0.92, torpe: 0.007,
				que: juntos(
					rasgueo(VUELTA),
					rasgueo(['re3 fa3 sib3 re4', 'do3 sol3 sib3 do4', 'do3 fa3 la3 do4', 'do3 fa3 la3 re4', 're3 sol3 sib3 re4', 'mi3 sol3 sib3 re4', 'mi3 sol3 la3 do#4']),
					arpegio('do#3 mi3 sol3 la3', '0.12.1..'),
					rasgueo(VUELTA.slice(0, 7), '0..12.1.'), arpegio('la2 mi3 sol3 do#4', '0..12...')
				)
			},
			{
				// La segunda: contesta a la trompeta, canta en terceras y, al final, es la rueda.
				capa: 'armonia', instrumento: espanola, lado: 0.28, abre: 0.06, nivel: -23.5, eco: 1.2, ligado: 0.94, torpe: 0.009,
				que: `
					-:4 | -:2 la4:.5*0.7 do5:.5*0.8 la4:1*0.7 | -:4 | -:2 sol4:.5*0.7 sib4:.5*0.8 sol4:1*0.7 |
					-:4 | -:2 do5:.5*0.7 fa5:.5*0.8 do5:1*0.7 | -:4 | -:2 sol4:.5*0.7 la4:.5*0.8 do#5:1*0.7 |
					-:.5 sib4+re5:.5 la4+do5:.5 sol4+sib4:.5 la4+do5:1 sib4+re5:1 | sol4+sib4:3*0.9 -:1 |
					-:.5 la4+do5:.5 sol4+sib4:.5 fa4+la4:.5 sol4+sib4:1 la4+do5:1 | fa4+la4:2*0.9 -:2 |
					-:.5 sol4+sib4:.5 fa4+la4:.5 re4+fa4:.5 fa4+la4:1 sol4+sib4:1 | sib4+re5:1.5 sol4+sib4:2.5*0.9 |
					mi4+sol4:1 la4+do#5:1 sol4+sib4:1*0.9 mi4+sol4:1*0.9 | do#4+mi4:3*0.8 -:1 |
					re4:.5 la4:.5*0.8 mi4:.5*0.9 fa4:.5*0.8 re4:.5*0.9 la4:.5*0.8 mi4:1*0.8 | fa4:1*0.7 -:3 |
					la4:.5 mi4:.5*0.8 fa4:.5*0.9 re4:.5*0.8 la4:.5*0.9 mi4:.5*0.8 fa4:1*0.8 | re4:1*0.7 -:3 |
					mi4:.5 fa4:.5*0.8 re4:.5*0.9 la4:.5*0.8 mi4:.5*0.9 fa4:.5*0.8 re4:1*0.8 | la4:1*0.7 -:3 |
					fa4:.5 re4:.5*0.8 la4:.5*0.9 mi4:.5*0.8 fa4:.5*0.9 re4:.5*0.8 la4:1*0.8 | mi4:1*0.7 -:3`
			},
			{
				// El paso del bolero: una blanca y dos negras.
				instrumento: contrabajo, nivel: -22.5, eco: 0.3, ligado: 0.95,
				que: `
					re2:2 la1:1*0.8 re2:1*0.8 | do2:2 la1:1*0.8 do2:1*0.8 | sol1:2 re2:1*0.8 sol1:1*0.8 | sol1:2 sib1:1*0.8 re2:1*0.8 |
					do2:2 sol1:1*0.8 do2:1*0.8 | fa2:2 do2:1*0.8 la1:1*0.8 | sib1:2 fa2:1*0.8 re2:1*0.8 | la1:2 mi2:1*0.8 la1:1*0.8 |
					sol1:2 re2:1*0.8 sol2:1*0.8 | do2:2 sol1:1*0.8 do2:1*0.8 | fa2:2 do2:1*0.8 fa2:1*0.8 | re2:2 la1:1*0.8 re2:1*0.8 |
					sol1:2 re2:1*0.8 fa2:1*0.8 | mi2:2 sib1:1*0.8 mi2:1*0.8 | la1:2 mi2:1*0.8 la1:1*0.8 | la1:2 do#2:1*0.8 mi2:1*0.8 |
					re2:2 la1:1*0.8 re2:1*0.8 | do2:2 la1:1*0.8 do2:1*0.8 | sol1:2 re2:1*0.8 sol1:1*0.8 | sol1:2 sib1:1*0.8 re2:1*0.8 |
					do2:2 sol1:1*0.8 do2:1*0.8 | fa2:2 do2:1*0.8 la1:1*0.8 | sib1:2 fa2:1*0.8 re2:1*0.8 | la1:3*0.9 do#2:1*0.7`
			},
			{
				instrumento: maracas, lado: 0.7, nivel: -38, eco: 0.5, torpe: 0.004,
				que: veces(24, 'x:.5 x:.5*0.5 x:.5*0.8 x:.5*0.5 x:.5*0.9 x:.5*0.5 x:.5*0.8 x:.5*0.6')
			},
			{
				// El martillo, que así se llama lo que hacen: el pequeño lleva las corcheas y el grande espera al cuarto pulso.
				instrumento: macho, lado: 0.55, nivel: -33, eco: 0.7, torpe: 0.004,
				que: `${veces(8, '-:4')} | ${veces(7, 'x:.5 x:.5*0.4 x:.5*0.6 x:.5*0.4 x:.5*0.85 x:.5*0.4 -:1')} | x:.5 x:.5*0.4 x:.5*0.6 -:2.5 | ${veces(7, 'x:.5*0.9 x:.5*0.35 x:.5*0.5 x:.5*0.35 x:.5*0.75 x:.5*0.35 -:1')} | -:4`
			},
			{
				instrumento: hembra, lado: 0.55, nivel: -33, eco: 0.7, torpe: 0.004,
				que: `${veces(8, '-:4')} | ${veces(7, '-:3 x:.5 x:.5*0.5')} | -:4 | ${veces(7, '-:3 x:.5*0.9 x:.5*0.45')} | -:4`
			}
		]
	},

	/**
	 * El Ayuntamiento: la marcha de la banda municipal, que se toma muy en serio. Los pasos de la tuba son las cuatro notas del
	 * motivo, re, la, mi, fa, y encima la flauta pronuncia un discurso. En medio hay que hacerlo todo por triplicado: la tuba
	 * rellena el original, el trombón saca la primera copia y la flauta, la segunda, y cada una sale más floja que la de antes,
	 * como con papel de calco. Se firma, se sella, y la tuba baja la escalera ella sola. Al final vuelven todos, con trompeta.
	 */
	p09: {
		nombre: 'p09_musica',
		subtitulo: 'música: marcha de tuba y flauta',
		entradas: { base: 'música: marcha de tuba y tambor', armonia: 'entran los clarinetes y los trombones', melodia: 'entra la flauta' },
		ritmo: { ppm: 96, pulsos: 4, compases: 26 },
		sala: { cola: 2.2, brillo: 1900 },
		voces: [
			{
				instrumento: tuba, lado: 0.46, nivel: -20.5, eco: 0.7, ligado: 0.78, torpe: 0.008,
				que: `
					re2:1 -:1 la2:1*0.9 -:1 | mi2:1 -:1 fa2:1*0.9 -:1 | sib1:1 -:1 fa2:1*0.9 -:1 | do2:1 -:1 sol2:1*0.9 mi2:1*0.7 |
					re2:1 -:1 la2:1*0.9 -:1 | mi2:1 -:1 fa2:1*0.9 -:1 | sol2:1 -:1 do2:1*0.9 -:1 | fa2:1 -:1 do2:1*0.9 -:1 |
					fa2:1 do3:1*0.9 sol2:1 la2:1*0.9 | la2:1.5 sol2:.5*0.8 fa2:1*0.9 -:1 |
					fa2:1*0.7 -:1 mi2:1*0.65 -:1 | re2:1*0.7 -:1 do2:1*0.65 -:1 |
					sib1:1*0.65 -:1 do2:1*0.6 -:1 | fa2:1*0.65 -:1 re2:1*0.6 -:1 |
					sol2:1 -:1 do2:1*0.9 -:1 | fa2:1 -:1 fa1:1*0.9 -:1 |
					do3:.75 sib2:.25*0.8 la2:1 sol2:.75*0.9 fa2:.25*0.8 mi2:1*0.9 | re2:.5 mi2:.5*0.8 fa2:.5*0.9 sol2:.5*0.8 la2:1 la1:1 |
					re2:1 -:1 la2:1*0.9 sol2:.5*0.6 fa2:.5*0.6 | mi2:1 -:1 fa2:1*0.9 la2:.5*0.6 do3:.5*0.6 |
					sib1:1 -:1 fa2:1*0.9 re2:.5*0.6 fa2:.5*0.6 | do2:1 -:1 sol2:1*0.9 mi2:1*0.7 |
					re2:1 -:1 la2:1*0.9 sol2:.5*0.6 fa2:.5*0.6 | mi2:1 -:1 fa2:1*0.9 la2:.5*0.6 do3:.5*0.6 |
					sol2:1 -:1 do2:1*0.9 -:1 | fa2:1*0.9 -:1 la1:1*0.9 -:1`
			},
			{
				capa: 'melodia', instrumento: flauta, lado: 0.64, nivel: -24, eco: 1.4, ligado: 0.9, torpe: 0.01,
				que: `
					${discurso(4)} | fa4:2.5*0.9 -:1.5 |
					${veces(4, '-:4')} |
					fa4:1*0.75 do5:1*0.7 sol4:1*0.75 la4:1*0.7 | la4:1.5*0.75 sol4:.5*0.6 fa4:1*0.7 -:1 |
					re5:1*0.9 sib4:.75*0.8 sol4:.25*0.7 mi4:1*0.9 sol4:1*0.8 | fa4:1.5*0.9 -:2.5 |
					${veces(2, '-:4')} |
					${discurso(5, 0.8)} | fa5:2*0.7 -:2`
			},
			{
				// Los clarinetes ponen el «chin». Donde la banda calla, callan.
				capa: 'armonia', instrumento: clarinete, lado: 0.3, abre: 0.08, nivel: -26.5, eco: 1, ligado: 0.7, torpe: 0.009,
				que: juntos(
					chines([...DE_ACOMPANNAR, 'fa3+la3+do4 mi3+sol3+do4', '- -', '- -', 'la3+do4 sol3+do4', 'la3+re4 la3+do4', 're4+fa4 mi4+sol4', 'la3+do4 la3+re4',
						'fa3+sib3+re4 mi3+sib3+do4', 'fa3+la3+do4 -', '- -', '- mi3+sol3+do#4']),
					chines([...DE_ACOMPANNAR, 'fa3+la3+do4 mi3+sol3+do#4'])
				)
			},
			{
				capa: 'armonia', instrumento: trombon, lado: 0.4, nivel: -24, eco: 1.3, ligado: 0.94, torpe: 0.012,
				que: `
					${veces(10, '-:4')} |
					fa3:1*0.85 do4:1*0.8 sol3:1*0.85 la3:1*0.8 | la3:1.5*0.85 sol3:.5*0.7 fa3:1*0.8 -:1 |
					${veces(6, '-:4')} |
					la3:3*0.7 -:1 | sib3:2*0.7 la3:2*0.7 | sib3:3*0.7 -:1 | sib3:2*0.7 sol3:2*0.7 |
					la3:3*0.75 -:1 | sib3:2*0.75 do4:2*0.75 | re4:2*0.8 do4:2*0.75 | la3:2*0.7 -:2`
			},
			{
				capa: 'melodia', instrumento: trompeta, lado: 0.56, nivel: -24, eco: 1.5, ligado: 0.88, torpe: 0.012,
				que: `${veces(18, '-:4')} | ${discurso(4)} | fa4:2*0.9 -:2`
			},
			{
				instrumento: caja, lado: 0.7, nivel: -33, eco: 0.6, torpe: 0.004,
				que: juntos(
					veces(3, PASO), 'x:1 x:.5*0.45 x:.5*0.6 x:.25*0.4 x:.25*0.45 x:.25*0.5 x:.25*0.55 x:1*0.8',
					veces(3, PASO), 'x:1 x:.5*0.45 x:.5*0.6 x:1*0.85 -:1',
					veces(6, 'x:1*0.7 x:.5*0.35 x:.5*0.45 x:1*0.6 x:.5*0.35 x:.5*0.5'),
					PASO, 'x:1 -:1 x:1*0.35 x:1',
					veces(2, '-:3 x:.5*0.4 x:.5*0.5'),
					veces(3, PASO), 'x:1 x:.5*0.45 x:.5*0.6 x:.25*0.4 x:.25*0.45 x:.25*0.5 x:.25*0.55 x:1*0.8',
					veces(3, PASO), 'x:1 x:.5*0.45 x:.5*0.6 x:1*0.85 -:1'
				)
			},
			{
				// Al firmar, el tampón y el papel.
				instrumento: bombo, lado: 0.52, nivel: -27, eco: 0.4, torpe: 0.006,
				que: juntos(BOMBO, 'x:2 x:1.5*0.7 x:.5*0.4', veces(6, '-:4'), 'x:2 x:2*0.7', 'x:2 x:1*0.45 x:1', veces(2, '-:4'), BOMBO, 'x:2*0.9 x:2*0.7')
			}
		]
	},

	/**
	 * El Gran Hotel: el trío del salón, piano, contrabajo y escobillas, en la forma de siempre: una parte, la misma, otra
	 * distinta y vuelta a la primera, ocho compases cada una. La melodía es un estante que se va llenando: el primer compás
	 * tiene una nota del motivo, re; el segundo, dos, re, la; luego, tres; luego, las cuatro. En el quinto ya no cabe, y el
	 * estante entero se muda a uno con el doble de sitio. La parte distinta es el ascensor: el bajo sube un piso por compás, el
	 * piano, con él, y al llegar arriba se paran los dos. Al final el estante lo lleva el bajo, de acorde en acorde, y el piano
	 * va devolviendo lo suyo: cuatro notas, tres, dos, una. Que es como empieza.
	 */
	p10: {
		nombre: 'p10_musica',
		subtitulo: 'música: trío de piano, contrabajo y escobillas',
		entradas: { base: 'música: contrabajo, escobillas y un piano que acompaña', melodia: 'entra la melodía del piano' },
		ritmo: { ppm: 120, pulsos: 4, compases: 32 },
		balanceo: 0.64,
		sala: { cola: 1.3, brillo: 1900 },
		voces: [
			{
				capa: 'melodia', instrumento: piano, lado: 0.6, abre: 0.05, nivel: -20.5, ligado: 0.98, torpe: 0.012,
				que: `
					re4:2 -:2 | re4:.5 la4:2 -:1.5 | re4:.5 la4:.5*0.9 mi4:2 -:1 | re4:.5 la4:.5*0.9 mi4:.5 fa4:2 -:.5 |
					re4:.5*0.9 la4:.5*0.8 mi4:.5*0.9 fa4:1.5*0.9 -:1 | sol4:.5 re5:.5*0.9 la4:.5 sib4:1.5 -:1 |
					la4:1.5*0.9 sol4:.5*0.7 mi4:1*0.8 do#4:1*0.7 | re4:2.5*0.8 -:1.5 |
					re5:1.5*0.9 -:.5 do5:.5*0.6 la4:.5*0.6 fa4:1*0.6 | re5:.5*0.9 la5:1.5*0.8 -:.5 fa5:.5*0.6 re5:.5*0.6 si4:.5*0.6 |
					re5:.5*0.9 la5:.5*0.8 mi5:1.5*0.9 re5:.5*0.6 sib4:.5*0.6 sol4:.5*0.6 | re5:.5*0.9 la5:.5*0.8 mi5:.5*0.9 fa5:1.5*0.9 -:1 |
					re5:.5*0.9 do5:.5*0.7 la4:1*0.8 fa4:.5*0.7 sol4:1.5*0.8 | sib4:1.5*0.9 sol4:.5*0.7 re5:1.5*0.9 sib4:.5*0.7 |
					do#5:1*0.9 la4:.5*0.7 sol4:.5*0.7 mi4:1*0.8 sol4:1*0.7 | fa4:2.5*0.8 -:1.5 |
					-:.5 re4:.5*0.6 fa4:.5*0.7 sib4:2*0.9 -:.5 | -:.5 mi4:.5*0.6 sol4:.5*0.7 do5:2*0.9 -:.5 |
					-:.5 fa4:.5*0.6 la4:.5*0.7 re5:2*0.9 -:.5 | -:.5 sol4:.5*0.6 sib4:.5*0.7 mi5:2*0.9 -:.5 |
					-:.5 la4:.5*0.6 do5:.5*0.7 fa5:2*0.9 -:.5 | -:.5 sib4:.5*0.6 re5:.5*0.7 sol5:2*0.9 -:.5 |
					-:.5 do5:.5*0.6 fa5:.5*0.7 la5:2.5*0.8 | -:2 sol4:.5*0.6 mi4:.5*0.6 do#4:1*0.6 |
					re4:.5*0.9 la4:.5*0.8 mi4:.5*0.9 fa4:1.5*0.9 -:1 | re4:.5*0.9 la4:.5*0.8 mi4:2*0.9 -:1 | re4:.5*0.9 la4:2*0.9 -:1.5 | re4:2.5*0.9 -:1.5 |
					-:1 re5:.5*0.8 do5:.5*0.7 la4:1*0.8 fa4:1*0.7 | sol4:1.5*0.8 sib4:.5*0.7 re5:2*0.8 |
					do#5:1.5*0.8 la4:.5*0.6 mi4:1*0.7 sol4:1*0.6 | la4:1.5*0.6 -:2.5`
			},
			{
				instrumento: piano, lado: 0.44, abre: 0.05, nivel: -25.5, eco: 1.1, ligado: 0.85, torpe: 0.01,
				que: juntos(
					deSalon('bcbacbad', 'fa3+la3+do4 fa3+la3+si3 mi3+sib3+re4 la3+do4+re4 fa3+la3+re4 sol3+sib3+re4 sol3+do#4 fa3+la3+do4'),
					deSalon('acbaabcd', 'fa3+la3+do4 fa3+la3+si3 mi3+sib3+re4 la3+do4+re4 fa3+la3+re4 sol3+sib3+re4 sol3+do#4 la3+re4'),
					deSalon('dddddddc', 'fa3+sib3 sol3+do4 la3+re4 sib3+mi4 la3+do4 sib3+re4 la3+do4 sol3+do#4'),
					deSalon('cbcbacac', 'la3+do4 fa3+si3 mi3+sib3 la3+do4 fa3+la3+re4 sol3+sib3+re4 sol3+do#4 sol3+do#4')
				)
			},
			{
				// A dos por compás, luego andando; en el ascensor, un piso por compás; y al final, el motivo entero en cada uno.
				instrumento: contrabajo, nivel: -21.5, eco: 0.3, ligado: 0.95,
				que: `
					re2:2 la1:1.5*0.9 re2:.5*0.6 | sol1:2 re2:1.5*0.9 sol1:.5*0.6 | do2:2 sol2:1.5*0.9 do2:.5*0.6 | fa2:2 do2:1*0.9 la1:1*0.8 |
					sib1:2 fa2:1*0.9 re2:1*0.8 | mi2:2 sib1:1*0.9 sol1:1*0.8 | la1:2 mi2:1*0.9 do#2:1*0.8 | re2:2 la1:1*0.9 do2:1*0.8 |
					re2:1 fa2:1*0.9 la2:1*0.9 fa2:1*0.8 | sol2:1 re2:1*0.9 sol1:1*0.9 si1:1*0.8 | do2:1 re2:1*0.9 mi2:1*0.9 sol2:1*0.8 | fa2:1 la2:1*0.9 do3:1*0.9 la2:1*0.8 |
					sib2:1 fa2:1*0.9 re2:1*0.9 fa2:1*0.8 | mi2:1 sol2:1*0.9 sib2:1*0.9 sol2:1*0.8 | la2:1 mi2:1*0.9 do#2:1*0.9 la1:1*0.8 | re2:1 la1:1*0.9 re2:1*0.9 la1:1*0.8 |
					sol1:2.5 sol1:.5*0.6 re2:1*0.8 | la1:2.5 la1:.5*0.6 mi2:1*0.8 | sib1:2.5 sib1:.5*0.6 fa2:1*0.8 | do2:2.5 do2:.5*0.6 sol2:1*0.8 |
					re2:2.5 re2:.5*0.6 la2:1*0.8 | mi2:2.5 mi2:.5*0.6 sib2:1*0.8 | fa2:3.5 -:.5 | la1:2.5*0.9 -:1.5 |
					${ESTANTE.replace(/(\w+) (\w+) (\w+) (\w+)/g, '$1:1 $2:1*0.9 $3:1*0.9 $4:1*0.9')} | mi2:1 sib2:1*0.9 sol2:1*0.9 re2:1*0.8 |
					la1:1 mi2:1*0.9 si1:1*0.9 do#2:1*0.9 | la1:1 mi2:1*0.8 la1:1*0.8 do#2:1*0.7`
			},
			{
				instrumento: barrido, lado: 0.38, nivel: -37, eco: 0.5, torpe: 0.012,
				que: `${veces(8, 'x:2 x:2*0.8')} | ${veces(8, 'x:1 x:1*0.8 x:1 x:1*0.8')} | ${veces(7, 'x:2 x:2*0.8')} | x:4*0.7 | ${veces(8, 'x:1 x:1*0.8 x:1 x:1*0.8')}`
			},
			{
				// El dos y el cuatro, con su corchea de antes. Con el ascensor parado se quedan solas.
				instrumento: toque, lado: 0.38, nivel: -32, eco: 0.5, torpe: 0.005,
				que: juntos(
					veces(3, '-:1 x:1 -:1 x:1 | -:1 x:1 -:.5 x:.5*0.5 x:1'), '-:1 x:1 -:1 x:1', '-:1 x:1 -:.5 x:.5*0.5 x:.5 x:.5*0.6',
					veces(3, 'x:1*0.5 x:.5 x:.5*0.5 x:1*0.5 x:.5 x:.5*0.5 | x:1*0.5 x:1 x:1*0.5 x:.5 x:.5*0.5'), 'x:1*0.5 x:.5 x:.5*0.5 x:1*0.5 x:.5 x:.5*0.5', 'x:1*0.5 x:1 x:.5*0.6 x:.5*0.7 x:1*0.8',
					veces(7, '-:3 x:.5*0.8 x:.5*0.5'), 'x:.5*0.8 x:.5*0.5 -:1 x:.5*0.7 x:.5*0.5 x:.5*0.8 x:.5',
					veces(3, 'x:1*0.5 x:.5 x:.5*0.5 x:1*0.5 x:.5 x:.5*0.5 | x:1*0.5 x:1 x:1*0.5 x:.5 x:.5*0.5'), 'x:1*0.5 x:.5 x:.5*0.5 x:1*0.5 x:1', 'x:1*0.5 x:1*0.8 -:1 x:1*0.6'
				)
			}
		]
	},

	/**
	 * Correos y Telégrafos: una telegrafista y unas cuerdas. El manipulador dice «HERRUMBRE» en morse, en semicorcheas justas, y
	 * en el compás que le sobra contestan de lejos con una R: «recibido». Los violines mandan las cuatro notas del motivo y los
	 * violonchelos las devuelven del revés, fa, mi, la, re: un telegrama que vuelve a quien lo mandó. Luego, al contrario. En
	 * fa mayor el manipulador descansa y la palabra la lleva la viola, en pizzicato. Al final, el que va y el que vuelve se
	 * cruzan por el camino, y resulta que encajan. El último acorde pide el primero.
	 */
	p11: {
		nombre: 'p11_musica',
		subtitulo: 'música: cuerdas y percusión con ritmo de morse',
		entradas: { base: 'música: percusión con ritmo de morse, viola y contrabajo', armonia: 'entran los violonchelos', melodia: 'entran los violines' },
		ritmo: { ppm: 90, pulsos: 4, compases: 24 },
		sala: { cola: 1.7, brillo: 1900 },
		voces: [
			{
				capa: 'melodia', instrumento: violines, lado: 0.32, nivel: -21.5, eco: 1.4, ligado: 1, torpe: 0.012,
				que: `
					re4:2 la4:2 | mi4:1 fa4:3*0.9 | -:4 | -:4 | sol4:1 re5:1.5 la4:.5*0.9 sib4:1 | la4:2*0.9 sol4:1*0.8 mi4:1*0.7 |
					-:4 | -:4 | sib4:3 la4:1*0.8 | re5:2 sol4:2*0.9 | fa4:2*0.9 la4:2 | sol4:2.5*0.8 -:1.5 |
					fa4:2 do5:2 | sol4:1 la4:3*0.9 | -:4 | -:4 | sib4:1 la4:1*0.8 sol4:1*0.8 re5:1 | do#5:2*0.9 la4:1*0.8 mi4:1*0.7 |
					re4:2 la4:2 | mi4:2 fa4:2 | sol4:2 re5:2 | la4:2 sib4:2 | fa4:2*0.9 re4:2*0.8 | mi4:2.5*0.7 -:1.5`
			},
			{
				capa: 'armonia', instrumento: violonchelos, lado: 0.68, nivel: -21.5, eco: 1.2, ligado: 1, torpe: 0.012,
				que: `
					-:4 | -:4 | fa3:3 mi3:1*0.8 | la3:2 re3:2*0.9 | re3:4*0.6 | do#3:2.5*0.7 -:1.5 |
					re3:2 la3:2 | mi3:1 fa3:3*0.9 | mi3:4*0.6 | re3:4*0.6 | la2:4*0.6 | mi3:2*0.8 do#3:2*0.7 |
					do3:4*0.6 | re3:4*0.6 | la3:2 sol3:2 | do4:2 fa3:2*0.9 | re3:4*0.7 | mi3:2*0.8 do#3:2*0.7 |
					fa3:2 mi3:2 | la3:2 re3:2 | sib3:2 la3:2 | re3:2 sol3:2 | re3:2*0.9 sib2:2*0.8 | do#3:2.5*0.7 -:1.5`
			},
			{
				// La misma palabra: los puntos abajo y las rayas, arriba.
				instrumento: viola, lado: 0.46, nivel: -24.5, eco: 1.1, ligado: 1.1, torpe: 0.006,
				que: juntos(
					veces(6, '-:4'),
					conAcordes('fa3+la3', 'sib3 sib3+re4', 'sol3+sib3 sol3+mi4', 'sol3+re4 sib3+re4', 'fa3+la3 la3+re4'),
					conAcordes('la3+do4', 'la3 la3+re4', 're4 fa3+re4', 'la3 la3+do4', 'sol3+sib3 sib3+re4'),
					conAcordes('la3', 'la3', 're4 sol3+re4', 'sol3+re4 re4', 'fa3+sib3 fa3+re4')
				)
			},
			{
				instrumento: contrabajo, nivel: -21.5, eco: 0.3, ligado: 0.95,
				que: `
					re2:2 la1:2*0.9 | do2:2 la1:2*0.9 | la1:2 do2:2*0.9 | sib1:2 fa2:2*0.9 | mi2:2 sib1:2*0.9 | la1:2 mi2:1*0.9 do#2:1*0.8 |
					re2:2 fa2:2*0.9 | sib1:2 fa2:2*0.9 | do2:2 sol2:2*0.9 | sol1:2 sib1:2*0.9 | la1:2 re2:2*0.9 | la1:2 do#2:1*0.8 mi2:1*0.8 |
					fa2:1.5 do2:.5*0.6 la1:2*0.9 | re2:1.5 la1:.5*0.6 re2:2*0.9 | sib1:1.5 fa2:.5*0.6 re2:2*0.9 | do2:1.5 do2:.5*0.6 la1:2*0.9 |
					sol1:1.5 re2:.5*0.6 sib1:2*0.9 | la1:2 mi2:1*0.9 do#2:1*0.8 |
					re2:2 la1:2*0.9 | do#2:2 re2:2*0.9 | sol1:2 re2:2*0.9 | fa2:2 sol2:2*0.9 | sib1:2 re2:2*0.9 | la1:2 mi2:1*0.8 la1:1*0.8`
			},
			{
				instrumento: manipulador, lado: 0.42, nivel: -27, eco: 0.7, torpe: 0.004,
				que: juntos(alTelegrafo('HERRUMBRE', 6), alTelegrafo('HERRUMBRE', 6), veces(6, '-:4'), alTelegrafo('HERRUMBRE', 6))
			},
			{
				// La otra punta de la línea.
				instrumento: manipulador, lado: 0.8, nivel: -34, eco: 2, torpe: 0.004,
				que: juntos(veces(5, '-:4'), alTelegrafo('R', 1), veces(5, '-:4'), alTelegrafo('R', 1), veces(11, '-:4'), alTelegrafo('R', 1))
			},
			{
				instrumento: barrido, lado: 0.42, nivel: -38, eco: 0.5, torpe: 0.012,
				que: juntos(veces(12, 'x:2 x:2*0.8'), veces(6, 'x:1 x:1*0.8 x:1 x:1*0.8'), veces(6, 'x:2 x:2*0.8'))
			}
		]
	},

	/**
	 * El Barrio de los Gremios: tres yunques, una maza y un fuelle, y dos instrumentos que aprenden el oficio. El motivo entra en un
	 * molde, el de la forja: uno, dos cortos y uno que se queda. Lo enseñan los yunques, y luego lo llenan el trombón, desde
	 * sol, y el clarinete, desde fa: el mismo molde con otras notas y otra voz. Después los tres herreros dan por turnos en el
	 * mismo hierro. Y al final las cuatro notas las toca cada una uno distinto: para tocarlas basta con saber.
	 */
	p12: {
		nombre: 'p12_musica',
		subtitulo: 'música: yunques afinados, fuelle y maza de fragua',
		entradas: { base: 'música: fuelle, maza de fragua y contrabajo', armonia: 'entran los yunques', melodia: 'entra el yunque del maestro' },
		ritmo: { ppm: 75, pulsos: 4, compases: 20 },
		sala: { cola: 1.5, brillo: 1700 },
		voces: [
			{
				// El maestro, a la derecha.
				capa: 'melodia', instrumento: yunque, lado: 0.64, nivel: -21, eco: 1, torpe: 0.006,
				que: `
					${molde('re4 la4 mi4 fa4')} | -:2 ${rebote('la4')} | ${molde('sib4 fa5 do5 re5', 0.85)} | -:2 ${rebote('mi4')} |
					-:4 | -:2 ${rebote('sib4', 0.8)} | -:4 | -:2 ${rebote('fa4', 0.8)} |
					-:4 | -:2 ${rebote('do5', 0.75)} | -:3 la4:.5*0.6 re5:.5*0.5 | -:2 ${rebote('sib4', 0.8)} |
					${A_TRES[0][0]} | ${A_TRES[1][0]} | ${A_TRES[2][0]} | sol4:1.5*0.9 sol4:1.5*0.7 -:1 |
					re4:1 -:3 | -:2 ${rebote('la4', 0.8)} | sol4:1*0.9 -:3 | -:4`
			},
			{
				// Un oficial, a la izquierda.
				capa: 'armonia', instrumento: yunque, lado: 0.3, nivel: -23.5, eco: 1, torpe: 0.007,
				que: `
					-:4 | re4:1*0.8 -:.5 re4:.5*0.5 -:2 | -:4 | la3:1*0.8 -:.5 la3:.5*0.5 -:2 |
					re4:1*0.8 -:.5 re4:.5*0.5 -:2 | -:1 mi4:.5*0.7 mi4:.5*0.5 -:2 | do4:1*0.8 -:.5 do4:.5*0.5 -:2 | -:1 re4:.5*0.7 re4:.5*0.5 -:2 |
					do4:1*0.8 -:.5 do4:.5*0.5 -:2 | -:1 sol4:.5*0.7 sol4:.5*0.5 -:2 | re4:1*0.8 -:.5 re4:.5*0.5 -:2 | -:1 re4:.5*0.7 re4:.5*0.5 -:2 |
					${A_TRES[0][1]} | ${A_TRES[1][1]} | ${A_TRES[2][1]} | -:.5 mi4:1.5*0.75 mi4:1*0.6 -:1 |
					-:4 | re4:1*0.7 -:.5 re4:.5*0.45 -:2 | -:4 | la3:1*0.7 -:.5 la3:.5*0.45 -:2`
			},
			{
				// Y el tercero, en medio, que solo entra cuando el hierro es de los tres.
				capa: 'armonia', instrumento: yunque, lado: 0.47, nivel: -23.5, eco: 1, torpe: 0.007,
				que: `
					${veces(12, '-:4')} |
					${A_TRES[0][2]} | ${A_TRES[1][2]} | ${A_TRES[2][2]} | -:1 do#4:1.5*0.75 -:1.5 |
					-:3 fa4:1*0.9 | -:4 | -:3 sib3:1*0.9 | -:4`
			},
			{
				capa: 'armonia', instrumento: trombon, lado: 0.4, nivel: -21.5, eco: 1.4, ligado: 0.97, torpe: 0.012,
				que: `
					${veces(4, '-:4')} |
					${molde('sol3 re4 la3 sib3')} | sib3:1.5*0.8 sol3:.5*0.7 mi3:2*0.8 | ${molde('fa3 do4 sol3 la3')} | sib3:2*0.8 la3:1*0.7 sol3:1*0.7 |
					${veces(4, '-:4')} |
					re3:3*0.8 fa3:1*0.7 | la3:3*0.8 fa3:1*0.7 | sib3:2*0.8 sol3:2*0.8 | la3:3*0.8 -:1 |
					-:1 la3:1 -:2 | fa3:3*0.7 re3:1*0.6 | -:1 re4:1*0.9 -:2 | sol3:2*0.7 mi3:1*0.7 -:1`
			},
			{
				capa: 'melodia', instrumento: clarinete, lado: 0.7, nivel: -22.5, eco: 1.4, ligado: 0.97, torpe: 0.012,
				que: `
					${veces(8, '-:4')} |
					${molde('fa4 do5 sol4 la4')} | ${molde('do4 sol4 re4 mi4', 0.95)} | la4:2*0.9 fa4:1*0.8 re4:1*0.8 | sol4:1.5*0.85 fa4:.5*0.7 re4:2*0.8 |
					${veces(4, '-:4')} |
					-:2 mi4:1 -:1 | -:4 | -:2 la4:1*0.9 -:1 | mi4:2*0.7 do#4:1*0.6 -:1`
			},
			{
				// El rescoldo: dos notas que se quedan debajo y casi no se notan.
				instrumento: violonchelos, lado: 0.56, abre: 0.06, nivel: -27.5, eco: 1.2, ligado: 0.98, torpe: 0.015,
				que: `
					re3+la3:4*0.7 | do3+la3:4*0.7 | re3+fa3:4*0.7 | mi3+sol3:4*0.7 |
					re3+sol3:4*0.8 | do3+sib3:4*0.8 | do3+la3:4*0.8 | re3+fa3:4*0.8 |
					do3+la3:4*0.8 | do3+sol3:4*0.8 | re3+fa3:4*0.8 | re3+sib3:4*0.8 |
					re3+sib2:4*0.8 | do3+la2:4*0.8 | re3+sol3:4*0.8 | mi3+sol3:4*0.8 |
					re3+la3:4*0.7 | re3+fa3:4*0.7 | re3+sol3:4*0.7 | mi3+sol3:3*0.7 -:1`
			},
			{
				instrumento: contrabajo, nivel: -22, eco: 0.3, ligado: 0.93,
				que: `
					re2:1.5 re2:.5*0.6 la1:2*0.9 | do2:1.5 do2:.5*0.6 la1:2*0.9 | sib1:1.5 sib1:.5*0.6 fa2:2*0.9 | la1:1.5 la1:.5*0.6 mi2:1*0.9 do#2:1*0.8 |
					sol1:1.5 sol1:.5*0.6 re2:2*0.9 | do2:1.5 do2:.5*0.6 sol2:1*0.9 mi2:1*0.8 | fa2:1.5 fa2:.5*0.6 do2:2*0.9 | sib1:1.5 sib1:.5*0.6 re2:1*0.9 sib1:1*0.8 |
					fa2:1.5 fa2:.5*0.6 do2:2*0.9 | mi2:1.5 mi2:.5*0.6 do2:2*0.9 | re2:1.5 re2:.5*0.6 la1:2*0.9 | sol1:1.5 sol1:.5*0.6 re2:1*0.9 sol2:1*0.8 |
					sib1:1.5 sib1:.5*0.6 fa2:2*0.9 | la1:1.5 la1:.5*0.6 do2:2*0.9 | sol1:1.5 sol1:.5*0.6 re2:2*0.9 | la1:1.5 la1:.5*0.6 mi2:1*0.9 do#2:1*0.8 |
					re2:2 la1:2*0.9 | sib1:2 fa2:2*0.9 | sol1:2 re2:2*0.9 | la1:2 mi2:1*0.8 la1:1*0.7`
			},
			{
				// El golpe grande, y otro más flojo a la vuelta. Al final, uno por compás.
				instrumento: maza, lado: 0.5, nivel: -25.5, eco: 0.6, torpe: 0.006,
				que: `${veces(4, 'x:2 x:2*0.55')} | ${veces(8, 'x:1.5 x:.5*0.4 x:2*0.7')} | ${veces(4, 'x:1.5 x:1.5*0.7 x:1*0.6')} | ${veces(4, 'x:2.5 x:1.5*0.5')}`
			},
			{
				// Aprieta en medio compás y se llena en el otro medio: a tres segundos la vuelta, como quien respira.
				instrumento: fuelle, lado: 0.34, nivel: -33, eco: 0.6, torpe: 0.015,
				que: `${veces(20, 'x:2.5 x:1.5*0.45')}`
			}
		]
	},

	/**
	 * La Torre del Reloj: una celesta dentro de un reloj. El tic y el tac van a un golpe por segundo, tres corcheas cada uno, y las
	 * cuatro notas del motivo son tres dientes y el que encaja: re, la, mi, y fa cae en el golpe. Cada frase va dentro de una nota
	 * larga de los violonchelos: empieza después y se calla antes. En la segunda parte son dos las que la sostienen, una más corta, y
	 * la frase acaba con la corta. En la tercera, los violines tienen un la que no se mueve en cuatro compases, como un rótulo en la
	 * pared, y debajo giran dos ruedas: una da el motivo, tres notas por compás, y tarda cuatro en volver a encajar. Al final, el
	 * carillón da los cuartos con las mismas notas en otro orden. La última vez solo se oyen tres: la cuarta la pone la vuelta.
	 */
	p13: {
		nombre: 'p13_musica',
		subtitulo: 'música: una celesta sobre el tictac de la torre',
		entradas: { base: 'música: el tictac de la torre, con violonchelos', armonia: 'entran los violines', melodia: 'entra la celesta' },
		ritmo: { ppm: 180, pulsos: 12, compases: 16 },
		sala: { cola: 2.3, brillo: 1900 },
		voces: [
			{
				capa: 'melodia', instrumento: celesta, lado: 0.6, abre: 0.05, nivel: -20.5, eco: 1.3, ligado: 1.1, torpe: 0.007,
				que: `
					-:3 re5:1 la5:1*0.9 mi5:1*0.95 fa5:3 -:3 | -:5 la5:1*0.7 sol5:1*0.7 re5:2*0.75 -:3 |
					-:3 sol5:1 re6:1*0.85 la5:1*0.9 sib5:3*0.95 -:3 | -:5 sol5:1*0.7 mi5:1*0.7 do#5:2*0.75 -:3 |
					-:2 fa5:1*0.9 do6:1*0.85 sol5:1*0.9 la5:2.5 -:4.5 | -:2 mi5:1*0.8 sol5:1*0.75 do6:1*0.8 sol5:2.5*0.85 -:4.5 |
					-:2 sib5:1*0.9 fa6:1*0.75 do6:1*0.85 re6:2.5*0.9 -:4.5 | -:2 la5:1*0.8 sol5:1*0.75 mi5:1*0.75 do#5:2.5*0.8 -:4.5 |
					re5:4 la5:4*0.9 mi5:4*0.95 | fa5:4 re5:4*0.9 la5:4*0.9 | mi5:4*0.95 fa5:4 re5:4*0.9 | la5:4*0.9 mi5:4*0.9 fa5:4*0.9 |
					-:7 re6:1*0.5 la5:1*0.55 -:3 | -:7 fa5:1*0.55 re6:1*0.5 -:3 | -:7 mi5:1*0.55 sol5:1*0.5 -:3 |
					-:6 re5:1*0.9 la5:1*0.8 mi5:1*0.85 -:3`
			},
			{
				// La rueda pequeña: tres dientes por cada golpe, y encaja en todos.
				capa: 'armonia', instrumento: celesta, lado: 0.42, abre: 0.06, nivel: -28.5, eco: 1.1, ligado: 1, torpe: 0.006,
				que: `
					${veces(8, '-:12')} |
					${juntos(...['sib3 re4 fa4', 'la3 do4 fa4', 'sol3 sib3 re4', 'la3 do#4 sol4'].map((a) => arpegio(a, '012012012012', 1)))} |
					${veces(4, '-:12')}`
			},
			{
				// Lo que dura cada cosa. Aquí manda esta voz: las frases de arriba caben dentro de sus notas.
				instrumento: violonchelos, lado: 0.4, abre: 0.05, nivel: -24.5, eco: 1.2, ligado: 1, torpe: 0.012,
				que: `
					re3+la3:11 -:1 | sib2+fa3:11 -:1 | sol2+re3:11 -:1 | la2+mi3:11 -:1 |
					fa3:11 -:1 | mi3:11 -:1 | re3:11 -:1 | la2+mi3:11 -:1 |
					sib2+fa3:12*0.8 | do3+fa3:12*0.8 | sol2+re3:12*0.8 | la2+mi3:12*0.8 |
					re3+la3:12*0.8 | la2+fa3:6*0.8 sib2+fa3:6*0.8 | sol2+fa3:6*0.8 la2+mi3:6*0.8 | la2+sol3:9*0.8 -:3`
			},
			{
				// La otra, la que se acaba antes. Y luego, el la que no se acaba.
				capa: 'armonia', instrumento: violines, lado: 0.7, abre: 0.04, nivel: -27, eco: 1.3, ligado: 1, torpe: 0.012,
				que: `
					${veces(4, '-:12')} |
					la4:8 -:4 | sol4:8 -:4 | fa4:8 -:4 | sol4:8 -:4 |
					${veces(4, 'la4:12*0.7')} |
					${veces(4, '-:12')}`
			},
			{
				instrumento: contrabajo, nivel: -22.5, eco: 0.3, ligado: 0.95, torpe: 0.008,
				que: `
					re2:6 la1:6*0.8 | sib1:6 fa2:6*0.8 | sol1:6 re2:6*0.8 | la1:6 mi2:6*0.8 |
					fa2:4 do2:4*0.8 la1:4*0.8 | mi2:4 sol2:4*0.8 do2:4*0.8 | sib1:4 fa2:4*0.8 re2:4*0.8 | la1:4 mi2:4*0.8 do#2:4*0.8 |
					sib1:6 fa2:6*0.8 | la1:6 fa2:6*0.8 | sol1:6 re2:6*0.8 | la1:6 mi2:6*0.8 |
					re2:6 la1:6*0.8 | fa2:6 sib1:6*0.9 | sol1:6 la1:6*0.9 | la1:6 mi2:3*0.8 do#2:3*0.7`
			},
			{
				capa: 'melodia', instrumento: carillon, lado: 0.52, nivel: -21.5, eco: 1.5, ligado: 1.15, torpe: 0.008,
				que: `
					${veces(12, '-:12')} |
					re4:3 la4:3*0.9 mi4:3*0.9 fa4:3*0.95 | mi4:3 fa4:3*0.9 re4:3*0.9 la4:3*0.95 | fa4:3 re4:3*0.9 la4:3*0.9 mi4:3*0.95 | la3:6*0.9 -:6`
			},
			{ instrumento: ticDeTorre, lado: 0.5, nivel: -26.5, eco: 0.7, torpe: 0.002, que: veces(16, 'x:6 x:6*0.92') },
			{ instrumento: tacDeTorre, lado: 0.5, nivel: -27.5, eco: 0.7, torpe: 0.002, que: veces(16, '-:3 x:6 x:3*0.92') }
		]
	},

	/**
	 * La Maqueta: un vibráfono que ensaya. Las cuatro notas del motivo van en compases de diez, dos, tres, dos y tres, y al principio
	 * no salen: primero, una; vuelta a empezar, y dos; luego, tres, y a la cuarta, enteras. En la segunda parte otro vibráfono las
	 * repite medio compás después. En la tercera se pasan tres ensayos a la vez, cada uno a su paso: una nota cada cuatro corcheas,
	 * cada cinco y cada diez, y ninguno espera a otro. En la última salen despacio, y el final se queda en la pregunta. Debajo, las
	 * mismas diez corcheas de principio a fin, y al acabar cada parte alguien borra la pizarra.
	 */
	p14: {
		nombre: 'p14_musica',
		subtitulo: 'música: un vibráfono que ensaya las mismas cuatro notas',
		entradas: { base: 'música: un vibráfono que no para', armonia: 'entran otros dos vibráfonos', melodia: 'entra el vibráfono de la melodía' },
		ritmo: { ppm: 150, pulsos: 10, compases: 16 },
		sala: { cola: 2.6, brillo: 1700 },
		voces: [
			{
				capa: 'melodia', instrumento: vibrafono, lado: 0.62, abre: 0.05, nivel: -21.5, eco: 1.4, torpe: 0.007,
				que: `
					re5:5 -:5 | re5:2 la5:5*0.9 -:3 | re5:2 la5:3*0.9 mi5:4*0.95 -:1 | re5:2 la5:3*0.9 mi5:2*0.95 fa5:3 |
					re5:2 la5:3*0.9 mi5:2*0.95 fa5:3 | -:10 | do5:2*0.9 sol5:3*0.85 re5:2*0.85 mi5:3*0.9 | -:10 |
					fa5:4*0.8 re5:4*0.75 la5:2*0.75 | -:2 mi5:4*0.8 fa5:4*0.8 | re5:4*0.8 la5:4*0.75 mi5:2*0.75 | -:2 fa5:4*0.8 re5:4*0.7 |
					re5:4 la5:6*0.9 | mi5:4*0.95 fa5:6 | re5:4*0.9 sol5:6*0.8 | mi5:5*0.85 do#5:5*0.75`
			},
			{
				// El otro vibráfono: contesta, y luego se pone a lo suyo.
				capa: 'armonia', instrumento: vibrafono, lado: 0.4, abre: 0.05, nivel: -24, eco: 1.4, torpe: 0.008,
				que: `
					${veces(4, '-:10')} |
					-:5 re4:2 la4:3*0.9 | mi4:2*0.95 fa4:3 -:5 | -:5 do4:2 sol4:3*0.9 | re4:2*0.95 mi4:3 -:5 |
					la4:5*0.9 mi4:5*0.9 | fa4:5*0.9 re4:5*0.85 | la4:5*0.9 mi4:5*0.9 | fa4:5*0.9 re4:5*0.85 |
					${veces(4, '-:10')}`
			},
			{
				// El tercero, con el arco: el motivo entero le dura toda la tercera parte.
				capa: 'armonia', instrumento: vibrafonoConArco, lado: 0.54, nivel: -26, eco: 1.6, ligado: 0.96, torpe: 0.015,
				que: `
					${veces(4, '-:10')} |
					do5:10*0.7 | do5:10*0.6 | sol4:10*0.7 | sol4:10*0.6 |
					re4:10 | la4:10*0.9 | mi4:10*0.95 | fa4:10 |
					la4:10*0.8 | sib4:10*0.8 | la4:10*0.75 | sol4:10*0.7`
			},
			{
				instrumento: vibrafono, lado: 0.36, abre: 0.06, nivel: -26.5, eco: 1, torpe: 0.006,
				que: quintillos([
					'la3 re4 fa4', 'la3 re4 sol4', 'sib3 re4 fa4', 'sib3 re4 la4', 'la3 do4 fa4', 'la3 do4 sol4', 'sol3 do4 re4', 'la3 do4 sol4',
					'sib3 re4 sol4', 'la3 do4 sol4', 'sol3 do4 re4', 'sib3 re4 la4', 'la3 re4 fa4', 'sol3 sib3 re4', 'la3 re4 sol4', 'la3 do#4 sol4'
				])
			},
			{
				instrumento: contrabajo, nivel: -23, eco: 0.3, ligado: 0.95,
				que: `
					re2:5 la2:5*0.7 | re2:5 la1:5*0.75 | sib1:5 fa2:5*0.7 | sib1:5 re2:5*0.7 |
					fa2:5 do2:5*0.75 | fa2:5 la1:5*0.75 | do2:5 sol2:5*0.7 | la1:5 mi2:5*0.7 |
					sol1:5 re2:5*0.7 | fa2:5 do2:5*0.75 | do2:5 mi2:5*0.7 | sib1:5 fa2:5*0.7 |
					re2:5 la1:5*0.75 | sol1:5 sib1:5*0.75 | la1:5 mi2:5*0.7 | la1:5 do#2:5*0.75`
			},
			{ instrumento: barrido, lado: 0.7, nivel: -34, eco: 0.9, torpe: 0.012, que: veces(4, '-:10 | -:10 | -:10 | -:7 x:1.5 x:1.5*0.8') }
		]
	},

	/**
	 * La Conservera: una máquina que hace siempre lo mismo. Al principio arranca la cinta, una marimba que no para, y otra pone encima
	 * las cuatro notas del motivo; las latas contestan con las mismas, ya etiquetadas. En la segunda parte pasan de una en una: cada
	 * nota del motivo recorre las tres estaciones antes de que entre la siguiente. En la tercera hay quien retira: la cinta sale con
	 * huecos y del motivo solo llegan la mitad de las notas. En la última el trombón recoge, y las cuatro van juntas por fin; pero se
	 * queda en la dominante, y la cinta vuelve a arrancar.
	 */
	p15: {
		nombre: 'p15_musica',
		subtitulo: 'música: una marimba que no para y latas afinadas',
		entradas: { base: 'música: una marimba que no para', armonia: 'entran las latas', melodia: 'entra la marimba de la melodía' },
		ritmo: { ppm: 90, pulsos: 6, compases: 16 },
		sala: { cola: 1.6, brillo: 1700 },
		voces: [
			{
				// La cinta. En la segunda parte calla: ahí la marcha la llevan las estaciones.
				instrumento: marimba, lado: 0.46, abre: 0.05, nivel: -25, eco: 0.8, ligado: 1, torpe: 0.004,
				que: `
					${enMarcha(['re3 la3 re4', 'fa3 sib3 re4', 'fa3 la3 do4', 'mi3 sol3 do4'])} |
					${veces(4, '-:6')} |
					${enMarcha(['fa3 sib3 re4', 'fa3 la3 do4', 'fa3 sib3 re4', 'mi3 sol3 do#4'], '0--0-20-1-0-')} |
					${enMarcha(['re3 la3 re4', 'fa3 sib3 re4', 're3 sol3 re4', 'mi3 sol3 do#4'])}`
			},
			{
				// Quien pone las latas, a la izquierda. Es la primera estación.
				capa: 'melodia', instrumento: marimba, lado: 0.32, abre: 0.05, nivel: -21.5, eco: 1.1, ligado: 1.05, torpe: 0.005,
				que: `
					re4:1.5 la4:1.5*0.9 mi4:1*0.95 fa4:2 | -:6 | fa4:1.5*0.95 do5:1.5*0.85 sol4:1*0.9 la4:2*0.95 | -:6 |
					${porEstaciones(0, 're4 la4 mi4 fa4', 'sol3 re4 la3 sib3', 'do4 sol4 re4 mi4', 'fa3 do4 sol3 la3')} |
					-:1.5 la4:1.5*0.85 -:1 fa4:2*0.9 | -:1.5 do5:1.5*0.8 -:1 la4:2*0.85 | sol4:1.5*0.85 -:1.5 la4:1*0.8 -:2 | -:4 mi4:1*0.75 do#4:1*0.7 |
					${veces(3, '-:6')} | -:3 mi4:1.5*0.7 la4:1.5*0.65`
			},
			{
				// La segunda, en medio: a cada una le cambia la nota, siempre igual, una tercera más arriba.
				capa: 'armonia', instrumento: marimba, lado: 0.52, abre: 0.05, nivel: -24.5, eco: 1, ligado: 1, torpe: 0.005,
				que: `
					${veces(4, '-:6')} |
					${porEstaciones(1, 'fa4 do5 sol4 la4', 'sib3 fa4 do4 re4', 'mi4 sib4 fa4 sol4', 'la3 mi4 sib3 do4')} |
					${veces(8, '-:6')}`
			},
			{
				// Y las latas, a la derecha, que son las que llegan al final.
				capa: 'armonia', instrumento: lata, lado: 0.7, abre: 0.05, nivel: -24, eco: 1.3, ligado: 1.1, torpe: 0.005,
				que: `
					-:6 | sib4:1.5*0.9 fa5:1.5*0.8 do5:1*0.85 re5:2*0.9 | -:6 | do5:1.5*0.9 sol5:1.5*0.75 re5:1*0.85 mi5:2*0.85 |
					${porEstaciones(2, 're5 la5 mi5 fa5', 'sol4 re5 la4 sib4', 'do5 sol5 re5 mi5', 'fa4 do5 sol4 la4')} |
					-:4.5 re5:.5*0.6 fa5:1*0.6 | -:6 | -:4.5 sib4:.5*0.6 re5:1*0.6 | -:6 |
					re5:1.5*0.85 la5:1.5*0.7 mi5:1*0.8 fa5:2*0.85 | -:6 | sol4:1.5*0.85 re5:1.5*0.75 la4:1*0.8 sib4:2*0.85 | -:6`
			},
			{
				// Quien recoge. Primero solo se le oye esperar.
				capa: 'melodia', instrumento: trombon, lado: 0.42, nivel: -22.5, eco: 1.4, ligado: 0.97, torpe: 0.012,
				que: `
					${veces(8, '-:6')} |
					re3:4*0.65 fa3:2*0.6 | do3:6*0.6 | sib2:4*0.65 re3:2*0.6 | do#3:4*0.65 -:2 |
					re3:1.5 la3:1.5*0.95 mi3:1*0.95 fa3:2 | re4:3*0.9 do4:1.5*0.8 sib3:1.5*0.8 |
					sol3:1.5*0.9 re4:1.5*0.9 la3:1*0.85 sib3:2*0.9 | la3:3*0.85 sol3:1.5*0.75 mi3:1.5*0.65`
			},
			{
				instrumento: contrabajo, nivel: -22.5, eco: 0.3, ligado: 0.95, torpe: 0.006,
				que: `
					${juntos(...['re2 la1', 'sib1 fa2', 'fa2 do2', 'mi2 sol2'].map(paso))} |
					re2:3 la2:3*0.7 | sol1:3 re2:3*0.75 | do2:3 sol2:3*0.7 | fa2:3 la1:3*0.75 |
					sib1:3 fa2:3*0.7 | la1:3 fa2:3*0.7 | sol1:3 re2:3*0.75 | la1:3 mi2:3*0.7 |
					${juntos(...['re2 la1', 'sib1 fa2', 'sol1 sib1', 'la1 mi2'].map(paso))}`
			},
			{
				instrumento: rodillo, lado: 0.38, nivel: -32, eco: 0.7, torpe: 0.003,
				que: `
					${veces(4, 'x:1.5 x:1.5*0.7 x:1*0.8 x:1*0.6 x:1*0.65')} | ${veces(4, 'x:1.5 x:1.5*0.75 x:1.5*0.8 x:1.5*0.75')} |
					${veces(4, 'x:1.5 x:1.5*0.7 x:1*0.8 x:1*0.6 x:1*0.65')} | ${veces(4, 'x:1.5 x:1.5*0.7 x:1*0.8 x:1*0.6 x:1*0.65')}`
			},
			{ instrumento: bombo, nivel: -30, eco: 0.5, torpe: 0.004, que: `${veces(4, '-:6')} | ${veces(4, 'x:3 x:3*0.65')} | ${veces(4, '-:6')} | ${veces(4, 'x:3 x:3*0.65')}` },
			{ instrumento: bufido, lado: 0.74, nivel: -36, eco: 1.2, torpe: 0.01, que: veces(8, '-:6 | -:4.5 x:1.5') }
		]
	},

	/**
	 * El Banco Central: el tema entero, como canción de treinta y dos compases, y por fin con toda la orquesta. Lo dicen los saxos con
	 * la melodía de la portada, luego lo cogen las trompetas y contestan los saxos. En medio, el motivo se marca como en un dial,
	 * número a número: uno los trombones, otro los saxos, otro las trompetas, y el cuarto, todos. Lo hacen cuatro veces, y a la última
	 * se quedan esperando. Vuelven a decirlo todos juntos, los trombones lo repiten detrás, y al final queda el bajo solo.
	 */
	banco: {
		nombre: 'banco_musica',
		subtitulo: 'música: big band, con saxos, trompetas y trombones',
		entradas: { base: 'música: piano, guitarra, contrabajo y escobillas', armonia: 'entran los trombones', melodia: 'entran los saxos y las trompetas' },
		ritmo: { ppm: 120, pulsos: 4, compases: 32 },
		balanceo: 0.63,
		sala: { cola: 1.6, brillo: 1900 },
		voces: [
			{
				capa: 'melodia', instrumento: saxo, lado: 0.34, abre: 0.05, nivel: -21, eco: 1.2, ligado: 0.96, torpe: 0.01,
				que: `
					${enOctavas(`
					-:1 re4:.5 la4:.5 mi4:.5 fa4:1.5 | -:1.5 la4:.5*0.8 sol4:1*0.9 mi4:1*0.8 | -:1 re4:.5 la4:.5 mi4:.5 fa4:1.5 | -:1 sol4:.5*0.9 fa4:.5*0.8 mi4:1*0.9 do#4:1*0.8 |
					-:1 sol4:.5 re5:.5 la4:.5 sib4:1.5 | -:1.5 sib4:.5*0.8 la4:1*0.9 sol4:1*0.8 | -:1 fa4:.5 do5:.5 sol4:.5 la4:1.5 | -:1 re4:.5*0.8 mi4:.5*0.8 sol4:1*0.8 sib4:1*0.7`)} |
					-:4 | -:1 mi4+la4:.5*0.7 mi4+sol4:1*0.75 do4+mi4:.5*0.6 -:1 | -:4 | -:3 sib3+do#4+mi4:1*0.6 |
					-:4 | -:1 sol4+sib4:.5*0.7 mi4+la4:1*0.75 mi4+sol4:.5*0.6 -:1 | -:4 | -:3 sib3+do#4+mi4:1*0.6 |
					-:2 fa4+la4+do5:1.5*0.75 -:.5 | -:2 la3+do4+fa4+la4:2*0.85 | -:2 sol4+sib4+re5:1.5*0.75 -:.5 | -:2 sib3+re4+sol4+sib4:2*0.85 |
					-:2 la4+do5+mi5:1.5*0.75 -:.5 | -:2 do4+mi4+sol4+do5:2*0.85 | -:2 re4+fa4+la4:1.5*0.75 -:.5 | -:2 sol3+do#4+fa4:2*0.8 |
					fa3+la3+re4:.5 do4+fa4+la4:1 sol3+do#4+mi4:.5*0.9 la3+re4+fa4:2 | -:4 | sib3+re4+sol4:.5 fa4+sib4+re5:1 do4+fa#4+la4:.5*0.9 re4+sol4+sib4:2 | -:4 |
					la3+do4+fa4:.5 fa4+la4+do5:1 sib3+mi4+sol4:.5*0.9 do4+fa4+la4:2 | re4+sol4+sib4:1.5*0.9 sib3+mi4+sol4:.5*0.7 sol3+do#4+mi4:1*0.8 mi3+sib3+do#4:1*0.7 | -:4 | -:4`
			},
			{
				capa: 'melodia', instrumento: trompeta, lado: 0.64, abre: 0.05, nivel: -23, eco: 1.5, ligado: 0.95, torpe: 0.01,
				que: `
					${veces(8, '-:4')} |
					re4:.5 la4:1 mi4:.5*0.9 fa4:2 | -:4 | re4:.5 la4:1 mi4:.5*0.9 fa4:1 sol4:.5*0.8 la4:.5*0.7 | sol4:1.5*0.9 mi4:.5*0.7 do#4:1*0.8 -:1 |
					sol4:.5 re5:1 la4:.5*0.9 sib4:2 | -:4 | fa4:.5 do5:1 sol4:.5*0.9 la4:1 do5:1*0.7 | sib4:1.5*0.9 sol4:.5*0.7 mi4:1*0.8 -:1 |
					-:4 | sib3+mi4+sol4:1.5*0.75 -:.5 do4+fa4+la4:2*0.9 | -:4 | do4+fa#4+la4:1.5*0.75 -:.5 re4+sol4+sib4:2*0.9 |
					-:4 | re4+fa4+si4:1.5*0.75 -:.5 mi4+sol4+do5:2*0.9 | -:4 | sol3+do#4+mi4:1.5*0.75 -:.5 sol3+do#4+fa4:2*0.85 |
					re4:.5 la4:1 mi4:.5*0.9 fa4:2 | -:4 | sol4:.5 re5:1 la4:.5*0.9 sib4:2 | -:4 |
					fa4:.5 do5:1 sol4:.5*0.9 la4:2 | sib4:1.5*0.9 sol4:.5*0.7 mi4:1*0.8 do#4:1*0.7 | -:4 | -:4`
			},
			{
				// Primero solo puntúan. Debajo de las trompetas se quedan, y al final repiten lo que dicen los demás.
				capa: 'armonia', instrumento: trombon, lado: 0.5, abre: 0.05, nivel: -23, eco: 1.3, ligado: 0.95, torpe: 0.012,
				que: `
					-:3 fa3+la3+do4:.5*0.7 -:.5 | mi3+sol3+do4:1.5*0.7 -:2.5 | -:3 fa3+sib3+re4:.5*0.7 -:.5 | sol3+sib3+do#4:1.5*0.7 -:2.5 |
					-:3 re3+sol3+sib3:.5*0.7 -:.5 | mi3+sib3+re4:1.5*0.7 -:2.5 | -:3 fa3+la3+do4:.5*0.7 -:.5 | sol3+sib3+re4:1.5*0.7 -:.5 sol3+sib3+do#4:1*0.7 -:1 |
					re3+fa3+do4:4*0.55 | mi3+sol3+do4:4*0.55 | re3+fa3+sib3:4*0.55 | do#3+sol3+sib3:4*0.55 |
					re3+sol3+sib3:4*0.55 | mi3+sib3+re4:4*0.55 | fa3+la3+do4:4*0.55 | re3+sol3+sib3:2*0.55 do#3+sol3+sib3:2*0.55 |
					sib2+re3+fa3:1.5*0.75 -:2.5 | -:2 do3+fa3+la3:2*0.85 | sib2+re3+sol3:1.5*0.75 -:2.5 | -:2 re3+sol3+sib3:2*0.85 |
					do3+fa3+la3:1.5*0.75 -:2.5 | -:2 do3+mi3+sol3:2*0.85 | fa3+sib3+re4:1.5*0.75 -:2.5 | -:2 do#3+fa3+sol3:2*0.8 |
					-:2 re3+la3:2*0.65 | re3:.5*0.9 la3:1*0.95 mi3:.5*0.85 fa3:2*0.9 | -:2 re3+sol3:2*0.65 | sol3:.5*0.9 re4:1*0.95 la3:.5*0.85 sib3:2*0.9 |
					-:2 do3+fa3:2*0.65 | re3+sol3:2*0.65 do#3+sol3:2*0.6 | -:4 | -:4`
			},
			{
				instrumento: piano, lado: 0.6, abre: 0.05, nivel: -26.5, eco: 1, ligado: 0.9, torpe: 0.012,
				que: `
					${deSalon('bcbcbcbc', 'fa3+la3+do4 mi3+la3+do4 fa3+sib3+re4 sol3+sib3+do#4 sol3+sib3+re4 mi3+sib3+re4 fa3+la3+do4 sol3+sib3+re4')} |
					${deSalon('cbcbcbcb', 'fa3+la3+do4 mi3+la3+do4 fa3+sib3+re4 sol3+sib3+do#4 sol3+sib3+re4 mi3+sib3+re4 fa3+la3+do4 sol3+sib3+do#4')} |
					${veces(8, '-:4')} | ${veces(6, '-:4')} |
					-:1.5 re5:.5*0.7 fa5:1*0.6 re5:1*0.6 | -:1 re5:.5*0.8 la5:.5*0.7 mi5:.5*0.8 fa5:1.5*0.7`
			},
			{
				// Cuatro por compás, cortos: es lo que lleva a los demás de la mano. Más que oírse, se echa de menos.
				instrumento: guitarra, lado: 0.44, nivel: -28.5, eco: 0.6, ligado: 0.42, torpe: 0.005,
				que: aCuatro(`
					fa3+la3+do4 | mi3+sol3+do4 | fa3+sib3+re4 | sol3+sib3+do#4 | re3+sol3+sib3 | mi3+sib3+re4 | fa3+la3+do4 | sol3+sib3+re4 sol3+sib3+do#4 |
					fa3+la3+do4 | mi3+sol3+do4 | fa3+sib3+re4 | sol3+sib3+do#4 | re3+sol3+sib3 | mi3+sib3+re4 | fa3+la3+do4 | sol3+sib3+re4 sol3+sib3+do#4 |
					fa3+sib3+re4 | mi3+sib3+do4 fa3+la3+do4 | sol3+sib3+re4 | fa#3+do4+re4 sol3+sib3+re4 | la3+do4+mi4 | fa3+si3+re4 mi3+sol3+do4 | fa3+sib3+re4 | sol3+do#4+mi4 sol3+la3+do#4 |
					fa3+la3+re4 | fa3+la3+do4 | sol3+sib3+re4 | sol3+sib3+re4 | fa3+la3+do4 | sol3+sib3+re4 sol3+sib3+do#4 | - | -`)
			},
			{
				// A dos por compás, y desde que entran las trompetas, andando. En el penúltimo compás se queda solo con las cuatro notas.
				instrumento: contrabajo, nivel: -21.5, eco: 0.3, ligado: 0.95,
				que: `
					re2:2 la1:1.5*0.9 re2:.5*0.6 | do2:2 sol2:1.5*0.9 do2:.5*0.6 | sib1:2 fa2:1.5*0.9 sib1:.5*0.6 | la1:2 mi2:1*0.9 do#2:1*0.8 |
					sol1:2 re2:1.5*0.9 sol1:.5*0.6 | do2:2 sol2:1*0.9 mi2:1*0.8 | fa2:2 do2:1.5*0.9 fa2:.5*0.6 | mi2:2 la1:1*0.9 do#2:1*0.8 |
					re2:1 la1:1*0.9 re2:1*0.9 fa2:1*0.8 | do2:1 mi2:1*0.9 sol2:1*0.9 mi2:1*0.8 | sib1:1 re2:1*0.9 fa2:1*0.9 re2:1*0.8 | la1:1 do#2:1*0.9 mi2:1*0.9 la1:1*0.8 |
					sol1:1 sib1:1*0.9 re2:1*0.9 sol1:1*0.8 | do2:1 mi2:1*0.9 sol2:1*0.9 do2:1*0.8 | fa2:1 la2:1*0.9 do3:1*0.9 la2:1*0.8 | mi2:1 sol2:1*0.9 la1:1*0.9 do#2:1*0.8 |
					sib1:1 re2:1*0.9 fa2:1*0.9 re2:1*0.8 | do2:1 mi2:1*0.9 fa2:1*0.9 do2:1*0.8 | sol1:1 re2:1*0.9 sol2:1*0.9 re2:1*0.8 | re2:1 fa#2:1*0.9 sol2:1*0.9 re2:1*0.8 |
					fa2:1 do2:1*0.9 la1:1*0.9 do2:1*0.8 | sol1:1 si1:1*0.9 do2:1*0.9 sol1:1*0.8 | sib1:1 fa2:1*0.9 re2:1*0.9 fa2:1*0.8 | la1:1 mi2:1*0.9 la1:1*0.9 sol1:1*0.8 |
					re2:1 la1:1*0.9 re2:1*0.9 fa2:1*0.8 | re2:1 do2:1*0.9 la1:1*0.9 do2:1*0.8 | sol1:1 re2:1*0.9 sol1:1*0.9 sib1:1*0.8 | sol1:1 re2:1*0.9 sib1:1*0.9 re2:1*0.8 |
					fa2:1 do2:1*0.9 la1:1*0.9 fa2:1*0.8 | mi2:1 sol2:1*0.9 la1:1*0.9 do#2:1*0.8 | re2:1 la2:1 mi2:1 fa2:1 | la1:2.5*0.9 -:.5 la1:1*0.7`
			},
			{
				instrumento: barrido, lado: 0.58, nivel: -37.5, eco: 0.5, torpe: 0.012,
				que: `${veces(8, 'x:2 x:2*0.8')} | ${veces(22, 'x:1 x:1*0.8 x:1 x:1*0.8')} | ${veces(2, 'x:2 x:2*0.8')}`
			},
			{
				// El dos y el cuatro, con su corchea de antes. En los números, un toque con cada uno.
				instrumento: toque, lado: 0.58, nivel: -34, eco: 0.5, torpe: 0.005,
				que: juntos(
					veces(3, '-:1 x:1 -:1 x:1 | -:1 x:1 -:.5 x:.5*0.5 x:1'), '-:1 x:1 -:1 x:1', '-:1 x:1 -:.5 x:.5*0.5 x:.5 x:.5*0.6',
					veces(3, 'x:1*0.5 x:.5 x:.5*0.5 x:1*0.5 x:.5 x:.5*0.5 | x:1*0.5 x:1 x:1*0.5 x:.5 x:.5*0.5'), 'x:1*0.5 x:.5 x:.5*0.5 x:1*0.5 x:.5 x:.5*0.5', 'x:1*0.5 x:1 x:.5*0.6 x:.5*0.7 x:1*0.8',
					veces(3, 'x:1*0.8 x:1*0.5 x:1*0.8 x:1*0.5 | x:1*0.8 x:.5*0.5 x:.5*0.6 x:1 x:1*0.5'), 'x:1*0.8 x:1*0.5 x:1*0.8 x:1*0.5', 'x:1*0.8 x:.5*0.5 x:.5*0.6 x:1 -:.5 x:.5*0.7',
					veces(3, 'x:1*0.5 x:.5 x:.5*0.5 x:1*0.5 x:.5 x:.5*0.5 | x:1*0.5 x:1 x:1*0.5 x:.5 x:.5*0.5'), '-:1 x:1*0.6 -:1 x:1*0.6', '-:1 x:1*0.6 -:.5 x:.5*0.4 x:1*0.6'
				)
			}
		]
	},

	/**
	 * La otra del Banco, para la escena de la cámara: el mismo motivo sin orquesta, al piano y muy despacio, como quien lo repasa
	 * mientras hace otra cosa. Se dice entero cada vez, y casi siempre se le deja solo. Al final sube octava a octava, cada vez más
	 * lejos, y el último compás vuelve a pedir el primero.
	 */
	'banco-camara': {
		nombre: 'banco_musica-camara',
		subtitulo: 'música: el mismo tema, muy despacio, en un piano solo',
		ritmo: { ppm: 48, pulsos: 4, compases: 14 },
		sala: { cola: 2.2, brillo: 1800 },
		voces: [
			{
				instrumento: piano, lado: 0.56, abre: 0.05, nivel: -19, ligado: 1.02, torpe: 0.016,
				que: `
					re4:.5 la4:.5*0.9 mi4:1*0.9 fa4:2 | -:1.5 la4:.5*0.7 sol4:1*0.8 mi4:1*0.7 |
					re4:.5 la4:.5*0.9 mi4:1*0.9 fa4:2 | -:1 sol4:1*0.8 mi4:1*0.75 do#4:1*0.7 |
					sol4:.5 re5:.5*0.9 la4:1*0.9 sib4:2 | -:1.5 sib4:.5*0.7 la4:1*0.8 sol4:1*0.7 |
					fa4:.5 do5:.5*0.9 sol4:1*0.9 la4:2 | -:1 re5:1*0.8 do5:1*0.75 la4:1*0.7 |
					sib4:1.5*0.9 la4:.5*0.7 sol4:1*0.8 re4:1*0.7 | mi4:1.5*0.85 sol4:.5*0.65 do#4:2*0.75 |
					re3:1*0.9 la3:1*0.9 mi3:1*0.9 fa3:1*0.9 | re4:1*0.8 la4:1*0.8 mi4:1*0.8 fa4:1*0.8 |
					re5:1*0.7 la5:1*0.65 mi5:1*0.7 fa5:1*0.65 | -:1 sol4:1*0.65 mi4:1*0.65 do#4:1*0.6`
			},
			{
				// La izquierda, tres notas por compás. El pedal las deja sonando, y no hace falta más.
				instrumento: piano, lado: 0.44, abre: 0.05, nivel: -22, pedal: true, torpe: 0.014,
				que: juntos(
					...['re2 la2 fa3', 'do2 la2 fa3', 'sib1 fa2 re3', 'la1 mi2 sol3', 'sol2 re3 sib3', 'do2 sol2 mi3', 'fa2 do3 la3', 'sib1 fa2 re3', 'sol2 re3 fa3', 'la1 mi2 sol3']
						.map((a) => arpegio(a, '0..1..2.')),
					're2:4', arpegio('sib1 fa2 re3', '0..1..2.'), arpegio('sol2 re3 sib3', '0..1..2.'), arpegio('la1 mi2 sol3', '0..1..2.')
				)
			}
		]
	}
};

/**
 * El remate: lo que contesta la orquesta cuando cae la cerca (5.13.5). Es uno para todas las cajas, porque todas las piezas están en
 * el mismo tono. Los metales dicen el motivo como en el Banco, dan dos pasos y se quedan en fa mayor, que es también el acorde de la
 * luz de la caja (`efectos.mjs`), y al final el piano lo repite bajito. El último compás es para que se apague la sala: no se guarda.
 */
export const REMATE = {
	nombre: 'comun_musica-remate',
	subtitulo: 'música: toda la orquesta',
	ritmo: { ppm: 120, pulsos: 4, compases: 5 },
	dura: 8,
	balanceo: 0.63,
	contenida: 0,
	sala: { cola: 1.8, brillo: 1900 },
	voces: [
		{
			instrumento: trompeta, lado: 0.62, abre: 0.05, nivel: -21, eco: 1.4, ligado: 0.95, torpe: 0.006,
			que: `re4:.5 la4:1 mi4:.5*0.9 fa4:2 | -:.5 fa4+sib4+re5:1*0.85 -:1 mi4+sib4+do5:.5*0.8 mi4+sol4+do5:1*0.9 | la4+do5+fa5:4 | -:4 | -:4`
		},
		{
			instrumento: saxo, lado: 0.34, abre: 0.05, nivel: -21, eco: 1.2, ligado: 0.96, torpe: 0.006,
			que: `${enOctavas('re4:.5 la4:1 mi4:.5*0.9 fa4:2')} | re4+fa4:2*0.8 mi4+sol4:2*0.8 | fa3+la3+re4:4*0.9 | -:4 | -:4`
		},
		{
			instrumento: trombon, lado: 0.5, abre: 0.05, nivel: -23, eco: 1.3, ligado: 0.95, torpe: 0.008,
			que: `re3+la3:1.5*0.8 -:.5 re3+la3:2*0.8 | sol3+sib3:2*0.75 sol3+sib3:2*0.75 | fa3+do4:4*0.9 | -:4 | -:4`
		},
		{
			instrumento: piano, lado: 0.58, abre: 0.05, nivel: -26, eco: 1.2, torpe: 0.01,
			que: `-:4 | -:4 | -:4 | re5:.5*0.7 la5:.5*0.6 mi5:.5*0.6 fa5:2.5*0.6 | -:4`
		},
		{
			instrumento: contrabajo, nivel: -21.5, eco: 0.3, ligado: 0.95, torpe: 0.006,
			que: `re2:2 la1:1*0.8 re2:1*0.8 | sol2:1 sol1:1*0.8 do2:1 mi2:1*0.8 | fa2:4 | fa1:3*0.7 -:1 | -:4`
		},
		{ instrumento: bombo, nivel: -28, eco: 0.5, torpe: 0.004, que: 'x:2 x:2 | -:4 | x:4 | -:4 | -:4' },
		{ instrumento: caja, lado: 0.58, nivel: -32, eco: 0.6, torpe: 0.004, que: 'x:.5 x:1 x:.5*0.7 x:2 | -:.5 x:1 -:1 x:.5*0.6 x:1 | x:4 | -:4 | -:4' }
	]
};
