// El forro del estuche de insignias que toca pintar. Con contraste alto o colores para daltonismo, siempre el de serie
// (plan 3.11.1, regla 3).
import { FORRO_DE_SERIE, TERCIOPELOS, type Forro } from './piezas.ts';
import { puesto } from './puesto.svelte.ts';

/**
 * Lo que hay que cambiar en `--terciopelo` y `--terciopelo-hueco`. Del de serie, nada: es el que ya hay en el tema, y
 * una variable que se define con ella misma se queda vacía.
 */
export const forroDe = (id: string, talCual = false): Forro | undefined =>
	id === FORRO_DE_SERIE || (puesto.accesible && !talCual) ? undefined : TERCIOPELOS[id];
