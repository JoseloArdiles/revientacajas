// Los sonidos del dial que se compran (plan 3.11.2): el tic del trinquete al elegir, con otra pieza dentro.
import { sonido } from '#lib/estado/sonido.svelte.ts';

/**
 * Hace oír un sonido del dial, el de ese cosmético (`sonido_candado`), para probarlo antes de comprarlo. Hay que llamarla
 * desde un gesto. Se cumple cuando acaba.
 */
export const escucharDial = (id: string): Promise<void> => sonido.escucharDial(id);
