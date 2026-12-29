<script lang="ts">
	// Los avisos que hay ahora (CMP-10), como mucho tres. Va una sola vez, en el marco de la aplicación: la región
	// `role="status"` tiene que estar desde el principio para que el lector de pantalla diga lo que entra en ella.
	//
	// No quitan el foco ni lo tapan: si lo que tiene el foco cae debajo, se van a la otra punta de la pantalla.
	import { untrack } from 'svelte';
	import { avisos } from './avisos.svelte.ts';
	import Telegrama from './Telegrama.svelte';

	let region: HTMLElement;
	let abajo = $state(false);
	let puntero = false;
	let foco = false;
	/** De dónde venía el foco, para devolverlo al cerrar el último. */
	let volver: HTMLElement | undefined;

	function alDia() {
		if (puntero || foco) avisos.parar();
		else avisos.seguir();
	}

	function mirarFoco() {
		const activo = document.activeElement;
		if (!activo || activo === document.body || region.contains(activo)) return;
		// Con el ratón no hay foco que tapar: en Safari se lo queda todo el grupo donde se ha pulsado.
		if (!activo.matches(':focus-visible')) return;
		const a = activo.getBoundingClientRect();
		const r = region.getBoundingClientRect();
		// Algo tan grande como la página, que tiene el foco al «Saltar al contenido» y, en Safari, al pulsar un botón
		// con el ratón, queda debajo en las dos puntas: no hay adónde irse.
		if (a.width > innerWidth - r.width && a.height > innerHeight - r.height) return;
		const tapa = a.right > r.left && a.left < r.right && a.bottom > r.top && a.top < r.bottom;
		if (r.height > 0 && tapa) abajo = !abajo;
	}

	// Al entrar uno, puede caer encima de lo que tiene el foco. Sin `untrack`, cambiar de punta volvería a mirar, y si
	// en la otra también tapa, no acabaría nunca.
	$effect(() => {
		if (avisos.visibles.length) untrack(mirarFoco);
		else abajo = false;
	});

	function cerrar(id: number) {
		const dentro = region.contains(document.activeElement);
		avisos.quitar(id);
		if (!dentro) return;
		// El botón que tenía el foco se va: que no se pierda.
		requestAnimationFrame(() => {
			const otro = region.querySelector<HTMLElement>('button');
			(otro ?? volver)?.focus();
			// Un botón que desaparece no siempre avisa de que ha perdido el foco.
			foco = region.contains(document.activeElement);
			alDia();
		});
	}
</script>

<svelte:document onfocusin={mirarFoco} />

<!-- `aria-atomic="false"`: al entrar uno, solo se lee ese. -->
<div
	bind:this={region}
	class={['telegramas', { abajo }]}
	role="status"
	aria-atomic="false"
	onpointerenter={() => {
		puntero = true;
		alDia();
	}}
	onpointerleave={() => {
		puntero = false;
		alDia();
	}}
	onfocusin={(e) => {
		if (e.relatedTarget instanceof HTMLElement && !region.contains(e.relatedTarget)) {
			volver = e.relatedTarget;
		}
		foco = true;
		alDia();
	}}
	onfocusout={(e) => {
		foco = e.relatedTarget instanceof Node && region.contains(e.relatedTarget);
		alDia();
	}}
>
	{#each avisos.visibles as aviso (aviso.id)}
		<div class="puesto"><Telegrama {aviso} alCerrar={() => cerrar(aviso.id)} /></div>
	{/each}
</div>

<style>
	.telegramas {
		position: fixed;
		z-index: 40;
		/* Debajo de la barra de arriba. */
		top: 5.5rem;
		right: var(--esp-5);
		width: min(26rem, calc(100vw - 2 * var(--esp-3)));
	}
	.telegramas.abajo {
		top: auto;
		right: auto;
		bottom: var(--esp-5);
		left: var(--esp-5);
	}
	/* Con margen y no con `gap`: vacía, la región no ocupa nada. */
	.puesto + .puesto {
		margin-top: var(--esp-3);
	}
	.puesto {
		animation: entrar var(--dur-base) var(--curva-salida);
	}
	@keyframes entrar {
		from {
			opacity: 0;
			transform: translateY(-12px);
		}
	}
	:global(:root[data-movimiento='reducido']) .puesto {
		animation: aparecer var(--dur-rapida) linear;
	}
	@keyframes aparecer {
		from {
			opacity: 0;
		}
	}
	@media (max-width: 599px) {
		.telegramas {
			top: var(--esp-3);
			right: var(--esp-3);
		}
		.telegramas.abajo {
			bottom: var(--esp-3);
			left: var(--esp-3);
		}
	}
</style>
