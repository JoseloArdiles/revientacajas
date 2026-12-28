<script lang="ts">
	// Las pistas de una rueda (P21, plan 4.6.6). Van en orden y sin tapar el código: la primera dice qué
	// concepto está en juego; la segunda, qué líneas deciden; la tercera, un caso parecido ya resuelto. Lo que
	// cuestan se descuenta de lo que da la rueda, nunca del monedero.
	//
	// Aparte, y solo donde sirve de algo, el silenciador (3.4.6): no es una pista, y ese sí se paga del monedero.
	import { tick } from 'svelte';
	import * as genero from '#lib/coleccion/genero.ts';
	import Silenciador from '#lib/coleccion/Silenciador.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import type { Personaje } from '#lib/nucleo/motor.ts';
	import Carrito from '#lib/personajes/Carrito.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import * as textos from '#lib/textos.ts';
	import { pistaGratis, type ConRuedas } from './cerradura.svelte.ts';

	interface Props {
		foto: ConRuedas;
		quien: Personaje;
		ocupado: boolean;
		alPedir: () => void;
		alComprarSilenciador: () => Promise<void>;
		alPonerSilenciador: () => Promise<void>;
		alCerrar: () => void;
		/** Lleva hasta la lámina que han abierto los rayos X. */
		alVerLamina: (id: string) => void;
	}

	let { foto, quien, ocupado, alPedir, alComprarSilenciador, alPonerSilenciador, alCerrar, alVerLamina }: Props = $props();

	const QUE_HACE = [
		'Te dice qué concepto está en juego y qué preguntarte.',
		'Marca en el código las líneas que deciden.',
		'Un caso parecido, no igual, resuelto y comentado.'
	];
	const TOTAL = QUE_HACE.length;

	const tuerto = $derived(foto.tuerto);
	const siguiente = $derived(tuerto?.siguiente);
	const lamina = $derived(tuerto?.abiertas.find((p) => p.guion)?.guion);
	const usadas = $derived(tuerto?.abiertas.length ?? 0);
	const gratis = $derived(pistaGratis(foto));
	const seQueda = $derived(quien === 'Jefe' ? 'El Jefe se queda' : 'El Tuerto se queda');

	const lleva = $derived(juego.vista?.silenciadores ?? 0);
	const monedas = $derived(juego.vista?.monedas ?? 0);
	const faltan = $derived(genero.loQueFalta(genero.PRECIO_SILENCIADOR, monedas));

	let titulo: HTMLElement;
	let tituloDelSilenciador = $state<HTMLElement>();
	$effect(() => titulo.focus());

	async function poner() {
		await alPonerSilenciador();
		await tick();
		// El botón ya no está.
		if (foto.silenciador === 'puesto') tituloDelSilenciador?.focus();
	}
</script>

<svelte:window
	onkeydown={(e) => {
		// Con un diálogo delante, Escape lo cierra a él.
		if (e.key !== 'Escape' || e.defaultPrevented || document.querySelector('dialog[open]')) return;
		e.preventDefault();
		alCerrar();
	}}
/>

<aside aria-labelledby="titulo-pistas">
	<div class="cabecera">
		<h2 id="titulo-pistas" bind:this={titulo} tabindex="-1">Pistas</h2>
		{#if quien === 'Tuerto'}<div class="carrito"><Carrito {usadas} silenciador={!!foto.silenciador && foto.silenciador !== 'puesto'} /></div>{/if}
	</div>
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
				<p>{que}{#if nivel === 2 && siguiente?.con_lamina}{' '}Y abre la lámina justo antes.{/if}</p>
				{#if nivel <= usadas}
					<p class="usada"><Icono nombre="exito" tam={20} />Ya la has usado en esta rueda.</p>
					{#if nivel === 2 && lamina}
						<button class="boton boton--secundario" onclick={() => alVerLamina(lamina)}>Ir a la lámina</button>
					{/if}
				{:else if nivel === siguiente?.nivel}
					<p>
						{gratis
							? 'Esta vez no cuesta nada.'
							: siguiente.de === 1
								? `${seQueda} la moneda.`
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
	{#if foto.silenciador && quien === 'Tuerto'}
		<section class="silenciador" aria-labelledby="titulo-silenciador">
			<div class="pieza"><Silenciador hueco={foto.silenciador !== 'puesto' && lleva === 0} /></div>
			<div>
				<h3 id="titulo-silenciador" bind:this={tituloDelSilenciador} tabindex="-1">Silenciador</h3>
				<p>Si esta combinación falla, no se enciende el piloto. Se gasta al probar.</p>
				{#if foto.silenciador === 'puesto'}
					<p class="usada"><Icono nombre="exito" tam={20} />Puesto.</p>
				{:else}
					<p>{genero.silenciadores(lleva)}.</p>
					{#if lleva === 0 && faltan}
						<p class="tenue">Cuesta {textos.monedas(genero.PRECIO_SILENCIADOR)} de tu monedero. {faltan}.</p>
					{:else}
						<button
							class="boton boton--secundario"
							aria-disabled={ocupado}
							onclick={() => void (lleva > 0 ? poner() : alComprarSilenciador())}
						>
							{lleva > 0 ? 'Poner el silenciador' : `Comprar un silenciador por ${genero.PRECIO_SILENCIADOR}`}
						</button>
					{/if}
				{/if}
			</div>
		</section>
	{/if}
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
	/* El carrito, a la altura del título. En un móvil es más pequeño, para no empujar las pistas hacia abajo. */
	.cabecera {
		display: flex;
		align-items: end;
		justify-content: space-between;
		gap: var(--esp-4);
		margin-bottom: var(--esp-3);
	}
	.carrito {
		width: 8rem;
		margin-top: calc(-1 * var(--esp-3));
	}
	@media (max-width: 40rem) {
		.carrito {
			width: 5rem;
		}
	}
	h2 {
		margin: 0;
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
	.silenciador {
		display: grid;
		grid-template-columns: 4.5rem minmax(0, 1fr);
		gap: var(--esp-4);
		margin-top: var(--esp-5);
		padding-top: var(--esp-4);
		border-top: 1px solid color-mix(in srgb, var(--borde) 45%, transparent);
	}
	.pieza {
		padding-top: var(--esp-1);
	}
	li .boton,
	.silenciador .boton {
		hyphens: manual;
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
