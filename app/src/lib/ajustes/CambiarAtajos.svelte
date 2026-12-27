<script lang="ts">
	// Cambiar la tecla de cada atajo (plan 3.12.9 y 4.2.6; WCAG 2.1.4). Se pulsa «Cambiar» y después la tecla nueva,
	// sola o con Ctrl o Alt. Si ya es de otro, se dice de cuál, y se pueden cambiar la una por la otra.
	import { tick } from 'svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import {
		ATAJOS,
		conTecla,
		DE_SERIE,
		estaReservada,
		quienUsa,
		teclaEn,
		teclaPulsada,
		type Atajo,
		type Teclas
	} from '#lib/estado/atajos.ts';
	import { comoSeEscribe, DONDE, porQueNo, QUE_HACE } from '#lib/interfaz/atajos.ts';
	import { paneles } from '#lib/interfaz/paneles.svelte.ts';
	import Tecla from '#lib/interfaz/Tecla.svelte';
	import { cambios } from './cambios.svelte.ts';

	const id = $props.id();
	const teclas = $derived(ajustes.valores.teclas);
	const cambiadas = $derived(ATAJOS.some((atajo) => teclas[atajo]));
	const grupos = DONDE.map(({ donde, atajos }) => ({ donde, atajos: atajos.filter((a) => typeof a === 'string') })).filter(
		({ atajos }) => atajos.length > 0
	);

	/** El que se está cambiando. */
	let cambiando = $state<Atajo>();
	/** Por qué no vale la última tecla que se ha pulsado. */
	let pega = $state('');
	/** La que se ha pulsado, si es de otro atajo. */
	let ocupada = $state<{ tecla: string; de: Atajo }>();
	let raiz: HTMLElement;

	const escrita = (tecla: string) => comoSeEscribe(tecla).join(' + ');

	function empezar(atajo: Atajo) {
		cambiando = atajo;
		pega = '';
		ocupada = undefined;
	}
	/** El foco vuelve al botón del que salió. */
	async function dejar() {
		const cual = cambiando;
		cambiando = undefined;
		await tick();
		raiz.querySelector<HTMLElement>(`[data-atajo="${cual}"]`)?.focus();
	}

	function poner(nuevas: Teclas, dicho: string) {
		const antes = $state.snapshot(teclas) as Teclas;
		void cambios.hacer(
			() => ajustes.cambiar({ teclas: nuevas }),
			dicho,
			() => cambios.hacer(() => ajustes.cambiar({ teclas: antes }), 'Se ha deshecho el cambio.')
		);
	}

	function elegir(tecla: string) {
		if (!cambiando) return;
		pega = '';
		ocupada = undefined;
		const de = quienUsa(teclas, tecla);
		if (estaReservada(tecla)) pega = porQueNo(tecla);
		else if (de && de !== cambiando) ocupada = { tecla, de };
		else {
			if (!de) poner(conTecla(teclas, cambiando, tecla), `${QUE_HACE[cambiando]}: ahora, con ${escrita(tecla)}.`);
			void dejar();
		}
	}

	function intercambiar() {
		if (!cambiando || !ocupada) return;
		const { tecla, de } = ocupada;
		const suya = teclaEn(teclas, cambiando);
		poner(
			conTecla(conTecla(teclas, cambiando, tecla), de, suya),
			`${QUE_HACE[cambiando]}: ahora, con ${escrita(tecla)}. ${QUE_HACE[de]}: con ${escrita(suya)}.`
		);
		void dejar();
	}

	function tecleado(e: KeyboardEvent) {
		// Tab sigue moviendo el foco, y con eso se deja como estaba.
		if (e.key === 'Tab' || ['Control', 'Alt', 'AltGraph', 'Shift', 'Meta', 'Dead', 'Unidentified'].includes(e.key)) return;
		e.preventDefault();
		if (e.key === 'Escape') return void dejar();
		if (e.repeat) return;
		const tecla = teclaPulsada(e);
		if (tecla) elegir(tecla);
		else {
			ocupada = undefined;
			pega =
				e.key === 'Enter'
					? 'Intro prueba la combinación y pulsa los botones, y no se puede cambiar. Elige una letra, un número o un signo.'
					: 'Esa tecla ya mueve algo por la pantalla o es del navegador. Elige una letra, un número o un signo.';
		}
	}
