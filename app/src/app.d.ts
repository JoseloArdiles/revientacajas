// Tipos globales de SvelteKit. Ver https://svelte.dev/docs/kit/types#app.d.ts
declare global {
	namespace App {
		interface PageState {
			/** La lámina que está ampliada, delante de la pantalla en la que se estaba. */
			lamina?: string;
		}
	}
}

export {};
