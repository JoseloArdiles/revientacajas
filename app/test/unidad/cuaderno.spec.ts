// El Cuaderno, el llavero y el expediente en palabras (plan 4.9): lo que se busca, lo que se dice y lo que se calla.
import { expect, test } from '@playwright/test';
import { buscar, hojas, llano, type Fuentes } from '../../src/lib/cuaderno/cuaderno.ts';
import { cuantoFalta, enPalabras } from '../../src/lib/expediente/insignias.ts';
import * as llaves from '../../src/lib/expediente/llaves.ts';
import { loDelDia, proporcion, tiempo } from '../../src/lib/expediente/medidas.ts';
import type { VistaDia, VistaInsignia, VistaLlave } from '../../src/lib/nucleo/motor.ts';
import { fechaDelDia } from '../../src/lib/nucleo/reloj.ts';

const llave = (cambios: Partial<VistaLlave> = {}): VistaLlave => ({
	concepto: 'C01.1',
	nombre: '`let` y nombres',
	llave: 'La etiqueta',
	parada: 1,
	talla: 'tallada',
	dientes: 2,
	oxido: 'ninguno',
	pulida_el: null,
	proximo_repaso: 103,
	tipos_limpios: ['compila'],
	dias_limpios: 1,
	historial: [{ dia: 100, como: 'limpio' }],
	...cambios
});

test('el llavero cuenta la talla y el óxido por separado', () => {
	expect(llaves.talla(llave({ proximo_repaso: 116 }), 100)).toEqual([
		'Tallada: 2 de 3 dientes',
		'Repaso dentro de 16 días'
	]);
	expect(llaves.talla(llave({ dientes: 3 }), 100)[1]).toBe(
		'Para pulirla, acierta con otro tipo de reto otro día'
	);
	expect(llaves.talla(llave({ dientes: 3, dias_limpios: 2 }), 100)[1]).toBe(
		'Para pulirla, acierta con otro tipo de reto'
	);
	const oxidada = llave({ oxido: 'medio', proximo_repaso: 91 });
	expect(llaves.oxido(oxidada, 100)).toBe('Oxidada: tocaba hace 9 días');
	// Si toca volver a verla, no se dice además una fecha que ya ha pasado.
	expect(llaves.talla(oxidada, 100)).toEqual(['Tallada: 2 de 3 dientes']);
	expect(llaves.oxido(llave({ proximo_repaso: 100 }), 100)).toBe('Toca hoy');
	expect(llaves.oxido(llave(), 100)).toBeUndefined();
	expect(llaves.enPocasPalabras(oxidada, 100)).toBe('tallada, 2 de 3 dientes, oxidada');
});

test('los filtros del llavero', () => {
	const bruta = llave({ talla: 'en_bruto', dientes: 0, proximo_repaso: null, historial: [] });
	expect(llaves.pasa(bruta, 'repaso', 100)).toBe(false);
	expect(llaves.pasa(bruta, 'bruto', 100)).toBe(true);
	expect(llaves.pasa(llave({ proximo_repaso: 99 }), 'repaso', 100)).toBe(true);
	expect(llaves.pasa(llave({ talla: 'pulida' }), 'pulir', 100)).toBe(false);
});

test('los días de juego son fechas de verdad', () => {
	expect(fechaDelDia(0).toDateString()).toBe(new Date(2026, 0, 1).toDateString());
	expect(llaves.diaYMes(356)).toBe('23 de diciembre');
	expect(llaves.fecha(365)).toBe('1 de enero de 2027');
});

test('con pocos casos no se dan porcentajes', () => {
	expect(proporcion({ cuantas: 3, total: 7 })).toBe('3 de 7');
	expect(proporcion({ cuantas: 82, total: 100 })).toMatch(/^82\s%$/);
	expect([tiempo(52), tiempo(60), tiempo(860)]).toEqual(['52 min', '1 h', '14 h 20 min']);
});

