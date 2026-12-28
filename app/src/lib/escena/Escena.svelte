<script lang="ts">
	// Una escena de diálogo (P04, plan 4.4.4): frases cortas, se avanza a mano y siempre se puede saltar. Va por
	// encima de la pantalla en la que se está, en un `<dialog>`: el foco no se sale de ella y Escape la salta. La del
	// final de la historia es la única que pregunta antes de saltarse.
	//
	// Se avanza con el botón o con un clic en la frase, nunca en el fondo. Según los ajustes, la frase sale letra a letra
	// (la primera pulsación la completa) y la escena avanza sola, salvo donde hay algo que contestar o que mirar.
	import { onMount, untrack } from 'svelte';
	import Pregunta from '#lib/cerradura/Pregunta.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import ConsejoLector from '#lib/interfaz/ConsejoLector.svelte';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import EnVozAlta from '#lib/interfaz/EnVozAlta.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { PERSONAJES } from '#lib/interfaz/personajes.ts';
	import { voz } from '#lib/interfaz/voz.svelte.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import type { Escena, Parada } from '#lib/nucleo/motor.ts';
	import Busto from '#lib/personajes/Busto.svelte';
	import { gestoDe } from '#lib/personajes/gestos.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { sinMarcas } from '#lib/textos.ts';
	import { conGuantes, pasosDe, type Tono } from './escena.ts';
	import Fondo from './Fondo.svelte';
	import { escribir, espera } from './letras.ts';
	import { capa } from './paralaje.ts';

	interface Props {
		escena: Escena;
		/** Dónde pasa. */
		parada: Parada;
		/** En el Archivo Municipal, en cuál de sus dos salas. */
		sala?: string;
		/** Se vuelve a ver desde el Cuaderno: dejarla a medias no pregunta nada. */
		repetida?: boolean;
		/** Vista o saltada: es lo mismo. */
		alTerminar: () => void;
	}

	let { escena, parada, sala, repetida = false, alTerminar }: Props = $props();

	const id = $props.id();
	let dialogo: HTMLDialogElement;
	let cual = $state(0);
	let tono = $state<Tono>();
	let falta = $state(false);
	/** Los pasos en los que se ha mirado de cerca. */
	let mirado = $state(false);
	let preguntaAlSaltar = $state(false);
	let frase: HTMLElement;
	let boton: HTMLButtonElement;
	/** Enseña lo que falta de la frase. Mientras no la haya, ya está entera. */
	let completar = $state.raw<() => void>();
	/** Cuándo ha salido la frase, y cuándo se ha pulsado algo que ha cambiado lo que se ve. */
	let desde = 0;
	let cambio = 0;
	/** Con «Avanzan solas»: se han pausado, y se está leyendo lo de antes. */
	let pausada = $state(false);
	let releyendo = $state(false);
	let escondida = $state(false);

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
	/** En la cámara, el Jefe sale de cuerpo entero (ART-P01). */
	const deCuerpoEntero = $derived(escena.cuando.tipo === 'Giro' && enEscena?.quien === 'Jefe');

	onMount(() => {
		dialogo.showModal();
		// La de la cámara tiene su propia música.
		if (escena.cuando.tipo === 'Giro') return sonido.enLaSala('banco-camara');
	});

	/** Lo que se dice o se cuenta en este paso, si es algo así. */
	const texto = $derived(
		paso?.bloque.tipo === 'Dialogo' || paso?.bloque.tipo === 'Acotacion' ? paso.bloque.texto : undefined
	);
	const velocidad = $derived(
		(ajustes.resuelto?.movimiento ?? 'completo') === 'completo' && !ajustes.valores.lecturaFacil
			? ajustes.valores.velocidadTexto
			: 'entero'
	);
	const avanzaSola = $derived(ajustes.valores.avanceDialogos === 'automatico');
	const seEspera = $derived(
		avanzaSola &&
			!pausada &&
			!releyendo &&
			!escondida &&
			!preguntaAlSaltar &&
			!voz.leyendo &&
			!completar &&
			!ultimo &&
			!paso?.detalle
	);

	// El tono elegido cambia los pasos, pero no la frase que se ve: solo cuenta cuál es.
	$effect(() => {
		void cual;
		desde = cambio = performance.now();
		const como = velocidad;
		return untrack(() => {
			if (como === 'entero' || texto === undefined) return;
			const parar = escribir([...frase.querySelectorAll('p:not(.nombre)')], como, () => (completar = undefined));
			completar = () => {
				parar();
				completar = undefined;
			};
			return completar;
		});
	});

	$effect(() => {
		void cual;
		if (!seEspera || texto === undefined) return;
		const reloj = setTimeout(siguiente, espera(sinMarcas(texto).length, performance.now() - desde));
		return () => clearTimeout(reloj);
	});

	/** Un doble clic no se come la frase que acaba de salir, ni la que acaba de completar. */
	const sinQuerer = (e: MouseEvent) => e.detail > 1 && performance.now() - cambio < 400;

	function avanzar(e: MouseEvent) {
		if (sinQuerer(e)) return;
		if (completar) {
			completar();
			cambio = performance.now();
		} else siguiente();
	}

	/** En la frase, lo mismo que en «Siguiente», salvo si se está marcando texto o se pulsa algo de dentro. */
	function enLaFrase(e: MouseEvent) {
		if (texto === undefined || (e.target as Element).closest('a, button')) return;
		if (getSelection()?.isCollapsed === false) return;
		avanzar(e);
	}

	/** Al pulsar en la frase o en el fondo, el foco se va del botón: vuelve a él, y así Intro sigue siendo «Siguiente». */
	function queNoSePierda() {
		if (!document.activeElement?.matches('dialog *')) boton.focus({ preventScroll: true });
	}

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
		if (escena.cuando.tipo === 'Giro' && !repetida) preguntaAlSaltar = true;
		else alTerminar();
	}

	function mirar(pista: number) {
		mirado = true;
		void juego
			.jugar({ tipo: 'RegistrarExploracion', exploracion: { tipo: 'PistaDelGiro', numero: pista } })
			.catch(console.error);
	}
