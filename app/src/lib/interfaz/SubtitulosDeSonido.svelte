<script lang="ts">
	// Los subtítulos de sonido (CMP-28, plan 5.13.7): lo que suena, abajo a la izquierda y entre corchetes. Va una sola
	// vez, en el marco, y es también quien pone en marcha el sonido.
	//
	// Las líneas van en fila, para tapar lo menos posible. En una ventana estrecha, donde los botones se quedan pegados
	// abajo, tienen su propia franja: `--banda-sonido` es su alto, y lo que se pega abajo lo deja libre.
	//
	// Un diálogo abierto (los ajustes, una escena) tapa todo lo demás. Por eso la lista va en la capa de encima del
	// navegador (`popover`), y se vuelve a poner arriba del todo con cada línea nueva y con cada diálogo que se abre.
	//
	// El lector de pantalla no la lee: ya recibe cada cosa con su propio texto, y dos veces solo estorbaría.
	import { onMount } from 'svelte';
	import { comoSeLee } from '#lib/audio/subtitulos.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';

	let lista: HTMLUListElement;

	function encima() {
		// Un navegador viejo no tiene `popover`: la lista se ve igual, solo que detrás de los diálogos.
		if (!lista?.showPopover) return;
		if (lista.matches(':popover-open')) lista.hidePopover();
		if (sonido.lineas.length > 0) lista.showPopover();
	}

	$effect(encima);

	onMount(() => {
		const alAbrir = (e: Event) => {
			if (e.target instanceof HTMLDialogElement && e.target.open) encima();
		};
		document.addEventListener('toggle', alAbrir, true);
		const parar = sonido.iniciar();
		return () => {
			document.removeEventListener('toggle', alAbrir, true);
			parar();
		};
	});
</script>

<ul
	bind:this={lista}
	popover="manual"
	class={[
		'subtitulos-de-sonido',
		{ activos: ajustes.sonido.subtitulos, grande: ajustes.sonido.subtitulosTamano === 'grande' }
	]}
	aria-hidden="true"
	data-testid="subtitulos-de-sonido"
>
	{#each sonido.lineas as linea (linea.texto)}
		<li>{comoSeLee(linea)}</li>
	{/each}
</ul>

<style>
	ul {
		position: fixed;
		z-index: 45;
		inset: auto auto calc(var(--esp-2) + env(safe-area-inset-bottom)) var(--esp-3);
		/* Lo que el navegador le pone a un `popover`: caja, fondo y barras. */
		overflow: visible;
		border: 0;
		background: none;
		color: inherit;
		/* Si no caben en una fila, las que no caben suben a otra. */
		display: flex;
		flex-wrap: wrap-reverse;
		gap: var(--esp-1);
		max-width: calc(100vw - 2 * var(--esp-3));
		margin: 0;
		padding: 0;
		font-size: 1rem;
		list-style: none;
		/* Se puede pulsar lo que quede debajo: nunca estorba. */
		pointer-events: none;
	}
	.grande {
		font-size: 1.5rem;
	}
	li {
		padding: 2px 12px;
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow:
			var(--grabado),
			0 0 0 1px var(--borde);
		color: var(--texto);
		font-weight: 600;
		line-height: 1.5;
	}
	@media (max-width: 599px) {
		:global(:root:has(.subtitulos-de-sonido.activos)) {
			--banda-sonido: 1.75rem;
		}
		:global(:root:has(.subtitulos-de-sonido.activos.grande)) {
			--banda-sonido: 2.25rem;
		}
		ul {
			bottom: calc(2px + env(safe-area-inset-bottom));
			left: var(--esp-2);
			gap: 2px var(--esp-1);
			max-width: calc(100vw - 2 * var(--esp-2));
			font-size: 0.875rem;
		}
		.grande {
			font-size: 1.25rem;
		}
		li {
			padding: 1px 8px;
			line-height: 1.4;
		}
	}
	@media print {
		ul {
			display: none;
		}
	}
</style>
