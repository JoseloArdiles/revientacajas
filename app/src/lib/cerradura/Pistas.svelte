<script lang="ts">
	// Las pistas de una rueda (P21, plan 4.6.6). Van en orden y sin tapar el código: la primera dice qué
	// concepto está en juego; la segunda, qué líneas deciden; la tercera, un caso parecido ya resuelto. Lo que
	// cuestan se descuenta de lo que da la rueda, nunca del monedero.
	import type { Personaje } from '#lib/nucleo/motor.ts';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import * as textos from '#lib/textos.ts';
	import { pistaGratis, type ConRuedas } from './cerradura.svelte.ts';

	interface Props {
		foto: ConRuedas;
		quien: Personaje;
		ocupado: boolean;
		alPedir: () => void;
		alCerrar: () => void;
	}

	let { foto, quien, ocupado, alPedir, alCerrar }: Props = $props();

	const QUE_HACE = [
		'Te dice qué concepto está en juego y qué preguntarte.',
		'Marca en el código las líneas que deciden.',
		'Un caso parecido, no igual, resuelto y comentado.'
	];
	const TOTAL = QUE_HACE.length;

	const tuerto = $derived(foto.tuerto);
	const siguiente = $derived(tuerto?.siguiente);
	const usadas = $derived(tuerto?.abiertas.length ?? 0);
	const gratis = $derived(pistaGratis(foto));
	const seQueda = $derived(quien === 'Jefe' ? 'El Jefe se queda' : 'El Tuerto se queda');

	let titulo: HTMLElement;
	$effect(() => titulo.focus());
</script>

<svelte:window
	onkeydown={(e) => {
		if (e.key !== 'Escape' || e.defaultPrevented) return;
		e.preventDefault();
		alCerrar();
	}}
/>

<aside aria-labelledby="titulo-pistas">
	<h2 id="titulo-pistas" bind:this={titulo} tabindex="-1">Pistas</h2>
	<Bocadillo
		{quien}
		texto={quien === 'Jefe'
			? 'Te ayudo, pero me quedo una parte.'
			: 'Psst. ¿Atascado? Yo vendo pistas, no milagros.'}
		pequeno
	/>
	{#if siguiente}
		<p>
			Esta rueda da {textos.monedas(siguiente.de)}. Las pistas se pagan con una parte de ellas, nunca con
			tu monedero.
		</p>
	{/if}
	<ol>
		{#each QUE_HACE as que, i (i)}
			{@const nivel = i + 1}
			{@const nombre = textos.pista(nivel)}
			<li>
				<h3>{nombre}</h3>
				<p>{que}</p>
				{#if nivel <= usadas}
					<p class="usada"><Icono nombre="exito" tam={20} />Ya la has usado en esta rueda.</p>
				{:else if nivel === siguiente?.nivel}
					<p>
						{gratis
							? 'Esta vez no cuesta nada.'
							: `${seQueda} ${siguiente.coste} de las ${textos.monedas(siguiente.de)}.`}
					</p>
					<button class="boton boton--secundario" disabled={ocupado} onclick={alPedir}>
						{nivel === 1 ? 'Usar el estetoscopio' : nivel === 2 ? 'Usar los rayos X' : 'Ver la chuleta'}
					</button>
				{:else if siguiente && nivel > siguiente.nivel && nivel <= TOTAL}
					<p class="tenue">Disponible después de la anterior.</p>
				{:else}
					<p class="tenue">Esta rueda no la tiene.</p>
				{/if}
			</li>
		{/each}
	</ol>
	<p class="tenue">La explicación completa llega siempre al final, con pistas o sin ellas.</p>
	<button class="boton boton--secundario" onclick={alCerrar}>Cerrar las pistas</button>
</aside>

<style>
	aside {
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	h3 {
		margin: 0;
		font-size: 1.125rem;
	}
	p {
		margin: var(--esp-1) 0 0;
	}
	aside > p {
		margin: var(--esp-4) 0;
	}
	ol {
		display: grid;
		gap: var(--esp-4);
		margin: 0;
		padding: 0 0 0 1.5rem;
	}
	li::marker {
		color: var(--laton);
		font-weight: 700;
	}
	li .boton {
		margin-top: var(--esp-2);
		background: var(--esmalte);
	}
	.usada {
		display: flex;
		align-items: center;
		gap: 6px;
		color: var(--exito);
		font-weight: 600;
	}
	.tenue {
		color: var(--texto-tenue);
	}
</style>
