<script lang="ts">
	// El marco de todas las pantallas: carga el tema y empieza a seguir los ajustes de aspecto.
	//
	// Los dos CSS se importan aquí, en el `+layout` raíz, para que SvelteKit los enlace en el
	// <head> de la página: el navegador no pinta nada hasta tenerlos (spike S8, sin destello).
	import '#lib/tema/tokens.css';
	import '#lib/tema/base.css';
	import { onMount, type Snippet } from 'svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';

	let { children }: { children: Snippet } = $props();

	// `iniciar` lee lo guardado y se queda escuchando al sistema, al reloj y a las otras pestañas.
	// Lo que devuelve lo para si este marco desaparece (no pasa nunca, pero así queda limpio).
	onMount(() => ajustes.iniciar());
</script>

{@render children()}