</script>

<svelte:document onvisibilitychange={() => (escondida = document.hidden)} />

<!-- Escape salta la escena, como el botón. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog
	bind:this={dialogo}
	aria-labelledby={id}
	onclick={queNoSePierda}
	oncancel={(e) => {
		e.preventDefault();
		saltar();
	}}
>
	<div class="escena">
		<h1 {id} class="solo-lector">{escena.titulo}</h1>
		<div class="escenario" aria-hidden="true">
			<div class="fondo" {@attach capa(8, true)}><Fondo {parada} {sala} /></div>
			{#if enEscena}
				{#key enEscena.quien}
					<div class={['actor', { habla, entero: deCuerpoEntero }]} {@attach capa(18)}>
						{#if deCuerpoEntero}
							{#await import('#lib/personajes/ElJefeEntero.svelte') then { default: ElJefeEntero }}
								<ElJefeEntero gesto={gestoDe(enEscena.expresion)} baston={false} guantes={conGuantes(pasos, cual)} />
							{/await}
						{:else}
							<Busto quien={enEscena.quien} gesto={gestoDe(enEscena.expresion)} />
						{/if}
					</div>
				{/key}
			{/if}
		</div>

		<div class="papel">
			<!-- La frase entera, de una vez: se lee sola al cambiar, y el foco se queda en «Siguiente», que es lo mismo que
			     pulsar en ella. -->
			<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
			<div
				bind:this={frase}
				class={['frase', { pulsable: texto !== undefined }]}
				aria-live="polite"
				aria-atomic="true"
				onclick={enLaFrase}
			>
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
					bind:this={boton}
					autofocus
					class={['boton', paso?.bloque.tipo === 'Pregunta' ? 'boton--secundario' : 'boton--principal']}
					onclick={avanzar}
					onkeydown={(e) => e.repeat && e.key === 'Enter' && e.preventDefault()}
				>
					{paso?.bloque.tipo === 'Eleccion' ? 'Contestar' : ultimo ? 'Terminar' : 'Siguiente'}
				</button>
				{#if paso?.detalle && !mirado}
					{@const { pista } = paso.detalle}
					<button class="boton boton--secundario" onclick={() => mirar(pista)}>Mirar de cerca</button>
				{/if}
				{#if avanzaSola && !ultimo}
					<button class="boton boton--texto" onclick={() => (pausada = !pausada)}>
						<Icono nombre={pausada ? 'reproducir' : 'pausa'} />{pausada ? 'Reanudar' : 'Pausar'}
					</button>
				{/if}
				<button class="boton boton--texto" onclick={saltar}>{repetida ? 'Dejar de verla' : 'Saltar la escena'}</button>
				<span class="cuenta">{cual + 1} de {pasos.length}</span>
			</div>

			{#if dichos.length > 0}
				<details bind:open={releyendo}>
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
			<ConsejoLector sobre="escena" />
		</div>
	</div>
</dialog>

<Dialogo bind:abierto={preguntaAlSaltar} titulo="¿Saltar el final de la historia?">
	<p>Podrás verla después desde el Cuaderno.</p>
	{#snippet botones()}
		<button class="boton boton--secundario" onclick={alTerminar}>Saltar la escena</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => (preguntaAlSaltar = false)}>Seguir viéndola</button>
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
	.fondo {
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
	/* Donde no cabe entero, se ve de cintura para arriba: lo demás queda detrás del borde. */
	.actor.entero {
		top: 7%;
		bottom: auto;
		height: max(90%, 28rem);
		aspect-ratio: 1 / 2;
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
	.pulsable {
		cursor: pointer;
	}
	/* Lo que falta por decir, sin tinta (`letras.ts`). */
	:global(::highlight(por-decir)) {
		color: transparent;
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
		border: var(--borde-elegido, 0);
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
