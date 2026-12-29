import { redirect } from '@sveltejs/kit';

/** Sin los datos de uso en esta compilación, no hay nada que enseñar. */
export const load = () => {
	if (!import.meta.env.PUBLIC_DATOS_USO) redirect(307, '/ajustes/datos');
};
