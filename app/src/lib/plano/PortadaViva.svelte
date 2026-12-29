<script lang="ts">
	// Lo que hace la portada (P01, plan 4.4.1) cuando ya está pintada: la aguja del dial sigue al menú, las flechas lo
	// recorren, los pestillos llevan a su distrito y, si el navegador no promete guardar la partida, se dice. Se descarga
	// después para que la primera pantalla del juego no pese más; hasta que llega, el menú funciona igual.
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import type { Permanencia } from '#lib/partidas/navegador.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { rutaDeParada } from '#lib/rutas.ts';
	import { DE_ENTRADA, haciaDonde, saltos, TARDA } from './aguja.ts';

	interface Props {
		/** Donde están el menú y la puerta. */
		portada: HTMLElement;
		/** Cuántas insignias hay en el estuche. Se sabe cuando llega la colección. */
		insignias?: string;
	}
	let { portada, insignias = $bindable() }: Props = $props();

	/** Los tics que se oyen al girar, como mucho: más juntos, son un zumbido. */
	const TICS = 4;

	let permanencia = $state<Permanencia>();

	$effect(() => {
		void juego.vista;
		if (!juego.conColeccion) return;
		// Las mismas que enseña el estuche: en la web no se cuentan las que solo se consiguen en el escritorio.
		const suyas = juego.motor.estuche().filter((i) => !i.solo_escritorio || i.conseguida !== null || esEscritorio());
		insignias = `${suyas.filter((i) => i.conseguida !== null).length} de ${suyas.length} en el estuche`;
	});

	let mira = DE_ENTRADA;

	/** Gira la aguja hasta apuntar a la opción del menú sobre la que está `e`. El pie del menú no la mueve. */
	function apuntar(e: Event) {
		const opcion = (e.target as Element).closest('section a');
		const dial = portada.querySelector('.hoja')?.getBoundingClientRect();
		const aguja = portada.querySelector<SVGElement>('.puerta-camara:not(.abierta) .aguja');
		// En estrecho no hay puerta.
		if (!opcion || !dial?.width || !aguja) return;
		// El centro del dial, en las medidas del dibujo (600 de lado).
		const centro = [dial.left + dial.width / 2, dial.top + (dial.height * 302) / 600] as const;
		const antes = mira;
		mira = haciaDonde(centro, opcion.getBoundingClientRect());
		const cuantos = saltos(antes, mira);
		if (cuantos === 0) return;
		const movimiento = ajustes.resuelto?.movimiento ?? 'completo';
		aguja.style.transition = movimiento === 'completo' ? `transform ${TARDA}ms steps(${cuantos}, jump-start)` : 'none';
		aguja.style.transform = `rotate(${mira}deg)`;
		if (movimiento === 'ninguno') return;
		const tics = movimiento === 'completo' ? Math.min(cuantos, TICS) : 1;
		for (let i = 0; i < tics; i++) setTimeout(() => sonido.tocar('dial_trinquete'), (i * TARDA) / tics);
	}

	/** Las flechas arriba y abajo, además de `Tab`. */
	function flechas(e: KeyboardEvent) {
		const paso = { ArrowDown: 1, ArrowUp: -1 }[e.key];
		if (!paso || e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return;
		const opciones = [...portada.querySelectorAll<HTMLElement>('nav :is(a, button):not(dialog *)')];
		const cual = opciones.indexOf(document.activeElement as HTMLElement);
		// Sin nada elegido, abajo entra en el menú. Si la página no cabe, antes es para bajar por ella.
		const cabe = document.documentElement.scrollHeight <= innerHeight;
		if (cual < 0 && (paso < 0 || !cabe || document.activeElement !== document.body)) return;
		e.preventDefault();
		opciones[cual + paso]?.focus();
	}

	const pestilloDe = (e: Event) => (e.target as Element).closest<SVGElement>('.puerta-camara g[style*="--cual"]');

	/** Con el puntero, cada pestillo de la puerta abre la ficha de su distrito. Con el teclado, están en el plano. */
	function alPestillo(e: Event) {
		const pestillo = pestilloDe(e);
		if (!pestillo || !juego.vista) return;
		void goto(rutaDeParada(Number(pestillo.style.getPropertyValue('--cual')) + 1));
	}

	function alPasar(e: Event) {
		apuntar(e);
		const pestillo = pestilloDe(e);
		if (!pestillo || !juego.vista || pestillo.style.cursor) return;
		pestillo.style.cursor = 'pointer';
		const cual = Number(pestillo.style.getPropertyValue('--cual')) + 1;
		const rotulo = document.createElementNS('http://www.w3.org/2000/svg', 'title');
		rotulo.textContent = juego.vista.paradas.find((p) => p.parada === cual)?.nombre ?? '';
		pestillo.prepend(rotulo);
	}

	onMount(() => {
		const fin = new AbortController();
		const { signal } = fin;
		portada.addEventListener('focusin', apuntar, { signal });
		portada.addEventListener('pointerover', alPasar, { signal });
		portada.addEventListener('click', alPestillo, { signal });
		// En el escritorio, las partidas son archivos: nadie los borra por su cuenta.
		if (!esEscritorio()) {
			import('#lib/partidas/navegador.ts').then(async (m) => (permanencia = await m.permanencia()), console.error);
		}
		return () => fin.abort();
	});
</script>

<svelte:window onkeydown={flechas} />

{#if juego.vista && permanencia === 'puede_borrarse'}
	<p class="aviso">
		Tu navegador puede borrar esta partida. Si es una ventana privada, lo hará al cerrarla.
		<a href="/ajustes/datos">Guarda una copia desde Ajustes</a>.
	</p>
{:else if permanencia === 'sin_almacenamiento'}
	<p class="aviso">
		Este navegador no deja guardar partidas en esta ventana. Abre el juego en una ventana normal para no perder la tuya.
	</p>
{/if}

<style>
	.aviso {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
