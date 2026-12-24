<script lang="ts">
	// La portada (P01, plan 4.4.1): volver al golpe en un clic. Abre ya la última partida, así que al pulsar
	// «Seguir el golpe» no hay que esperar a nada.
	//
	// PROVISIONAL (H1a, «caja gris»): la puerta de la cámara con su dial llega con su arte. Del menú están las
	// entradas de las pantallas que ya existen.
	import { onMount } from 'svelte';
	import { MODO_CLASICO, LIBRO } from '#lib/enlaces.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pestillos from '#lib/interfaz/Pestillos.svelte';
	import Plaquita from '#lib/interfaz/Plaquita.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import { cargarWasm } from '#lib/nucleo/motor.ts';
	import Importar from '#lib/partidas/Importar.svelte';
	import { avisarListo, esEscritorio } from '#lib/plataforma.ts';
	import { dondeSeguir } from '#lib/rutas.ts';
	import ConmutadorTema from '#lib/tema/ConmutadorTema.svelte';
	import * as textos from '#lib/textos.ts';

	let lista = $state(false);
	let error = $state('');

	const vista = $derived(juego.vista);
	const seguir = $derived(vista && dondeSeguir(vista));
	const hoy = $derived(vista?.hoy);
	const parada = $derived(vista?.paradas.findLast((p) => p.estado === 'abierta'));

	onMount(abrir);

	async function abrir() {
		error = '';
		try {
			const version = await cargarWasm();
			// Marca para medir el arranque (criterios del spike S1).
			performance.mark('nucleo-listo');
			await avisarListo(version);
			await juego.seguir();
			lista = true;
		} catch (e) {
			console.error(e);
			error = e instanceof Error ? e.message : String(e);
		}
	}
</script>

<svelte:head><title>Revientacajas</title></svelte:head>

