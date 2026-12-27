// Cómo es cada sonido del juego, con palabras. Están calculados y nadie los ha oído al hacerlos: lo que pone aquí es lo que
// tienen que parecer, para compararlo al darle al botón.
import type { IdEfecto } from '#lib/audio/tipos.ts';

/** Los que acaban de entrar en el juego. */
export const EFECTOS_NUEVOS: Partial<Record<IdEfecto, string>> = {
	lija: 'Una pasada de lija por una llave: 0,3 s de papel áspero que sube de tono, con un chirrido corto debajo, y al soltarla el latón tintinea. Al quitarle el óxido a una llave.',
	nota_margen: 'Un lápiz que apunta algo deprisa: tres trazos y el punto. Cuando el compilador deja un aviso, después de que suene la rueda.',
	llave_oxidada: 'Una llave que entra a tirones en una cerradura con herrumbre, y no gira. Al llegar al plano, si hay alguna con óxido, una vez al día.'
};

/** Los del dial: un tic de 40 milésimas cada vez que cambia la opción elegida. */
export const DEL_DIAL: Record<string, string> = {
	sonido_trinquete: 'El de serie: la uña salta un diente de latón. Claro y seco.',
	sonido_cuerda_de_reloj: 'Dar cuerda a un reloj de bolsillo: dos dientes muy finos, casi seguidos, y un muelle detrás. El más agudo.',
	sonido_candado: 'La ruedecilla de un candado: cinc, más grueso y más apagado que el de serie, y el arco que baila en su agujero.',
	sonido_abaco: 'Una cuenta de madera que da contra otra. El más grave, y sin nada de metal.',
	sonido_telegrafo: 'La tecla de un telégrafo: baja, toca el contacto y vuelve. Dos golpecitos de latón sobre madera.'
};

/** La música de la apertura, la misma en toda la ciudad. */
export const REMATE =
	'Las cuatro notas del tema, re, la, mi y fa, con la trompeta y los saxos a la vez. Luego, dos acordes que empujan y uno de fa mayor, largo, con toda la orquesta. Cuando se apaga, un piano repite las cuatro notas muy bajito. Ocho segundos.';

/** Lo que se oye de vez en cuando en cada lugar, por su nombre en el manifiesto. */
export const DE_VEZ_EN_CUANDO: Record<string, Record<string, string>> = {
	plano: {
		tranvia: 'Un tranvía por la avenida, detrás del cristal: rueda sordo, pasa las juntas y toca la campana dos veces. La otra grabación es solo la campana.',
		farola: 'Una farola que no acaba de encender: zumba grave, como los cables, y se corta con chasquidos.'
	},
	p00: {
		silbato: 'El silbato de un tren que se va: tres tubos a la vez, en fa mayor, con mucho eco. Uno largo, o uno corto y otro largo.',
		vapor: 'Una locomotora que purga: un soplido ancho que se deshace en dos segundos.'
	},
	p01: {
		radio: 'Una radio detrás de una ventana: un clarinete y un bandoneón, en re menor, por un altavoz pequeño. Entra y se va poco a poco.',
		perro: 'Un perro que ladra dos calles más allá: dos o tres ladridos.'
	},
	p02: {
		bascula: 'El plato de una báscula que tiembla, cada vez más flojo y más seguido, hasta que se queda quieto. En otra, alguien deja antes dos pesas.'
	},
	p03: {
		lima: 'Tres o cinco pasadas de lima en un hierro, al otro lado de la pared.',
		coser: 'Una máquina de coser a pedal: arranca despacio, coge su paso y afloja.'
	},
	p04: {
		curva: 'Un tranvía que toma la curva: rueda sordo y las ruedas gimen contra el raíl, sin llegar a ser una nota.',
		campana: 'La campana del tranvía, dos o tres toques, a lo lejos.'
	},
	p05: {
		gaviotas: 'Una gaviota que protesta: de dos a cinco gritos, cada uno más corto y más bajo. Es de lo más difícil de calcular: si algo suena a juguete, será esto.',
		sirena: 'La sirena de niebla: una bocina muy grave, de tres segundos, que se deja caer al final.',
		cadena: 'La cadena de una grúa: eslabones de dos en dos, y al parar uno que se queda bailando.'
	},
	p06: {
		pasos: 'Alguien que cruza el mármol del fondo: llega, pasa y se va.',
		hojas: 'Una página que se pasa, a unas mesas de aquí. A veces, dos.'
	},
	p07: {
		telefono: 'Un teléfono de baquelita en otro despacho: dos timbrazos. A veces lo cogen y a veces no.',
		radio: 'La radio de la policía: chasquido, una voz que da un aviso y chasquido. No se entiende a propósito.'
	},
	p08: {
		ruleta: 'Una tirada: la bola da vueltas, cada vez más despacio, tropieza, salta y se queda.',
		fichas: 'Fichas de barro que caen una sobre otra en el paño. Sin tintineo.',
		vaso: 'Un vaso que se deja en la barra: casi todo es madera.'
	},
	p09: {
		sellos: 'Todo por triplicado: tampón y papel, tres veces, la última con más ganas. O uno solo.',
		ventanilla: 'Una ventanilla de guillotina: salta el pestillo, sube a tirones y da arriba.'
	},
	p10: {
		ascensor: 'El ascensor de reja: se cierra la reja, el motor zumba, pasa los pisos y se para arriba, ya lejos. Es el más largo: diez segundos.',
		timbre: 'El timbre de recepción, una vez, desde la otra punta del vestíbulo.'
	},
	p11: {
		telegrafo: 'Morse a mano por unos auriculares: transmite «HERRUMBRE». La otra grabación es quien contesta, con dos «R», que es «recibido».',
		tubo: 'Un cartucho por el tubo neumático: silba, pasa las uniones y cae en su bandeja. Otras veces pasa de largo.'
	},
	p12: {
		yunque: 'Uno, dos o tres martillazos al otro lado del patio: primero suena sordo, y luego los rebotes, que cantan en la.'
	},
	p13: {
		palomas: 'Una paloma que arrulla en las vigas, dos que se contestan, o una que echa a volar.',
		campanada: 'Una campana grande, en otra torre: un toque solo. Sale una vez por cada tres de palomas.'
	},
	p14: {
		gotera: 'Una gota gorda en un cubo con agua: una, dos o tres. La cuarta grabación cae en una chapa.',
		tiza: 'Una tiza que marca algo en el cemento: una equis, una flecha o un tachón.'
	},
	p15: {
		vapor: 'Un escape de vapor: se levanta la válvula, sopla cada vez menos y se cierra.',
		latas: 'Dos, tres o cinco latas vacías que se alcanzan en la cinta.'
	},
	banco: {
		latido: 'El gran mecanismo, detrás de un metro de acero: un peso que cae y se asienta. Muy grave: en un móvil casi no se oye.'
	}
};