</script>

<section id="cambiar-atajos" aria-labelledby="{id}-titulo" bind:this={raiz}>
	<h3 id="{id}-titulo">Cambiar los atajos</h3>
	<p>
		Pulsa «Cambiar» y después la tecla que quieras, sola o con Ctrl o Alt. Tab, Escape, Intro, las flechas y F1 hacen
		siempre lo mismo.
		{#if !ajustes.valores.atajos}
			<strong>Los de una tecla están apagados: ahora solo funcionan los que lleven Ctrl o Alt.</strong>
		{/if}
	</p>
	<p class="botones">
		<button class="boton boton--texto" onclick={() => (paneles.abierto = 'atajos')}>Ver los atajos de teclado</button>
		{#if cambiadas}
			<button
				class="boton boton--texto"
				onclick={() => poner({}, 'Todos los atajos vuelven a tener su tecla de serie.')}
			>
				Volver a los de serie
			</button>
		{/if}
	</p>

	{#each grupos as { donde, atajos } (donde)}
		<h4>{donde}</h4>
		<ul>
			{#each atajos as atajo (atajo)}
				{@const tecla = teclaEn(teclas, atajo)}
				<li>
					<span class="que">
						{QUE_HACE[atajo]}
						{#if teclas[atajo]}<small>De serie, {escrita(DE_SERIE[atajo])}</small>{/if}
					</span>
					{#if cambiando === atajo}
						<!-- Un campo, y no un botón: con él, el lector de pantalla deja pasar las letras. -->
						<!-- svelte-ignore a11y_autofocus -->
						<input
							class="campo"
							type="text"
							autofocus
							value=""
							placeholder="Pulsa la tecla"
							aria-label="Tecla nueva para «{QUE_HACE[atajo]}»"
							aria-describedby="{id}-ayuda"
							autocomplete="off"
							autocapitalize="off"
							spellcheck="false"
							onkeydown={tecleado}
							oninput={(e) => {
								// El teclado de un móvil no dice qué tecla es: se mira lo que ha escrito.
								const letra = [...e.currentTarget.value].at(-1);
								e.currentTarget.value = '';
								if (letra) elegir(letra.toLowerCase());
							}}
						/>
						<button class="boton boton--texto" onclick={() => void dejar()}>Dejarla como estaba</button>
						<div class="pega" role="alert">
							{#if ocupada}
								<p>«{escrita(ocupada.tecla)}» ya es de otro atajo: «{QUE_HACE[ocupada.de]}». Elige otra, o cambia la una por la otra.</p>
								<button class="boton boton--secundario" onclick={intercambiar}>Intercambiarlas</button>
							{:else if pega}
								<p>{pega}</p>
							{/if}
						</div>
						<span class="solo-lector" id="{id}-ayuda">Pulsa la tecla nueva. Escape la deja como estaba.</span>
					{:else}
						<span class="ahora">
							<Tecla partes={comoSeEscribe(tecla)} />
							<button
								class="boton boton--secundario"
								data-atajo={atajo}
								aria-label="Cambiar la tecla de «{QUE_HACE[atajo]}», ahora {escrita(tecla)}"
								onclick={() => empezar(atajo)}
							>
								Cambiar
							</button>
						</span>
					{/if}
				</li>
			{/each}
		</ul>
	{/each}
</section>

<style>
	section {
		margin-top: var(--esp-5);
		scroll-margin-top: var(--esp-5);
	}
	h3 {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1.25rem;
	}
	h4 {
		margin: var(--esp-4) 0 0;
		font-size: 1.125rem;
	}
	p {
		max-width: 60ch;
		margin: var(--esp-2) 0 0;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--esp-5);
	}
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
		max-width: none;
		padding: var(--esp-2) 0;
	}
	li + li {
		border-top: 1px solid color-mix(in srgb, var(--borde) 35%, transparent);
	}
	.que {
		flex: 1 1 9rem;
		min-width: 0;
	}
	.ahora {
		display: flex;
		align-items: center;
		gap: var(--esp-4);
	}
	small {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.campo {
		width: 10rem;
	}
	.pega {
		flex-basis: 100%;
	}
	.pega:empty {
		display: none;
	}
	.pega p {
		margin: 0 0 var(--esp-2);
		color: var(--error);
		font-weight: 600;
	}
</style>
