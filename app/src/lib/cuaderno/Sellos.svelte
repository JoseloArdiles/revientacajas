<script lang="ts">
	// El álbum del golpe del día (plan 4.6.5): cuarenta sitios y un sello por cada golpe terminado, sin repetir. Con el
	// álbum lleno empieza la segunda tirada: los mismos cuarenta, en otra tinta.
	//
	// Los dibujos llegan aparte. Mientras tanto, y si no llegaran, cada sello tiene ya su sitio y su número.
	import { onMount } from 'svelte';
	import SelloDeCorreos from './SelloDeCorreos.svelte';
	import type { Sello } from './sellos.ts';

	let { sellos }: { sellos: readonly number[] } = $props();

	const TOTAL = 40;
	const NUMEROS = Array.from({ length: TOTAL }, (_, i) => i + 1);

	let dibujos = $state.raw<readonly Sello[]>([]);
	onMount(() => {
		import('./sellos.ts').then((m) => (dibujos = m.SELLOS), console.error);
	});

	const primera = $derived(sellos.slice(0, TOTAL));
	const segunda = $derived(sellos.slice(TOTAL));

	const conMayuscula = (texto: string) => texto.charAt(0).toUpperCase() + texto.slice(1);
</script>

{#snippet hoja(pegados: readonly number[], deSegunda: boolean)}
	<ol>
		{#each NUMEROS as numero (numero)}
			{@const sello = dibujos[numero - 1]}
			{@const pegado = pegados.includes(numero)}
			<li class={{ pegado }}>
				<span class="solo-lector">Sello {numero}: {pegado ? 'pegado.' : 'por conseguir'}</span>
				{#if pegado}
					<span class="sitio">{#if sello}<SelloDeCorreos {numero} {sello} segunda={deSegunda} />{/if}</span>
					<span class="pie"><span aria-hidden="true">{numero}.</span> {sello ? conMayuscula(sello.nombre) : ''}</span>
				{:else}
					<span class="sitio" aria-hidden="true">{numero}</span>
				{/if}
			</li>
		{/each}
	</ol>
{/snippet}

{#if sellos.length === 0}
	<p>El álbum está vacío. Cada golpe del día terminado pega un sello, y ninguno se repite hasta tenerlos todos.</p>
{:else if segunda.length === 0}
	<p><strong>{sellos.length} de {TOTAL} sellos.</strong> Se pega uno por cada golpe del día terminado.</p>
{:else}
	<p>
		<strong>Álbum completo.</strong> Los golpes del día siguen pegando sellos: los mismos, en otra tinta y con su marca de
		segunda tirada.
	</p>
	<h2>Segunda tirada: {Math.min(segunda.length, TOTAL)} de {TOTAL}</h2>
	{@render hoja(segunda, true)}
	<h2>Primera tirada: {TOTAL} de {TOTAL}</h2>
{/if}
{@render hoja(primera, false)}

<style>
	h2 {
		margin: var(--esp-5) 0 0;
		font-size: 1.25rem;
	}
	ol {
		display: grid;
		/* En un móvil caben tres por fila. */
		grid-template-columns: repeat(auto-fill, minmax(min(6.5rem, 25vw), 1fr));
		gap: var(--esp-4) var(--esp-3);
		max-width: 60rem;
		margin: var(--esp-4) 0 0;
		padding: var(--esp-4);
		border-radius: var(--radio-puerta);
		background: var(--hoja);
		color: var(--texto);
		list-style: none;
	}
	li {
		max-width: none;
	}
	.sitio {
		display: grid;
		place-items: center;
		aspect-ratio: 102 / 122;
		font-family: var(--fuente-titulos);
	}
	li:not(.pegado) .sitio {
		border: 2px dashed color-mix(in oklab, var(--borde), transparent 55%);
		color: var(--texto-tenue);
	}
	.pie {
		display: block;
		margin-top: var(--esp-1);
		font-size: 0.875rem;
		line-height: 1.3;
		text-align: center;
	}
</style>
