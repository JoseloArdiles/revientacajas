import { error } from '@sveltejs/kit';
import { SECCIONES, type Seccion } from '#lib/ajustes/secciones.ts';

export async function load({ params }: { params: { seccion: string } }) {
	const seccion = SECCIONES.find((s) => s.id === params.seccion);
	if (!seccion) error(404, 'Esa sección de Ajustes no existe.');
	return { seccion, ...(await loSuyo(seccion.id)) };
}

/** Lo que solo sale en una sección se descarga con ella: las demás no lo esperan. */
async function loSuyo(seccion: Seccion) {
	switch (seccion) {
		case 'perfil':
			return { TuPerfil: (await import('#lib/ajustes/TuPerfil.svelte')).default };
		case 'accesibilidad':
			return { CambiarAtajos: (await import('#lib/ajustes/CambiarAtajos.svelte')).default };
		case 'datos':
			return { TusDatos: (await import('#lib/ajustes/TusDatos.svelte')).default };
		case 'taller':
			return { ElTaller: (await import('#lib/ajustes/ElTaller.svelte')).default };
		case 'informacion':
			return { Informacion: (await import('#lib/ajustes/Informacion.svelte')).default };
		default:
			return {};
	}
}
