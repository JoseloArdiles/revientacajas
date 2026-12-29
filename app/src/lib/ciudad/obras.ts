// Las obras de Herrumbre (plan 3.11.4): 17 mejoras de la ciudad que se pagan con monedas y se ven en su edificio. Cuánto
// cuestan, cuáles se pueden pagar y cuáles están pagadas lo dice el núcleo; aquí, qué se ve.
import type { Parada, VistaCosmetico } from '#lib/nucleo/motor.ts';

type CosmeticoId = VistaCosmetico['cosmetico']['id'];

/** Lo que cambia en la maqueta, para quien no la ve y para decidirse. */
export const QUE_SE_VE: Record<CosmeticoId, string> = {
	obra_marquesina_de_la_estacion: 'Una marquesina de cristales limpios, con luz cálida sobre el andén.',
	obra_buzones: 'Una hilera de buzones esmaltados, en granate y marfil, delante de los apartados.',
	obra_toldos: 'Toldos a rayas para los puestos y fruta en los cajones.',
	obra_rotulos: 'Rótulos fileteados a mano en los tres talleres, con sus muestras colgadas.',
	obra_tranvia: 'Un tranvía verde y marfil a la puerta de las cocheras, y otro de camino por la avenida.',
	obra_faro: 'Un faro a rayas en la bocana del puerto, que alumbra de noche.',
	obra_lamparas: 'Lámparas de lectura: las ventanas del Archivo se encienden con luz verde.',
	obra_reloj_de_la_jefatura: 'El reloj de la puerta, con la esfera iluminada y en hora.',
	obra_letrero: 'El letrero de tubos encima de la puerta, encendido y sin parpadeos.',
	obra_escalinata: 'La escalinata limpia, con una maceta en cada esquina.',
	obra_marquesina_del_hotel: 'Una marquesina con bombillas y alfombra en la puerta.',
	obra_tubos_neumaticos: 'Tubos neumáticos de latón que suben por la fachada.',
	obra_estandartes: 'Los estandartes de los oficios, colgados de los balcones.',
	obra_esfera: 'Las dos esferas de la torre, restauradas, con sus horas y sus agujas.',
	obra_maqueta: 'La maqueta del Banco Central, restaurada, detrás del ventanal.',
	obra_chimenea: 'Una chimenea nueva: de noche echa humo blanco y de día se bajan las persianas.',
	obra_vidriera: 'Una vidriera de colores en la fachada, con la forma de un dial.'
};

export interface Obra {
	id: CosmeticoId;
	nombre: string;
	parada: Parada;
	precio: number;
	pagada: boolean;
	/** Ya se ha llegado a su parada. */
	sePuedePagar: boolean;
}

/** Las 17, en el orden de la línea. */
export const lasObras = (cosmeticos: readonly VistaCosmetico[] = []): Obra[] =>
	cosmeticos
		.filter((c) => c.cosmetico.categoria === 'obra')
		.map(({ cosmetico: { id, nombre, precio, desde }, tuyo, a_la_venta }) => ({
			id,
			nombre,
			parada: desde ?? 0,
			precio: precio ?? 0,
			pagada: tuyo,
			sePuedePagar: a_la_venta
		}));
