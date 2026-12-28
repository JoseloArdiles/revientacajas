<script lang="ts">
	// Créditos (P24, plan 4.11.3): qué trae esta versión y de quién es cada cosa. Las obras salen de
	// `creditos.json`, que escribe `cargo xtask creditos` desde el registro de licencias.
	import { onMount } from 'svelte';
	import { LIBRO, MODO_CLASICO, REPOSITORIO } from '#lib/enlaces.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { explorado } from '#lib/estado/lecturas.ts';
	import Placa from '#lib/interfaz/Placa.svelte';
	import { leerIndice, type DistritoDelIndice } from '#lib/nucleo/indice.ts';
	import * as textos from '#lib/textos.ts';
	import { VERSION_TEMPRANA } from '#lib/version.ts';
	import DesplazarSolo from './DesplazarSolo.svelte';

	interface Obra {
		titulo: string;
		autor: string;
		licencia: string;
		enlace_licencia?: string;
		origen?: string;
		atribucion?: string;
		cambios?: string;
		propia: boolean;
	}

	/** Lo que va dentro del juego hecho por otras personas, con su licencia. */
	const BIBLIOTECAS: [string, string, string, string][] = [
		['Svelte y SvelteKit', 'Rich Harris, el equipo de Svelte y colaboradores', 'MIT', 'https://svelte.dev'],
		['CodeMirror y Lezer', 'Marijn Haverbeke y colaboradores', 'MIT', 'https://codemirror.net'],
		['idb-keyval', 'Jake Archibald', 'Apache-2.0', 'https://github.com/jakearchibald/idb-keyval'],
		['wasm-bindgen', 'el equipo de wasm-bindgen', 'MIT o Apache-2.0', 'https://wasm-bindgen.github.io/wasm-bindgen/'],
		['serde', 'David Tolnay, Erick Tryzelaar y colaboradores', 'MIT o Apache-2.0', 'https://serde.rs'],
		['Tauri', 'el equipo de Tauri', 'MIT o Apache-2.0', 'https://tauri.app'],
		['Wasmtime', 'la Bytecode Alliance', 'Apache-2.0 con la excepción de LLVM', 'https://wasmtime.dev']
	];

	let secciones = $state.raw<{ id: string; nombre: string; obras: Obra[] }[]>([]);
	let distritos = $state.raw<DistritoDelIndice[]>([]);

	/** Las paradas de la línea que trae esta versión. El prólogo y el Banco Central se cuentan aparte. */
	const paradas = $derived(distritos.filter((d) => d.publicado && typeof d.parada === 'number' && d.parada > 0));
	const conBanco = $derived(distritos.some((d) => d.publicado && d.parada === 'banco'));
	const faltanParadas = $derived(distritos.some((d) => !d.publicado && d.parada !== 'banco'));

	onMount(async () => {
		const [obras, indice] = await Promise.all([
			fetch('/creditos.json').then((r) => r.json()),
			leerIndice()
		]);
		secciones = obras.secciones;
		distritos = indice.distritos;
	});

	/** Al llegar al dibujo del final se han leído enteros. Sin ninguna partida, no hay a quién apuntárselo. */
	function alFinal(dibujo: HTMLElement) {
		const vigia = new IntersectionObserver(([visto]) => {
			if (!visto?.isIntersecting) return;
			vigia.disconnect();
			juego.seguir().then((hay) => {
				if (hay) explorado({ tipo: 'CreditosCompletos' });
			}, console.error);
		});
		vigia.observe(dibujo);
		return () => vigia.disconnect();
	}

	const DIBUJO = String.raw`
╔══════════════════════════════════╗
║ ┌──────────────────────────────┐ ║
║ │        .-'''-.               │ ║
║ │      .' 0 · 5 '.      ═╗     │ ║
║ │     |  ( (@) )  |      ║     │ ║
║ │      '. 7 · 3 .'      ═╝     │ ║
║ │        '-...-'               │ ║
║ │    C A J A   F U E R T E     │ ║
║ └──────────────────────────────┘ ║
╚══╤════════════════════════════╤══╝
   ╧                            ╧`.slice(1);
</script>

<svelte:head><title>Créditos. Revientacajas</title></svelte:head>

<header>
	<Placa titulo="Créditos" />
	<a href="/">Volver a la portada</a>
</header>

