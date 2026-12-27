<script lang="ts">
	// Una escena de diálogo (P04, plan 4.4.4): frases cortas, se avanza a mano y siempre se puede saltar. Va por
	// encima de la pantalla en la que se está, en un `<dialog>`: el foco no se sale de ella y Escape la salta. La del
	// final de la historia es la única que pregunta antes de saltarse.
	import { onMount } from 'svelte';
	import Pregunta from '#lib/cerradura/Pregunta.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import EnVozAlta from '#lib/interfaz/EnVozAlta.svelte';
	import { PERSONAJES } from '#lib/interfaz/personajes.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import type { Escena, Parada } from '#lib/nucleo/motor.ts';
	import Busto from '#lib/personajes/Busto.svelte';
	import { gestoDe } from '#lib/personajes/gestos.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { pasosDe, type Tono } from './escena.ts';
	import Fondo from './Fondo.svelte';

	interface Props {
		escena: Escena;
		/** Dónde pasa. */
		parada: Parada;
		/** En el Archivo Municipal, en cuál de sus dos salas. */
		sala?: string;
		/** Vista o saltada: es lo mismo. */
		alTerminar: () => void;
	}

	let { escena, parada, sala, alTerminar }: Props = $props();

	const id = $props.id();
	let dialogo: HTMLDialogElement;
	let cual = $state(0);
	let tono = $state<Tono>();
	let falta = $state(false);
	/** Los pasos en los que se ha mirado de cerca. */
	let mirado = $state(false);
	let preguntaAlSaltar = $state(false);

	const pasos = $derived(pasosDe(escena, tono));
	const paso = $derived(pasos[cual]);
	const ultimo = $derived(cual >= pasos.length - 1);
	const dichos = $derived(pasos.slice(0, cual));
	/** Quien ha hablado el último sigue en el escenario mientras se contesta o se cuenta algo. */
	const enEscena = $derived.by(() => {
		for (const { bloque } of pasos.slice(0, cual + 1).reverse()) {
			if (bloque.tipo === 'Dialogo') return bloque;
		}
		return undefined;
	});
	const habla = $derived(paso?.bloque.tipo === 'Dialogo');

	onMount(() => {
		dialogo.showModal();
		// La de la cámara tiene su propia música.
		if (escena.cuando.tipo === 'Giro') return sonido.enLaSala('banco-camara');
	});

	function siguiente() {
		if (paso?.bloque.tipo === 'Eleccion' && !tono) {
			falta = true;
			return;
		}
		falta = false;
		mirado = false;
		if (ultimo) alTerminar();
		else cual += 1;
	}

	function saltar() {
		if (escena.cuando.tipo === 'Giro') preguntaAlSaltar = true;
		else alTerminar();
	}

	function mirar(pista: number) {
		mirado = true;
		void juego
			.jugar({ tipo: 'RegistrarExploracion', exploracion: { tipo: 'PistaDelGiro', numero: pista } })
			.catch(console.error);
	}
</script>

<!-- Escape salta la escena, como el botón. -->
<dialog
	bind:this={dialogo}
	aria-labelledby={id}
	oncancel={(e) => {
		e.preventDefault();
		saltar();
	}}
