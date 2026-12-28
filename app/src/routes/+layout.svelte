<script lang="ts">
	// El marco de todas las pantallas: carga el tema y empieza a seguir los ajustes de aspecto.
	//
	// Los CSS se importan aquí, en el `+layout` raíz, para que SvelteKit los enlace en el
	// <head> de la página: el navegador no pinta nada hasta tenerlos (spike S8, sin destello).
	// `fuentes.css` solo declara las fuentes (spike S11): cada una se descarga cuando se usa.
	import '#lib/tema/fuentes.css';
	import '#lib/tema/tokens.css';
	import '#lib/tema/base.css';
	import { onMount, type Component, type Snippet } from 'svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { esAtajo } from '#lib/cerradura/teclas.ts';
	import { paneles } from '#lib/interfaz/paneles.svelte.ts';
	import SubtitulosDeSonido from '#lib/interfaz/SubtitulosDeSonido.svelte';
	import Telegramas from '#lib/interfaz/Telegramas.svelte';
	import { esEscritorio, interceptarEnlacesExternos } from '#lib/plataforma.ts';
	import { iniciarSinConexion } from '#lib/sin-conexion.ts';

	let { children }: { children: Snippet } = $props();

	/** Una dirección de prueba, no la del juego (plan 6.11.4). */
	const dePrueba = location.hostname.endsWith('.workers.dev');

	// `iniciar` lee lo guardado y se queda escuchando al sistema, al reloj y a las otras pestañas.
	// Lo que devuelve lo para si este marco desaparece (no pasa nunca, pero así queda limpio).
	onMount(() => ajustes.iniciar());

	// En el escritorio, los enlaces externos se abren en el navegador del sistema y nunca dentro
	// de la ventana del juego (plan 6.10.3, spike S9). En la web no hace nada.
	onMount(() => interceptarEnlacesExternos());

	// En el escritorio, Ctrl con la rueda, + o - agranda la ventana entera (plan 3.12.9). En la web lo hace el navegador.
	onMount(() => {
		if (esEscritorio()) import('#lib/zoom.svelte.ts').then((m) => m.seguirElZoom(), console.error);
	});

	// El service worker solo en las compilaciones web con la bandera (spike S7); sin ella, se
	// retira el que hubiera. Nunca en el escritorio ni en `npm run dev`.
	onMount(() => iniciarSinConexion());

	/** Los atajos y los avisos recientes: se descargan la primera vez que se pide uno, y se quedan. */
	let Ventanas = $state.raw<Component>();
	$effect(() => {
		if (!paneles.abierto || Ventanas) return;
		import('#lib/interfaz/Ventanas.svelte').then(
			(m) => (Ventanas = m.default),
			(e) => {
				console.error(e);
				paneles.abierto = undefined;
			}
		);
	});

	/** Lo primero con el teclado: pasar la barra, o el menú, de una vez (WCAG 2.4.1). */
	function alContenido(e: MouseEvent) {
		e.preventDefault();
		const main = document.querySelector('main');
		if (!main) return;
		main.tabIndex = -1;
		main.focus();
	}

	/** Al pasar con las flechas de una opción a otra, Safari deja de enseñar el foco: quitarlo y ponerlo lo arregla. */
	function ensenarFoco() {
		const opcion = document.activeElement;
		if (!(opcion instanceof HTMLInputElement) || opcion.type !== 'radio' || opcion.matches(':focus-visible')) return;
		opcion.blur();
		opcion.focus();
	}

	function teclas(e: KeyboardEvent) {
		// En el fotograma siguiente el navegador ya ha pasado a la otra, y todavía no la ha pintado.
		if (e.key.startsWith('Arrow')) requestAnimationFrame(ensenarFoco);
		if ((e.key !== '?' && e.key !== 'F1') || !esAtajo(e)) return;
		e.preventDefault();
		paneles.abierto = 'atajos';
	}
</script>

<svelte:window onkeydown={teclas} />

<a class="saltar" href="#contenido" onclick={alContenido}>Saltar al contenido</a>

{#if dePrueba}
	{#await import('#lib/interfaz/VersionDePrueba.svelte') then { default: VersionDePrueba }}
		<VersionDePrueba />
	{/await}
{/if}
{@render children()}

<Ventanas />
<SubtitulosDeSonido />
<Telegramas />