<main id="contenido">
	<DesplazarSolo />
	{#if VERSION_TEMPRANA}
		<section id="esta-version" aria-labelledby="t-version">
			<h2 id="t-version">Esta versión</h2>
			<p>
				<strong>Versión {VERSION_TEMPRANA}{VERSION_TEMPRANA === '0.1' && faltanParadas ? ', «La primera noche»' : ''}.</strong> Es una versión temprana: tiene el prólogo en la Estación
				del Norte{#if paradas.length}{' '}y
					{paradas.length === 1 ? 'la parada' : 'las paradas'}
					{textos.lista(paradas.map((d) => `${d.parada}, ${d.nombre}`))}{/if}.
				{#if conBanco}También trae el Banco Central, con el proyecto final.{/if}
				{#if faltanParadas}
					Las demás paradas de la Línea 1{conBanco ? '' : ' y el Banco Central'} llegarán en próximas versiones.
				{:else if !conBanco}
					El Banco Central llegará en una próxima versión.
				{/if}
			</p>
			<p>
				Tu partida se guarda solo en este equipo y sigue contigo cuando el juego se actualice. Si quieres una copia,
				usa «Exportar progreso» en <a href="/ajustes/datos">Ajustes, Tus datos</a>.
			</p>
			<p>
				¿Buscas el juego de terminal original?
				<a href={MODO_CLASICO} rel="external" target="_blank">Jugar al modo clásico (terminal)</a>. Se abre en otra
				pestaña.
			</p>
		</section>
	{/if}

	<section aria-labelledby="t-quien">
		<h2 id="t-quien">Quién lo ha hecho</h2>
		<p>
			JoseloArdiles y quienes colaboran en <a href={REPOSITORIO} rel="external">el repositorio</a>. El código es
			libre, con licencia MIT o Apache-2.0. Los textos, los retos, el arte y los sonidos propios, con CC BY-SA 4.0.
		</p>
		<p>
			Herrumbre, el Jefe, Reme, el Tuerto, el Palanca, la inspectora Montero y el Escribano son inventados. El
			cangrejo Ferro es un guiño a Ferris, la mascota no oficial de Rust.
		</p>
	</section>

	{#each secciones as { id, nombre, obras } (id)}
		<section aria-labelledby="t-{id}">
			<h2 id="t-{id}">{nombre}</h2>
			<ul>
				{#each obras as obra (obra.titulo)}
					<li>
						<strong>{obra.titulo}</strong>
						<span>
							{obra.propia ? 'Hecho para este juego.' : `De ${obra.autor}.`}
							{#if obra.enlace_licencia}
								<a href={obra.enlace_licencia} rel="external">Licencia {obra.licencia}</a>.
							{:else if !obra.licencia.startsWith('LicenseRef')}
								Licencia {obra.licencia}.
							{/if}
							{#if obra.origen}<a href={obra.origen} rel="external">Página de la obra</a>.{/if}
							{#if obra.cambios}{obra.cambios}{/if}
						</span>
						{#if obra.atribucion}<small>{obra.atribucion}</small>{/if}
					</li>
				{/each}
			</ul>
		</section>
	{/each}

	<section aria-labelledby="t-bibliotecas">
		<h2 id="t-bibliotecas">Bibliotecas</h2>
		<ul>
			{#each BIBLIOTECAS as [nombre, autor, licencia, enlace] (nombre)}
				<li>
					<strong><a href={enlace} rel="external">{nombre}</a></strong>
					<span>De {autor}. Licencia {licencia}.</span>
				</li>
			{/each}
		</ul>
	</section>

	<section aria-labelledby="t-gracias">
		<h2 id="t-gracias">Gracias</h2>
		<p>
			A quienes escriben <a href={LIBRO} rel="external">El Libro de Rust</a> y a quienes lo traducen al español: el
			juego sigue su camino y enlaza con él. Y a quienes escriben los mensajes de error de <code>rustc</code>, que
			enseñan tanto como un libro.
		</p>
	</section>

	{#if secciones.length}
		<div
			class="clasico"
			role="img"
			aria-label="Dibujo en ASCII de la caja del juego original de terminal"
			{@attach alFinal}
		>
			<pre aria-hidden="true">{DIBUJO}</pre>
		</div>
	{/if}
	<p><a class="boton boton--principal" href="/">Volver a la portada</a></p>
</main>

<style>
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-5);
		padding: var(--esp-4) var(--esp-5) 0;
	}
	header a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	main {
		display: grid;
		gap: var(--esp-6);
		max-width: 48rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	section {
		min-width: 0;
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.5rem;
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	ul {
		display: grid;
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: grid;
		overflow-wrap: anywhere;
	}
	small,
	li span {
		color: var(--texto-tenue);
	}
	small {
		font-size: 1rem;
	}
	.clasico {
		overflow-x: auto;
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
	}
	pre {
		width: max-content;
		margin: 0 auto;
		color: var(--laton);
		font-family: var(--fuente-codigo);
		font-size: clamp(0.5rem, 2.4vw, 1rem);
		line-height: 1.2;
	}
	@media (max-width: 599px) {
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
