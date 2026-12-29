// Qué versión es esta. El número sale de `Cargo.toml` al compilar (`vite.config.ts`), como el de los demás.
const [mayor = 0, menor = 0] = import.meta.env.VERSION_DEL_JUEGO.split('.').map(Number);

/**
 * Hasta la 1.0, el juego sale por entregas y lo dice en la portada, en Ajustes y en Créditos: «0.1». Después,
 * `undefined`. Mientras se prepara la primera, ya se llama por su nombre.
 */
export const VERSION_TEMPRANA = mayor === 0 ? `0.${Math.max(menor, 1)}` : undefined;
