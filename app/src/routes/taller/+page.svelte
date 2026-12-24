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

<main id="contenido">
	<p><a href="/">Volver a la portada</a></p>
	<h1>El taller</h1>
	<p>
		Si te atascas con las funciones, están en el
		<a href="https://book.rustlang-es.org/ch03-03-how-functions-work.html" rel="external"
			>capítulo 3.3 del Libro</a
		>.
	</p>

	{#if !esEscritorio()}
		<p>El taller solo existe en la versión de escritorio: allí se compila Rust de verdad.</p>
	{:else if !estado}
		<p>Buscando Rust en este equipo…</p>
	{:else if estado.tipo === 'SinRust'}
		<p>
			No se ha encontrado Rust en este equipo. Instálalo desde
			<a href="https://rustup.rs/" rel="external">rustup.rs</a>: si el instalador
			pregunta por Visual Studio, para el taller basta la opción 3 (no instalarlo).
		</p>
		<button type="button" class="boton boton--secundario" onclick={comprobarEstado}>
			Volver a buscar
		</button>
	{:else if estado.tipo === 'RustAntiguo'}
		<p>Tu Rust ({estado.rustc.version}) es anterior a la 1.85. Ejecuta <code>rustup update</code>.</p>
		<button type="button" class="boton boton--secundario" onclick={comprobarEstado}>
			Volver a buscar
		</button>
	{:else if estado.tipo === 'FaltaObjetivo'}
		<p>Rust está instalado ({estado.rustc.version}), pero falta preparar el taller.</p>
		<button type="button" class="boton boton--principal" disabled={ocupado} onclick={preparar}>
			Preparar el taller
		</button>
	{:else}
		<p class="placa">{estado.rustc.version}</p>
		<p>Escribe la función <code>saludo</code> para que devuelva «¡Hola, nombre!».</p>
		<label for="codigo">Tu código</label>
		<textarea id="codigo" bind:value={codigo} rows="10" spellcheck="false"></textarea>
		<button
			type="button"
			class="boton boton--principal"
			disabled={ocupado}
			onclick={compilarYProbar}
		>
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
	/* Los colores salen de los tokens del tema (spike S8): nada escrito a mano. */
	main {
		max-width: 46rem;
		margin: 0 auto;
		padding: 2rem 1.25rem;
	}
	h1 {
		color: var(--laton);
	}
	textarea,
	pre {
		width: 100%;
		background: var(--pizarra);
		color: var(--texto);
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
		padding: 0.75rem;
		font-family: var(--fuente-codigo);
		font-size: 1rem;
		white-space: pre-wrap;
	}
	label {
		display: block;
		margin-bottom: 0.25rem;
	}
	button {
		margin-top: 0.75rem;
	}
	.placa {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.bien {
		color: var(--exito);
	}
	.mal {
		color: var(--error);
	}
	ul {
		list-style: none;
		padding: 0;
	}
</style>
