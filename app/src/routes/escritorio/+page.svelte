<script lang="ts">
	// La versión de escritorio (P33, plan 4.10.4): qué añade y cómo llevarse la partida, sin presión.
	import Icono from '#lib/interfaz/Icono.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import { esEscritorio } from '#lib/plataforma.ts';

	/** La dirección del instalador. Vacía hasta que se publique el primero. */
	const INSTALADOR = '';
</script>

<svelte:head><title>Versión de escritorio. Revientacajas</title></svelte:head>

<header>
	<Placa titulo="Versión de escritorio" />
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</header>

<main id="contenido">
	{#if esEscritorio()}
		<p>Ya estás en ella. El taller está en la portada.</p>
		<p><a class="boton boton--principal" href="/taller">Ir al taller</a></p>
	{:else}
		<p>En la web no se compila código. En la versión de escritorio, sí: usa el Rust de tu equipo.</p>

		<section aria-labelledby="titulo-anade">
			<h2 id="titulo-anade">Qué añade</h2>
			<ul>
				<li>El taller: escribe y compila tu propio código, con el Escribano leyendo errores reales.</li>
				<li>Las cajas del distrito, escritas de verdad y con pruebas.</li>
				<li>Las 14 etapas del juego de terminal, para ejecutarlas y cambiarlas.</li>
				<li>Funciona sin conexión desde que se instala.</li>
			</ul>
		</section>

		<section aria-labelledby="titulo-llevarsela">
			<h2 id="titulo-llevarsela">Cómo conseguirla</h2>
			<p>Es para Windows 10 y 11, y ocupa como mucho 60 MB.</p>
			{#if INSTALADOR}
				<p>
					<a class="boton boton--principal" href={INSTALADOR} rel="external">
						<Icono nombre="descargar" />Descargar para Windows
					</a>
				</p>
				<p>Windows puede avisar de que el programa no es conocido. Es porque todavía lo usa poca gente.</p>
			{:else}
				<p>Todavía no se puede descargar: cuando esté, el botón saldrá aquí.</p>
			{/if}
		</section>

		<section aria-labelledby="titulo-partida">
			<h2 id="titulo-partida">Llévate tu partida</h2>
			<p>
				En <a href="/ajustes/datos">Ajustes, Tus datos</a>, pulsa «Exportar progreso». Luego, en la versión de
				escritorio, «Importar progreso».
			</p>
		</section>
	{/if}
</main>

<style>
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3);
		padding: var(--esp-4) var(--esp-5) 0;
	}
	main {
		max-width: 52rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	section {
		margin-top: var(--esp-5);
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.375rem;
	}
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding-left: 1.5rem;
	}
	p {
		margin: 0 0 var(--esp-3);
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
