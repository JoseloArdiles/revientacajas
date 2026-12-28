<script lang="ts">
	// El Cuaderno dentro de una caja (plan 4.9.5): un panel a la derecha, encima de las ruedas y nunca del código.
	// No es un diálogo: se puede dejar abierto y seguir contestando. Sus enlaces no sacan de la caja.
	import { onMount } from 'svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Cuaderno from './Cuaderno.svelte';
	import { esSeccion, type Seccion } from './cuaderno.ts';

	let { alCerrar }: { alCerrar: () => void } = $props();

	let seccion = $state<Seccion>('apuntes');
	let cual = $state<string>();
	let titulo: HTMLElement;
	let antes: Element | null = null;

	onMount(() => {
		antes = document.activeElement;
		titulo.focus();
	});

	function cerrar() {
		alCerrar();
		if (antes instanceof HTMLElement) antes.focus();
	}

	/** Un enlace del Cuaderno pasa de hoja aquí mismo. */
	function enlaces(e: MouseEvent) {
		if (e.defaultPrevented || e.ctrlKey || e.metaKey || e.shiftKey || e.button !== 0) return;
		const enlace = e.target instanceof Element ? e.target.closest('a') : null;
		const [, raiz, parte = '', hoja] = enlace?.pathname.split('/') ?? [];
		if (raiz !== 'cuaderno' || !esSeccion(parte)) return;
		e.preventDefault();
		seccion = parte;
		cual = hoja && decodeURIComponent(hoja);
	}
</script>

<!-- El clic es el de sus enlaces, que ya funcionan con el teclado. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<section
	class="panel"
	aria-labelledby="titulo-cuaderno"
	onclick={enlaces}
	onkeydown={(e) => {
		if (e.key !== 'Escape' || e.defaultPrevented) return;
		e.preventDefault();
		cerrar();
	}}
>
	<header>
		<h2 id="titulo-cuaderno" bind:this={titulo} tabindex="-1"><Icono nombre="cuaderno" />Cuaderno</h2>
		<button class="boton boton--secundario" onclick={cerrar}><Icono nombre="quitar" />Cerrar</button>
	</header>
	<Cuaderno {seccion} {cual} alCerrar={() => (cual = undefined)} />
</section>

<style>
	.panel {
		position: fixed;
		z-index: 20;
		inset: 0 0 0 auto;
		width: min(36rem, 46vw);
		overflow: auto;
		background: var(--esmalte);
		box-shadow:
			var(--puerta),
			inset 1px 0 0 var(--borde);
		animation: entrar var(--dur-base) var(--curva-salida);
	}
	@keyframes entrar {
		from {
			transform: translateX(2rem);
			opacity: 0;
		}
	}
	/* Reducidas: aparece en su sitio (5.7.5). */
	:global(:root[data-movimiento='reducido']) .panel {
		animation-name: aparecer;
	}
	@keyframes aparecer {
		from {
			opacity: 0;
		}
	}
	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3);
		padding: var(--esp-4) var(--esp-5) 0;
	}
	h2 {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		margin: 0;
		font-size: 1.375rem;
	}
	@media (max-width: 899px) {
		.panel {
			width: 100%;
		}
	}
</style>