test('el diario cuenta el día en frases', () => {
	const dia: VistaDia = {
		dia: 1,
		minutos: 10,
		ruedas: 6,
		cajas: ['a', 'b', 'c'],
		llaves_talladas: 3,
		llaves_pulidas: 0,
		llaves_desoxidadas: 2,
		repasos: 1,
		golpe_del_dia: true,
		insignias: [],
		botin_ganado: 10,
		botin_gastado: 0,
		oficio: 5
	};
	const donde = (caja: string) =>
		caja === 'c' ? { parada: 5, nombre: 'El Puerto' } : { parada: 4, nombre: 'Cocheras' };
	expect(loDelDia(dia, donde)).toEqual([
		'Cocheras: 2 cajas',
		'El Puerto: 1 caja',
		'Repaso: 2 llaves desoxidadas',
		'Golpe del día',
		'Llaves talladas: 3'
	]);
	const suelto = { ...dia, cajas: [], repasos: 0, golpe_del_dia: false, llaves_talladas: 0 };
	expect(loDelDia(suelto, donde)).toEqual(['6 ruedas, sin terminar ninguna caja']);
	const banco = () => ({ parada: 'banco' as const, nombre: 'Banco Central' });
	expect(loDelDia({ ...suelto, cajas: ['a', 'b'] }, banco)).toEqual(['Banco Central: 2 fases']);
});

test('una insignia secreta no dice nada de sí misma', () => {
	const base: VistaInsignia = {
		id: 'x',
		categoria: 'maestria',
		metal: 'plata',
		solo_escritorio: false,
		texto: { nombre: 'Manos limpias', descripcion: 'Abre una caja sin pistas.', ambiente: null, titulo: null },
		conseguida: 3,
		progreso: null
	};
	expect(enPalabras(base)).toBe('Manos limpias, plata, conseguida');
	expect(enPalabras({ ...base, conseguida: null })).toBe(
		'Manos limpias, por conseguir, plata: Abre una caja sin pistas.'
	);
	expect(enPalabras({ ...base, conseguida: null, texto: null })).not.toContain('plata');
	expect(cuantoFalta({ ...base, progreso: { cuantas: 9, total: 10 } })).toBe('Llevas 9 de 10. Te falta 1.');
});

test('el Cuaderno solo apunta lo practicado, y no cuenta soluciones antes de tiempo', () => {
	const fuentes: Fuentes = {
		indice: { distritos: [], conceptos: [], libro: [] },
		llaves: [llave(), llave({ concepto: 'C01.2', talla: 'en_bruto' })],
		terminos: [
			{ id: 'prestamo', termino: 'préstamo', definicion: 'Usar un valor sin quedártelo.' },
			{ id: 'ambito', termino: 'ámbito', definicion: 'Dónde existe una variable.' }
		] as Fuentes['terminos'],
		ideas: [{ malentendido: 'm', texto: 'Dos `let` son dos variables.', contraste: null }],
		distritos: [
			{
				parada: 1,
				terminada: false,
				datos: {
					retos: [
						{ conceptos: ['C01.1'], nivel: 'N2', pistas: [{ ejemplo: { codigo: 'dificil', salida: '' } }] },
						{ conceptos: ['C01.1'], nivel: 'N1', pistas: [{}, { ejemplo: { codigo: 'facil', salida: '' } }] }
					],
					malentendidos: [{ id: 'm', concepto: 'C01.1', cuaderno: 'Dos `let` son dos variables.' }],
					plan: { pantallas: [{ bloques: [{ tipo: 'Texto' }, { tipo: 'Lamina', guion: 'G-plan' }] }] },
					laminas: { guiones: [{ id: 'G-plan', titulo: 'A' }, { id: 'G-reto', titulo: 'B' }] }
				}
			}
		]
	};
	const de = (f: Fuentes, seccion: string) => hojas(f).filter((h) => h.seccion === seccion);
	const [apunte, ...mas] = de(fuentes, 'apuntes');
	expect(mas).toEqual([]);
	expect(apunte).toMatchObject({ id: 'C01.1', ejemplo: { codigo: 'facil' } });
	expect(de(fuentes, 'laminas').map((h) => h.id)).toEqual(['G-plan']);
	const terminada = fuentes.distritos.map((d) => ({ ...d, terminada: true }));
	expect(de({ ...fuentes, distritos: terminada }, 'laminas')).toHaveLength(2);
	expect(de(fuentes, 'glosario').map((h) => h.id)).toEqual(['ambito', 'prestamo']);

	expect(buscar(hojas(fuentes), 'PRESTAMO').map((h) => h.id)).toEqual(['prestamo']);
	expect(buscar(hojas(fuentes), 'variables dos').map((h) => h.seccion)).toEqual(['apuntes', 'ideas']);
	expect(buscar(hojas(fuentes), '  ')).toEqual([]);
	expect(llano('Año, cigüeña, ámbito')).toBe('año, cigueña, ambito');
});