>
	<div class="escena">
		<h1 {id} class="solo-lector">{escena.titulo}</h1>
		<div class="escenario" aria-hidden="true">
			<Fondo {parada} {sala} />
			{#if enEscena}
				{#key enEscena.quien}
					<div class={['actor', { habla }]}>
						<Busto quien={enEscena.quien} gesto={gestoDe(enEscena.expresion)} />
					</div>
				{/key}
			{/if}
		</div>

		<div class="papel">
			<!-- La frase entera, de una vez: se lee sola al cambiar, y el foco se queda en «Siguiente». -->
			<div class="frase" aria-live="polite" aria-atomic="true">
				{#if paso?.bloque.tipo === 'Dialogo'}
					<Bocadillo quien={paso.bloque.quien} texto={paso.bloque.texto} sinRetrato />
				{:else if paso?.bloque.tipo === 'Acotacion'}
					<p class="acotacion"><Texto texto={paso.bloque.texto} /></p>
				{/if}
				{#if mirado && paso?.detalle}
					<p class="acotacion detalle"><Texto texto={paso.detalle.texto} /></p>
				{/if}
			</div>
			{#if paso && 'texto' in paso.bloque}<EnVozAlta texto={paso.bloque.texto} que="la escena" />{/if}

			{#if paso?.bloque.tipo === 'Eleccion'}
				<fieldset>
					<legend>¿Qué contestas?</legend>
					{#each paso.bloque.respuestas as respuesta (respuesta.tono)}
						<label>
							<input type="radio" name="{id}-tono" value={respuesta.tono} bind:group={tono} />
							<span class="bola" aria-hidden="true"></span>
							<span><Texto texto={respuesta.texto} /></span>
						</label>
					{/each}
					<p class="falta" role="alert">{falta && !tono ? 'Elige una respuesta para seguir.' : ''}</p>
				</fieldset>
			{:else if paso?.bloque.tipo === 'Pregunta'}
				<!-- Aunque no encaje, se puede seguir. -->
				<Pregunta id={paso.bloque.reto} />
			{/if}

			<div class="mandos">
				<!-- svelte-ignore a11y_autofocus -->
				<button
					autofocus
					class={['boton', paso?.bloque.tipo === 'Pregunta' ? 'boton--secundario' : 'boton--principal']}
					onclick={siguiente}
				>
					{paso?.bloque.tipo === 'Eleccion' ? 'Contestar' : ultimo ? 'Terminar' : 'Siguiente'}
				</button>
				{#if paso?.detalle && !mirado}
					{@const { pista } = paso.detalle}
					<button class="boton boton--secundario" onclick={() => mirar(pista)}>Mirar de cerca</button>
				{/if}
				<button class="boton boton--texto" onclick={saltar}>Saltar la escena</button>
				<span class="cuenta">{cual + 1} de {pasos.length}</span>
			</div>

			{#if dichos.length > 0}
				<details>
					<summary>Ver lo que se ha dicho</summary>
					<ul>
						{#each dichos.filter((d) => d.bloque.tipo !== 'Pregunta') as { bloque }, i (i)}
							<li>
								{#if bloque.tipo === 'Dialogo'}
									<strong>{PERSONAJES[bloque.quien].nombre}:</strong>
									<Texto texto={bloque.texto} />
								{:else if bloque.tipo === 'Acotacion'}
									<em><Texto texto={bloque.texto} /></em>
								{:else if bloque.tipo === 'Eleccion'}
									<strong>{juego.vista?.perfil.alias ?? 'Tú'}:</strong>
									<Texto texto={bloque.respuestas.find((r) => r.tono === tono)?.texto ?? ''} />
								{/if}
							</li>
						{/each}
					</ul>
				</details>
			{/if}
		</div>
	</div>
</dialog>

<Dialogo bind:abierto={preguntaAlSaltar} titulo="Saltar la escena">
	<p>Es el final de la historia. ¿Saltarla igualmente?</p>
	{#snippet botones()}
		<button class="boton boton--secundario" onclick={alTerminar}>Saltarla</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => (preguntaAlSaltar = false)}>
			Seguir con la escena
		</button>
	{/snippet}
</Dialogo>

<style>
	dialog {
		width: 100vw;
		max-width: none;
		height: 100dvh;
		max-height: none;
		padding: 0;
		border: 0;
		background: var(--esmalte);
		color: var(--texto);
	}
	.escena {
		display: grid;
		grid-template-rows: minmax(13rem, 1fr) auto;
		min-height: 100%;
	}
	.escenario {
		position: relative;
		overflow: hidden;
		border-bottom: 3px solid var(--laton);
	}
	.escenario > :global(svg) {
		position: absolute;
		inset: 0;
	}
	/* En la misma columna que el papel, a la izquierda, asomando por detrás del borde. */
	.actor {
		position: absolute;
		bottom: 0;
		left: max(var(--esp-5), calc(50% - 26rem + var(--esp-5)));
		height: min(90%, 24rem);
		aspect-ratio: 200 / 240;
		filter: drop-shadow(0 10px 24px rgb(4 16 13 / 0.45));
		animation: entrar var(--dur-base) var(--curva-salida);
	}
	.actor:not(.habla) {
		filter: brightness(0.72) saturate(0.8);
	}
	@keyframes entrar {
		from {
			opacity: 0;
			transform: translateX(-16px);
		}
	}
	:global(:root[data-movimiento='reducido']) .actor {
		animation-name: aparecer-actor;
	}
	:global(:root[data-movimiento='ninguno']) .actor {
		animation: none;
	}
	@keyframes aparecer-actor {
		from {
			opacity: 0;
		}
	}
	.papel {
		display: grid;
		gap: var(--esp-4);
		width: min(52rem, 100%);
		min-height: 20rem;
		align-content: start;
		margin-inline: auto;
		padding: var(--esp-5) var(--esp-5) var(--esp-6);
	}
	.acotacion {
		margin: 0;
		font-style: italic;
	}
	.detalle {
		margin-top: var(--esp-3);
		padding-left: var(--esp-4);
		border-left: 3px solid var(--laton);
	}
	fieldset {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		border: 0;
	}
	legend {
		margin-bottom: var(--esp-2);
		padding: 0;
		font-family: var(--fuente-titulos);
		font-weight: 600;
	}
	label {
		position: relative;
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-3);
		min-height: 48px;
		padding: var(--esp-2) var(--esp-4);
		border-radius: var(--radio-campo);
		background: var(--esmalte-alto);
		cursor: pointer;
	}
	label input {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		margin: 0;
		opacity: 0;
		cursor: inherit;
	}
	.bola {
		width: 16px;
		height: 16px;
		border-radius: 50%;
		box-shadow: inset 0 0 0 2px var(--borde);
	}
	label:has(input:checked) {
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	label:has(input:checked) .bola {
		box-shadow: inset 0 0 0 2px var(--laton);
		background: radial-gradient(var(--laton) 0 4px, transparent 4.5px);
	}
	label:has(input:focus-visible) {
		outline: var(--foco-anillo);
		outline-offset: var(--foco-separacion);
	}
	.falta {
		margin: 0;
		color: var(--error);
		font-weight: 600;
	}
	.mandos {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-3);
	}
	.cuenta {
		margin-left: auto;
		color: var(--texto-tenue);
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		cursor: pointer;
	}
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	@media (max-width: 599px) {
		.actor {
			left: 50%;
			margin-left: -7rem;
		}
		.papel {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
