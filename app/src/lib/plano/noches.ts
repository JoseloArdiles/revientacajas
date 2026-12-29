// Las noches libres (plan 1.11.6 y 4.4.1): lo que hay para cada noche cuando el golpe del siglo ya está hecho.
import type { NombreIcono } from '#lib/interfaz/iconos.ts';
import type { VistaPartida } from '#lib/nucleo/motor.ts';
import { dondeSeguir } from '#lib/rutas.ts';
import * as textos from '#lib/textos.ts';

export interface ParaEstaNoche {
	href: string;
	icono: NombreIcono;
	titulo: string;
	nota: string;
}

/**
 * Lo que se puede hacer esta noche, y lo primero es lo que más conviene: repasar, si alguna llave lo pide. El golpe del
 * día que ya está hecho no sale: la portada lo dice aparte.
 */
export function paraEstaNoche(vista: VistaPartida, enEscritorio: boolean): ParaEstaNoche[] {
	const { hoy, cajas } = vista;
	const sinAbrir = cajas.filter((c) => c.acceso === 'AMedias' || c.acceso === 'Disponible');
	const pendientes = sinAbrir.length;
	/** Con la historia terminada, casi siempre quedan solo las opcionales. */
	const blindadas = sinAbrir.every((c) => c.clase === 'CajaBlindada');
	const seguir = dondeSeguir(vista);
	const repaso: ParaEstaNoche = hoy.ausencia && hoy.llaves_por_repasar > 0
		? {
				href: '/repaso?puesta=si',
				icono: 'llave',
				titulo: 'Quitar óxido',
				nota: textos.PUESTA_AL_DIA
			}
		: {
				href: '/repaso',
				icono: 'llave',
				titulo: 'Repasar ahora',
				nota: hoy.llaves_del_repaso > 0 ? textos.loDelRepaso(hoy) : 'Esta noche no lo pide ninguna llave.'
			};
	const otras: ParaEstaNoche[] = [
		{
			href: '/practica',
			icono: 'llavero',
			titulo: 'Practicar una llave',
			nota: 'La que elijas, y sin alarmas.'
		}
	];
	if (hoy.golpe_del_dia === 'disponible') {
		otras.unshift({
			href: '/golpe-del-dia',
			icono: 'dial',
			titulo: 'Empezar el golpe del día',
			nota: textos.GOLPE_DEL_DIA
		});
	}
	if (hoy.contrarreloj?.llaves_que_faltan === 0) {
		otras.push({
			href: '/contrarreloj',
			icono: 'luna',
			titulo: 'La ronda del sereno',
			nota: 'Diez ruedas a la luz de un farol.'
		});
	}
	if (pendientes > 0 && seguir) {
		otras.push({
			href: seguir.ruta,
			icono: 'candado',
			titulo: `Cajas ${blindadas ? 'blindadas sin abrir' : 'pendientes'}: ${pendientes}`,
			nota: `${pendientes === 1 ? '' : 'La primera: '}${seguir.lugar}.`
		});
	}
	otras.push({
		href: '/plano',
		icono: 'reiniciar',
		titulo: 'Repetir una caja',
		nota: 'Elige su parada en el plano. Da la cuarta parte del botín.'
	});
	if (enEscritorio) otras.push({ href: '/taller', icono: 'lapiz', titulo: 'Taller', nota: textos.TALLER });
	const hayQueRepasar = hoy.llaves_del_repaso > 0;
	return hayQueRepasar ? [repaso, ...otras] : [...otras.slice(0, 1), repaso, ...otras.slice(1)];
}
