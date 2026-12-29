// El edificio de cada parada del plano, de frente y en miniatura, como en los planos ilustrados de los años 30. Cada
// uno son unas pocas siluetas en una caja de 80 × 60, apoyadas en el suelo; el Banco, en una del doble.
import type { Parada } from '#lib/nucleo/motor.ts';

/** De qué está hecha cada pieza: el muro, lo claro, el tejado, las ventanas, el filete de oro y las líneas finas. */
export type Material = 'muro' | 'claro' | 'tejado' | 'luz' | 'oro' | 'raya';
export type Pieza = readonly [Material, string];

/** Ventanas iguales en filas y columnas. */
const rejilla = (x: number, y: number, columnas: number, filas: number, w: number, h: number, dx: number, dy: number) =>
	Array.from(
		{ length: columnas * filas },
		(_, i) => `M${x + (i % columnas) * dx} ${y + Math.floor(i / columnas) * dy}h${w}v${h}h-${w}z`
	).join('');

export const EDIFICIOS: Record<string, readonly Pieza[]> = {
	// La nave de la estación, con su abanico de cristal y el reloj.
	0: [
		['muro', 'M4 60V38H76V60Z'],
		['tejado', 'M2 38V34H78V38Z'],
		['claro', 'M18 60V32A22 22 0 0 1 62 32V60Z'],
		['luz', `M24 46V32A16 16 0 0 1 56 32V46Z${rejilla(7, 43, 1, 2, 8, 4, 0, 8)}${rejilla(65, 43, 1, 2, 8, 4, 0, 8)}`],
		['tejado', 'M34 60V50H46V60Z'],
		['raya', 'M40 16V46M24 34H56M28 21L40 34L52 21'],
		['oro', 'M18 36V32A22 22 0 0 1 62 32V36M40 10V3M37 5H43']
	],
	// La oficina de apartados: una fachada que es toda casilleros.
	1: [
		['muro', 'M12 60V16H68V60Z'],
		['tejado', 'M8 16L13 9H67L72 16Z'],
		['luz', rejilla(17, 21, 6, 3, 5.5, 6, 8, 9)],
		['tejado', 'M33 60V49H47V60Z'],
		['luz', `${rejilla(17, 50, 1, 1, 12, 6, 0, 0)}${rejilla(51, 50, 1, 1, 12, 6, 0, 0)}`],
		['oro', 'M12 18.5H68M12 47H68']
	],
	// Los puestos del mercado y, encima, la balanza.
	2: [
		['muro', 'M8 60V38H72V60Z'],
		['tejado', 'M4 38L22 24L40 36L58 24L76 38Z'],
		['luz', 'M13 60V46H29V60ZM51 60V46H67V60ZM34 60V44H46V60Z'],
		['claro', 'M10 42H32L34 48H8ZM48 42H70L72 48H46Z'],
		['raya', 'M15 42L14 48M21 42V48M27 42L28 48M53 42L52 48M59 42V48M65 42L66 48'],
		['oro', 'M40 36V6M26 10H54M26 10L21 20H31ZM54 10L49 20H59Z']
	],
	// Tres talleres pegados, cada uno con su chimenea y su muestra.
	3: [
		['muro', 'M6 60V34H28V60ZM52 60V36H74V60Z'],
		['claro', 'M28 60V26H52V60Z'],
		['tejado', 'M3 34L17 22L30 34ZM25 26L40 12L55 26ZM50 36L63 25L77 36ZM10 28V18H14V25ZM45 17V8H49V21Z'],
		['luz', `${rejilla(33, 31, 2, 1, 5, 7, 9, 0)}M10 39H16V45H10ZM19 39H25V45H19ZM56 41H62V47H56ZM65 41H71V47H65Z`],
		['tejado', 'M12 60V50H19V60ZM35 60V46H45V60ZM60 60V51H67V60Z'],
		['oro', 'M28 42H24M22 42V50M52 44H57M56 44V52']
	],
	// Las cocheras, con su tejado en sierra y un tranvía asomado.
	4: [
		['muro', 'M4 60V32H76V60Z'],
		['tejado', 'M4 32V20L22 32V20L40 32V20L58 32V20L76 32Z'],
		['raya', 'M10 60V40A5 5 0 0 1 15 35H31A5 5 0 0 1 36 40V60'],
		['tejado', 'M44 60V40A5 5 0 0 1 49 35H67A5 5 0 0 1 72 40V60Z'],
		['luz', `${rejilla(14, 40, 3, 2, 5, 7, 7, 9)}`],
		['claro', 'M48 60V43A3 3 0 0 1 51 40H65A3 3 0 0 1 68 43V60Z'],
		['luz', 'M51 44H57V51H51ZM59 44H65V51H59Z'],
		['oro', 'M48 54H68M58 40V35M54 35H62']
	],
	// Un carguero en el muelle y la grúa que lo descarga.
	5: [
		['claro', 'M48 44V35H64V44Z'],
		['tejado', 'M53 35V23H60V35Z'],
		['muro', 'M30 44H78L72 58H36Z'],
		['luz', 'M50 37.5H54V41H50ZM57 37.5H61V41H57Z'],
		['raya', 'M8 60L16 12L24 60M11 44H21M13 30H19M16 12L46 6M16 12L6 20V8L16 4ZM43 6.5V30M35 49H74'],
		['claro', 'M37 30H49V39H37Z'],
		['oro', 'M53 27H60M37 34.5H49M2 60H34']
	],
	// El Archivo es un archivador: cajones con su tirador y su etiqueta.
	6: [
		['muro', 'M16 60V10H64V60Z'],
		['tejado', 'M12 10V5H68V10ZM12 60V56H68V60Z'],
		['claro', rejilla(20, 14, 2, 4, 18.5, 8, 21.5, 10.5)],
		['luz', rejilla(26, 16, 2, 4, 6.5, 2.5, 21.5, 10.5)],
		['oro', 'M27 21.5H32M48.5 21.5H53.5M27 32H32M48.5 32H53.5M27 42.5H32M48.5 42.5H53.5M27 53H32M48.5 53H53.5']
	],
	// La Jefatura: rejas en las ventanas, bandera y farol en la puerta.
	7: [
		['muro', 'M8 60V28H72V60Z'],
		['claro', 'M28 60V18H52V60Z'],
		['tejado', 'M6 28V24H28V28ZM52 28V24H74V28ZM26 18V14H54V18ZM35 60V46H45V60Z'],
		['luz', `${rejilla(12, 33, 2, 2, 5, 7, 8, 12)}${rejilla(55, 33, 2, 2, 5, 7, 8, 12)}${rejilla(32, 23, 2, 1, 6, 8, 10, 0)}M36.5 38H43.5V43H36.5Z`],
		['raya', 'M14.5 33V52M22.5 33V52M57.5 33V52M65.5 33V52'],
		['oro', 'M40 14V1M40 2H51L48 5L51 8H40']
	],
	// Las cúpulas del Casino.
	8: [
		['muro', 'M8 60V36H72V60Z'],
		['claro', 'M26 60V32H54V60Z'],
		['tejado', 'M27 32C15 20 36 18 40 5C44 18 65 20 53 32ZM8 36C2 28 13 26 15 18C17 26 28 28 22 36ZM58 36C52 28 63 26 65 18C67 26 78 28 72 36Z'],
		['luz', 'M33 60V47A7 7 0 0 1 47 47V60ZM12 52V45A3.5 3.5 0 0 1 19 45V52ZM61 52V45A3.5 3.5 0 0 1 68 45V52Z'],
		['oro', 'M40 5V0M15 18V14M65 18V14M26 35H54M8 39H26M54 39H72']
	],
	// El Ayuntamiento: soportales, reloj y balcón.
	9: [
		['muro', 'M4 60V32H76V60Z'],
		['claro', 'M26 60V20H54V60Z'],
		['tejado', 'M2 32V28H26V32ZM54 32V28H78V32ZM22 20L40 7L58 20Z'],
		['luz', `${rejilla(8, 36, 2, 1, 5, 7, 9, 0)}${rejilla(58, 36, 2, 1, 5, 7, 9, 0)}M7 60V52A4 4 0 0 1 15 52V60ZM17 60V52A4 4 0 0 1 25 52V60ZM36 60V51A4 4 0 0 1 44 51V60ZM55 60V52A4 4 0 0 1 63 52V60ZM65 60V52A4 4 0 0 1 73 52V60ZM34.5 28A5.5 5.5 0 0 1 45.5 28A5.5 5.5 0 0 1 34.5 28Z`],
		['raya', 'M40 24.5V28H42.5'],
		['oro', 'M30 42H50M32 38V42M36 38V42M40 38V42M44 38V42M48 38V42M40 7V1']
	],
	// El Gran Hotel, con su mansarda y su marquesina.
	10: [
		['muro', 'M14 60V21H66V60Z'],
		['tejado', 'M11 21L18 8H62L69 21Z'],
		['luz', `${rejilla(18, 25, 6, 3, 4, 6, 8, 9)}${rejilla(24, 12, 4, 1, 4, 6, 9.3, 0)}M34 60V54H46V60Z`],
		['claro', 'M28 54L31 50H49L52 54Z'],
		['oro', 'M14 23H66M18 8H62M22 8V4M58 8V4M28 54H52']
	],
	// Correos, con la antena del telégrafo.
	11: [
		['muro', 'M8 60V32H72V60Z'],
		['tejado', 'M6 32V28H74V32Z'],
		['luz', `${rejilla(12, 37, 1, 2, 9, 6, 0, 10)}${rejilla(59, 37, 1, 2, 9, 6, 0, 10)}`],
		['claro', 'M26 57V38H54V57Z'],
		['raya', 'M26 38L40 49L54 38M33 28L40 2L47 28M35.5 19H44.5M37.5 11H42.5'],
		['oro', 'M28 8Q24 4 28 0M23 11Q17 4 23 -2M52 8Q56 4 52 0M57 11Q63 4 57 -2']
	],
	// Las fraguas de los Gremios.
	12: [
		['tejado', 'M12 38V12H18V38ZM23 38V18H29V38Z'],
		['muro', 'M6 60V38H36V60Z'],
		['claro', 'M36 60V30H76V60Z'],
		['tejado', 'M4 38V34H36V38ZM36 30L46 20V30L56 20V30L66 20V30L76 20V30Z'],
		['luz', `${rejilla(10, 43, 3, 1, 5, 6, 8, 0)}M14 60V53H27V60ZM42 60V50A5 5 0 0 1 52 50V60Z`],
		['oro', 'M58 44A6 6 0 0 1 70 44A6 6 0 0 1 58 44M64 35V53M55 44H73M57.6 37.6L70.4 50.4M70.4 37.6L57.6 50.4M10.5 15H19.5M21.5 21H30.5']
	],
	// La torre de la plaza mayor.
	13: [
		['muro', 'M14 60V46H66V60Z'],
		['claro', 'M29 60V17H51V60Z'],
		['tejado', 'M25 17L40 0L55 17ZM12 46V42H29V46ZM51 46V42H68V46ZM36 60V50A4 4 0 0 1 44 50V60Z'],
		['luz', `M32 27A8 8 0 0 1 48 27A8 8 0 0 1 32 27Z${rejilla(18, 50, 1, 1, 6, 6, 0, 0)}${rejilla(56, 50, 1, 1, 6, 6, 0, 0)}`],
		['raya', 'M40 21.5V27L44 29.5M40 37V44'],
		['oro', 'M32 27A8 8 0 0 1 48 27A8 8 0 0 1 32 27']
	],
	// Un almacén con la ciudad entera dentro, debajo de una cúpula de cristal.
	14: [
		['luz', 'M12 46A28 32 0 0 1 68 46Z'],
		['tejado', 'M20 46V38H27V46ZM29 46V32H36V46ZM38 46V25H43V46ZM45 46V35H52V46ZM54 46V40H61V46Z'],
		['muro', 'M8 60V46H72V60Z'],
		['raya', 'M12 46A28 32 0 0 1 68 46M40 14V20M40 14Q22 24 24 38M40 14Q58 24 56 38'],
		['oro', 'M8 49H72M14 60V53M27 60V53M40 60V53M53 60V53M66 60V53']
	],
	// La conservera, sobre los pilotes del muelle: el humo, blanco, y la lata, con su pescado.
	15: [
		['tejado', 'M60 30V8H67V34Z'],
		['muro', 'M8 52V32H72V52Z'],
		['tejado', 'M4 33L22 20V29L40 20V29L57 20L76 33Z'],
		['luz', rejilla(12, 37, 2, 1, 6, 9, 9, 0)],
		['claro', 'M32 37H68V49H32Z'],
		['raya', 'M4 52H76M12 52V60M26 52V60M40 52V60M54 52V60M68 52V60'],
		['oro', 'M38 43Q47 36 57 43Q47 50 38 43M57 43L63 39V47ZM59 12H68']
	],
	banco: [
		['claro', 'M4 120V114H156V120ZM11 114V108H149V114Z'],
		['muro', 'M18 108V58H142V108Z'],
		['tejado', 'M58 33A22 20 0 0 1 102 33Z'],
		['luz', `${rejilla(35, 68, 1, 2, 7, 13, 0, 20)}${rejilla(118, 68, 1, 2, 7, 13, 0, 20)}`],
		['claro', 'M12 48L80 22L148 48ZM22 60H31V108H22ZM46 60H55V108H46ZM105 60H114V108H105ZM129 60H138V108H129Z'],
		['tejado', 'M12 58V48H148V58ZM57 86A23 23 0 0 1 103 86A23 23 0 0 1 57 86Z'],
		['luz', 'M62 86A18 18 0 0 1 98 86A18 18 0 0 1 62 86Z'],
		['raya', 'M80 71V101M67 78.5L93 93.5M93 78.5L67 93.5M22 64H31M46 64H55M105 64H114M129 64H138'],
		['tejado', 'M74 86A6 6 0 0 1 86 86A6 6 0 0 1 74 86Z'],
		['oro', 'M12 48L80 22L148 48ZM57 86A23 23 0 0 1 103 86A23 23 0 0 1 57 86M80 13V3M80 4H92L89 7L92 10H80M16 53H144M80 30L82.6 35.6L88.6 36.2L84 40.2L85.4 46L80 43L74.6 46L76 40.2L71.4 36.2L77.4 35.6Z']
	]
};

export const edificioDe = (parada: Parada): readonly Pieza[] => EDIFICIOS[parada] ?? [];
