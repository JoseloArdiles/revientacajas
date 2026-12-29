<script lang="ts">
	// «Preparar el taller» (P25-1, plan 4.10.5): qué Rust hay, qué falta y cómo se pone. El juego solo ejecuta una
	// orden, `rustup target add wasm32-wasip1`, y siempre la pide confirmar antes.
	import { onMount } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import { esEscritorio } from '#lib/plataforma.ts';
	import { prepararTaller } from '#lib/taller.ts';
	import { mensaje, taller } from '#lib/taller/estado.svelte.ts';
	import Indicador from '#lib/taller/Indicador.svelte';
	import Orden from '#lib/taller/Orden.svelte';
	import SoloEscritorio from '#lib/taller/SoloEscritorio.svelte';
	import { nombreDeRust, versionDeRust } from '#lib/taller/textos.ts';

	const PREPARAR = 'rustup target add wasm32-wasip1';

	const escritorio = esEscritorio();
	const estado = $derived(taller.estado);
	const rustc = $derived(estado && estado.tipo !== 'SinRust' ? estado.rustc : undefined);

	let mirando = $state(true);
	let preguntando = $state(false);
	let preparando = $state(false);
	/** Lo que va diciendo `rustup`, línea a línea. */
	let salida = $state<string[]>([]);
	let fallo = $state('');

	async function mirar() {
		mirando = true;
		const listo = await taller.mirar();
		mirando = false;
		if (listo && rustc) await taller.registrar({ tipo: 'Preparado', rustc: rustc.version });
	}

	onMount(async () => {
		if (!escritorio) return;
		await juego.seguir().catch(console.error);
		await mirar();
	});

	async function preparar() {
		preguntando = false;
		preparando = true;
		salida = [];
		fallo = '';
		try {
			await prepararTaller((linea) => (salida = [...salida, linea]));
		} catch (e) {
			fallo = mensaje(e);
			// Si no se ha llegado a ejecutar nada, el motivo no está en la salida.
			if (salida.length === 0) salida = fallo.split('\n');
		}
		preparando = false;
		await mirar();
	}
</script>

<svelte:head><title>Preparar el taller. Revientacajas</title></svelte:head>

<Barra titulo="Preparar el taller">
	{#if escritorio}<Indicador />{/if}
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</Barra>

<main id="contenido">
	{#if !escritorio}
		<SoloEscritorio />
	{:else}
		<p>Para escribir y compilar tu propio código, el taller usa el Rust de este equipo.</p>

		<div class="estado" role="status">
			{#if mirando && !estado}
				<p>Buscando Rust en este equipo…</p>
			{:else if estado?.tipo === 'SinRust'}
				<p>
					<Icono nombre="aviso" />
					<span>
						No encontramos Rust en este equipo. Para compilar hace falta instalarlo con rustup. Sigue estos 4
						pasos y vuelve aquí: tu código se queda guardado.
					</span>
				</p>
			{:else if estado?.tipo === 'RustAntiguo'}
				<p>
					<Icono nombre="aviso" />
					<span>
						Tu Rust es la versión {versionDeRust(estado.rustc)}. El taller necesita la 1.85 o posterior.
					</span>
				</p>
			{:else if rustc}
				<p class="bien"><Icono nombre="exito" /><span>Rust encontrado: {nombreDeRust(rustc)}</span></p>
				{#if estado?.tipo === 'FaltaObjetivo'}
					<p>
						<Icono nombre="aviso" />
						<span>
							Falta una pieza: el destino <code>wasm32-wasip1</code> (permite ejecutar tu programa aislado, sin
							acceso a tus archivos ni a internet).
						</span>
					</p>
				{:else}
					<p class="bien"><Icono nombre="exito" /><span>Taller listo.</span></p>
				{/if}
			{/if}
		</div>

		{#if taller.problema}
			<Problema titulo="No se ha podido mirar qué Rust hay"><p>{taller.problema}</p></Problema>
		{/if}

		{#if estado?.tipo === 'SinRust'}
			<ol>
				<li>
					Abre <a href="https://rustup.rs/" rel="external">rustup.rs</a>, la página oficial, y descarga el
					instalador para Windows.
				</li>
				<li>
					Ábrelo. Si pregunta por Visual Studio, para el taller basta la opción 3, la de no instalarlo.
				</li>
				<li>Cuando pregunte cómo seguir, pulsa Intro: la instalación normal es la que hace falta.</li>
				<li>Al terminar, vuelve aquí y pulsa «Comprobar otra vez».</li>
			</ol>
		{:else if estado?.tipo === 'RustAntiguo'}
			<Orden antes="Actualízalo en una terminal:" orden="rustup update" />
		{:else if estado?.tipo === 'FaltaObjetivo'}
			<div class="botones">
				<button class="boton boton--principal" aria-disabled={preparando} onclick={() => (preguntando = !preparando)}>
					Preparar el taller
				</button>
				<Orden antes="Ejecutará:" orden={PREPARAR} />
			</div>
		{/if}

		{#if preparando || salida.length > 0}
			<section aria-labelledby="titulo-salida">
				<h2 id="titulo-salida">{preparando ? 'Preparando el taller…' : 'Lo que ha dicho rustup'}</h2>
				<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
				<pre tabindex="0" lang="en" translate="no">{salida.join('\n') || ' '}</pre>
			</section>
		{/if}
		{#if fallo}
			<Problema titulo="No se ha podido preparar el taller">
				<p>
					Arriba está lo que ha dicho rustup. Casi siempre es la conexión: descarga unos megas. Compruébala y
					vuelve a intentarlo, o copia la orden y ejecútala en una terminal.
				</p>
			</Problema>
		{/if}

		<div class="botones">
			{#if taller.listo}
				<a class="boton boton--principal" href="/taller">Ir al taller</a>
			{:else if estado || taller.problema}
				<button class="boton boton--secundario" aria-disabled={mirando} onclick={() => void mirar()}>
					<Icono nombre="reiniciar" />Comprobar otra vez
				</button>
			{/if}
		</div>
	{/if}
</main>

<Dialogo bind:abierto={preguntando} titulo="¿Preparar el taller?">
	<p>
		Se ejecutará <code>{PREPARAR}</code>. Descarga unos megas y no cambia nada más de tu Rust.
	</p>
	{#snippet botones()}
		<button class="boton boton--secundario" onclick={() => (preguntando = false)}>Ahora no</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => void preparar()}>Preparar el taller</button>
	{/snippet}
</Dialogo>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
		max-width: 60rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	p {
		margin: 0;
	}
	.estado {
		display: grid;
		gap: var(--esp-2);
	}
	.estado p {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-3);
	}
	.estado :global(svg) {
		flex: none;
		color: var(--aviso);
	}
	.estado .bien :global(svg) {
		color: var(--exito);
	}
	ol {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding-left: 1.75rem;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-5);
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.25rem;
	}
	pre {
		max-height: 18rem;
		margin: 0;
		padding: var(--esp-3) var(--esp-4);
		overflow: auto;
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-family: var(--fuente-codigo);
		font-size: calc(1rem * var(--escala-codigo, 1));
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
