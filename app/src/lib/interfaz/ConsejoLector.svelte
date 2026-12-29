<script lang="ts">
	// Los consejos para lector de pantalla (plan 3.12.9): uno, plegado, donde más falta hace. Solo salen si se piden en
	// Ajustes: a quien ya se maneja con su lector le estorbarían.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';

	const CONSEJOS = {
		codigo:
			'Para leer código, sube el nivel de puntuación de tu lector a «Todo»: así dice las llaves, los puntos y coma y las exclamaciones.',
		editor:
			'Pide a tu lector que diga la sangría de cada línea, y sube su puntuación a «Todo». Para salir del editor, Escape y después Tab.',
		lamina:
			'Al pasar de paso se lee sola su explicación. Para saber cómo queda todo, abre «Descripción exacta del paso», o elige «Ver como tabla» y recórrela celda a celda.',
		mensaje:
			'El mensaje está en inglés y sus notas, en español: si tu lector tiene las dos voces, cambia él solo. A las notas se llega con Tab, y de una a otra se pasa con las flechas.',
		escena:
			'Cada frase se lee sola al salir, y el foco se queda en «Siguiente». Si se te escapa alguna, está en «Ver lo que se ha dicho».'
	};

	let { sobre }: { sobre: keyof typeof CONSEJOS } = $props();
</script>

{#if ajustes.valores.consejosLector}
	<details>
		<summary>Consejo para lector de pantalla</summary>
		<p>{CONSEJOS[sobre]}</p>
	</details>
{/if}

<style>
	summary {
		align-content: center;
		min-height: var(--zona-pulsable);
		cursor: pointer;
	}
	p {
		max-width: var(--medida);
		margin: 0;
	}
</style>
