<script lang="ts">
	// El taller libre del spike S2: escribir una función y pasarle pruebas con el rustc del jugador.
	import { onMount } from 'svelte';
	import { esEscritorio } from '#lib/plataforma.ts';
	import {
		describir,
		estadoTaller,
		prepararTaller,
		probarCodigo,
		type EstadoTaller,
		type InformeTaller
	} from '#lib/taller.ts';

	let estado = $state<EstadoTaller | undefined>();
	let codigo = $state(
		'fn saludo(nombre: &str) -> String {\n    format!("¡Hola, {nombre}!")\n}\n'
	);
	let informe = $state<InformeTaller | undefined>();
	let ocupado = $state(false);
	let salidaPreparar = $state('');

	async function comprobarEstado() {
		estado = await estadoTaller();
	}

	onMount(() => {
		if (esEscritorio()) comprobarEstado();
	});

	async function preparar() {
		ocupado = true;
		try {
			salidaPreparar = await prepararTaller();
		} catch (e) {
			salidaPreparar = String(e);
		}
		ocupado = false;
		await comprobarEstado();
	}

	async function compilarYProbar() {
		ocupado = true;
		informe = undefined;
		informe = await probarCodigo(codigo);
		ocupado = false;
	}
</script>

<main>
	<p><a href="/">Volver a la portada</a></p>
	<h1>El taller</h1>

	{#if !esEscritorio()}
		<p>El taller solo existe en la versión de escritorio: allí se compila Rust de verdad.</p>
	{:else if !estado}
		<p>Buscando Rust en este equipo…</p>
	{:else if estado.tipo === 'SinRust'}
		<p>
			No se ha encontrado Rust en este equipo. Instálalo desde rustup.rs: si el instalador
			pregunta por Visual Studio, para el taller basta la opción 3 (no instalarlo).
		</p>
		<button type="button" onclick={comprobarEstado}>Volver a buscar</button>
	{:else if estado.tipo === 'RustAntiguo'}
		<p>Tu Rust ({estado.rustc.version}) es anterior a la 1.85. Ejecuta <code>rustup update</code>.</p>
		<button type="button" onclick={comprobarEstado}>Volver a buscar</button>
	{:else if estado.tipo === 'FaltaObjetivo'}
		<p>Rust está instalado ({estado.rustc.version}), pero falta preparar el taller.</p>
		<button type="button" disabled={ocupado} onclick={preparar}>Preparar el taller</button>
	{:else}
		<p class="placa">{estado.rustc.version}</p>
		<p>Escribe la función <code>saludo</code> para que devuelva «¡Hola, nombre!».</p>
		<label for="codigo">Tu código</label>
		<textarea id="codigo" bind:value={codigo} rows="10" spellcheck="false"></textarea>
		<button type="button" disabled={ocupado} onclick={compilarYProbar}>
			{ocupado ? 'Compilando…' : 'Compilar y probar'}
		</button>

		{#if informe}
			<section role="status">
				{#if informe.rechazo}
					<p class="mal">{informe.rechazo}</p>
				{:else if informe.error}
					<p class="mal">{informe.error}</p>
				{:else if !informe.compila}
					<p class="mal">El Escribano no deja pasar este código:</p>
					{#each informe.diagnosticos.filter((d) => d.nivel === 'error') as d, i (i)}
						<pre>{d.texto}</pre>
					{/each}
				{:else}
					<ul>
						{#each informe.pruebas as [nombre, resultado], i (i)}
							<li class={resultado.tipo === 'Pasa' ? 'bien' : 'mal'}>
								{resultado.tipo === 'Pasa' ? '✓' : '✕'}
								{nombre}: {describir(nombre, resultado)}
							</li>
						{/each}
					</ul>
					<p class="placa">
						Compilado en {informe.ms_compilacion} ms · total {informe.ms_total} ms
					</p>
				{/if}
			</section>
		{/if}
	{/if}

	{#if salidaPreparar}
		<pre>{salidaPreparar}</pre>
	{/if}
</main>

<style>
	main {
		max-width: 46rem;
		margin: 0 auto;
		padding: 2rem 1.25rem;
		color: #f1ead8;
	}
	a {
		color: #e8c35a;
	}
	h1 {
		font-family: Georgia, serif;
		color: #e8c35a;
	}
	textarea,
	pre {
		width: 100%;
		box-sizing: border-box;
		background: #0b1714;
		color: #f1ead8;
		border: 1px solid #3c4f47;
		border-radius: 6px;
		padding: 0.75rem;
		font-family: ui-monospace, monospace;
		font-size: 0.95rem;
		white-space: pre-wrap;
	}
	label {
		display: block;
		margin-bottom: 0.25rem;
	}
	button {
		margin-top: 0.75rem;
		font: inherit;
		padding: 0.6rem 1rem;
		border-radius: 6px;
		border: 1px solid #e8c35a;
		background: #e8c35a;
		color: #12241f;
		cursor: pointer;
	}
	button:disabled {
		opacity: 0.5;
	}
	.placa {
		color: #b9b29e;
		font-size: 0.9rem;
	}
	.bien {
		color: #cfe3c8;
	}
	.mal {
		color: #ffd0c4;
	}
	ul {
		list-style: none;
		padding: 0;
	}
</style>
