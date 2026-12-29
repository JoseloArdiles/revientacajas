// Una pantalla en la que se juega con el dedo: teclear código ahí cuesta, y hay ayudas que salen solas (plan 3.12.9).
import { MediaQuery } from 'svelte/reactivity';

const conElDedo = new MediaQuery('(hover: none) and (pointer: coarse)');

/** Se vuelve a calcular solo, si se conecta un ratón. */
export const esTactil = (): boolean => conElDedo.current;