<main data-listo={lista || error ? '' : undefined}>
	<header>
		<div>
			<h1>Revientacajas</h1>
			<p class="lema">El golpe del siglo</p>
		</div>
		<ConmutadorTema />
	</header>

	{#if error}
		<Problema titulo="No se ha podido abrir el juego">
			<p>{error}</p>
			{#snippet botones()}
				<button class="boton boton--principal" onclick={() => void abrir()}>
					Volver a intentarlo
				</button>
			{/snippet}
		</Problema>
	{:else if !lista}
		<p role="status">Abriendo…</p>
	{:else}
		<nav aria-label="Menú principal">
			{#if vista && seguir}
				<section aria-labelledby="titulo-noche">
					<h2 id="titulo-noche">Esta noche</h2>
					<a class="golpe" href={seguir.ruta}>
						<strong>Seguir el golpe</strong>
						<span>{seguir.lugar}</span>
					</a>
					{#if hoy?.ausencia && hoy.llaves_por_repasar > 0 && ajustes.valores.avisoRepaso}
						<a class="entrada" href="/repaso?puesta=si">
							<Icono nombre="llave" />
							<span>
								<strong>Quitar óxido</strong>
								<small>Qué bien verte por aquí. Te proponemos 5 ruedas para ponerte al día.</small>
							</span>
						</a>
					{:else if hoy && hoy.llaves_del_repaso > 0 && ajustes.valores.avisoRepaso}
						<a class="entrada" href="/repaso">
							<Icono nombre="llave" />
							<span>
								<strong>Repasar ahora</strong>
								<small>
									{textos.llaves(hoy.llaves_por_repasar)}
									{hoy.llaves_por_repasar === 1 ? 'pide' : 'piden'} repaso. Unos {textos.cuantos(
										hoy.minutos_del_repaso,
										'minuto',
										'minutos'
									)}.
								</small>
							</span>
						</a>
					{/if}
					{#if hoy?.golpe_del_dia === 'disponible'}
						<a class="entrada" href="/golpe-del-dia">
							<Icono nombre="dial" />
							<span>
								<strong>Empezar el golpe del día</strong>
								<small>5 ruedas mezcladas, unos 8 minutos.</small>
							</span>
						</a>
					{:else if hoy?.golpe_del_dia === 'hecho'}
						<p class="hecho">
							<Icono nombre="exito" />Golpe del día: hecho. El de mañana estará a partir de las 4:00.
						</p>
					{/if}
				</section>
				<section aria-labelledby="titulo-banda">
					<h2 id="titulo-banda">Tu banda</h2>
					<a class="entrada" href="/plano">
						<Icono nombre="plano" />
						<span>
							<strong>Plano de Herrumbre</strong>
							{#if parada}
								<small>
									{parada.parada === 0
										? 'Vas por el prólogo'
										: `Vas por la parada ${parada.parada} de la Línea 1`}
								</small>
							{/if}
						</span>
					</a>
					<a class="entrada" href="/llavero">
						<Icono nombre="llave" />
						<span>
							<strong>Expediente</strong>
							<small>Tus llaves, tus insignias y cómo te va.</small>
						</span>
					</a>
					<a class="entrada" href="/cuaderno/apuntes">
						<Icono nombre="cuaderno" />
						<span>
							<strong>Cuaderno</strong>
							<small>Lo que has aprendido, apuntado con su ejemplo.</small>
						</span>
					</a>
					{#if esEscritorio()}
						<a class="entrada" href="/taller"><Icono nombre="lapiz" /><strong>Taller</strong></a>
					{/if}
				</section>
			{:else}
				<a class="golpe" href="/bienvenida"><strong>Empezar el golpe</strong></a>
				<p>Las partidas se guardan solo en este equipo. No hace falta cuenta.</p>
			{/if}

			<ul class="pie">
				<li>
					<a class="boton boton--texto" href="/ajustes"><Icono nombre="engranaje" />Ajustes</a>
				</li>
				{#if vista}
					<li>
						<a class="boton boton--texto" href="/partidas">
							<Icono nombre="casa" />Cambiar de partida (ahora juega {vista.perfil.alias})
						</a>
					</li>
				{:else}
					<li><Importar alImportar={() => {}} /></li>
				{/if}
				<li>
					<!-- En el escritorio, los de fuera se abren en el navegador del sistema, no en esta ventana (S9). -->
					<a class="boton boton--texto" href={LIBRO} rel="external">
						<Icono nombre="libro" />El Libro de Rust
					</a>
				</li>
				<li>
					<a class="boton boton--texto" href="/creditos"><Icono nombre="insignia" />Créditos y licencias</a>
				</li>
				{#if !esEscritorio()}
					<li>
						<a class="boton boton--texto" href={MODO_CLASICO} rel="external" target="_blank">
							<Icono nombre="teclado" />Jugar al modo clásico (terminal)
						</a>
					</li>
				{/if}
			</ul>
		</nav>
	{/if}

	<footer>
		<Pestillos {vista} />
		<p class="version"><a href="/creditos#esta-version"><Plaquita>Versión temprana 0.1</Plaquita></a></p>
	</footer>
</main>

<style>
	main {
		display: grid;
		gap: var(--esp-6);
		max-width: 46rem;
		margin-inline: auto;
		padding: var(--esp-6) var(--esp-5);
	}
	header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-4);
	}
	h1 {
		margin: 0;
		color: var(--laton);
		font-size: clamp(2.25rem, 8vw, 3.5rem);
		line-height: 1.05;
	}
	.lema {
		margin: 0;
		color: var(--texto-tenue);
		font-family: var(--fuente-titulos);
		font-size: 1.25rem;
	}
	nav,
	section {
		display: grid;
		gap: var(--esp-3);
	}
	nav {
		gap: var(--esp-5);
	}
	nav p {
		margin: 0;
	}
	h2 {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1.125rem;
	}
	.golpe,
	.entrada {
		display: grid;
		border-radius: var(--radio-puerta);
		text-decoration: none;
	}
	.golpe {
		padding: var(--esp-4) var(--esp-5);
		background: var(--chapa-laton);
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.42),
			0 3px 0 var(--laton-canto),
			0 14px 24px -14px var(--sombra-puerta);
		color: var(--sobre-laton);
	}
	.golpe strong {
		font-family: var(--fuente-titulos);
		font-size: 1.625rem;
		line-height: 1.2;
	}
	.entrada {
		grid-template-columns: auto minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-4);
		min-height: 3.5rem;
		padding: var(--esp-3) var(--esp-4);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
		color: var(--texto);
	}
	.entrada :global(svg) {
		color: var(--laton);
	}
	.golpe,
	.entrada {
		transition:
			filter var(--dur-rapida) var(--curva-salida),
			transform var(--dur-instante) linear;
	}
	.entrada:hover,
	.golpe:hover {
		filter: brightness(1.06);
	}
	.entrada:active,
	.golpe:active {
		transform: translateY(1px);
	}
	:global(:root[data-contraste='alto']) .golpe {
		box-shadow: var(--relieve-1);
	}
	small {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.pie {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--esp-4);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.hecho {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.hecho :global(svg) {
		flex: none;
		color: var(--exito);
	}
	.version {
		margin: var(--esp-4) 0 0;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-5) var(--esp-3);
		}
	}
</style>
