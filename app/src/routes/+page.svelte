<script lang="ts">
	// La portada (P01, plan 4.4.1): volver al golpe en un clic. Abre ya la última partida, así que al pulsar
	// «Seguir el golpe» no hay que esperar a nada.
	//
	// Con sitio, al lado del menú está la puerta de la cámara con sus 15 pestillos; en estrecho se queda en la tira.
	// Del menú están las entradas de las pantallas que ya existen.
	import { onMount } from 'svelte';
	import { esAtajo } from '#lib/cerradura/teclas.ts';
	import { hayMercado } from '#lib/coleccion/genero.ts';
	import { MODO_CLASICO, LIBRO } from '#lib/enlaces.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { explorado } from '#lib/estado/lecturas.ts';
	import type CajonSecreto from '#lib/interfaz/CajonSecreto.svelte';
	import Fileteado from '#lib/interfaz/Fileteado.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Logo from '#lib/interfaz/Logo.svelte';
	import Pestillos from '#lib/interfaz/Pestillos.svelte';
	import Plaquita from '#lib/interfaz/Plaquita.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import SinWasm, { hayWasm } from '#lib/interfaz/SinWasm.svelte';
	import { cargarWasm } from '#lib/nucleo/motor.ts';
	import PuertaCamara from '#lib/plano/PuertaCamara.svelte';
	import { avisarListo, esEscritorio } from '#lib/plataforma.ts';
	import { cuandoHayaUnRato } from '#lib/rato.ts';
	import { dondeSeguir } from '#lib/rutas.ts';
	import ConmutadorTema from '#lib/tema/ConmutadorTema.svelte';
	import * as textos from '#lib/textos.ts';
	import { VERSION_TEMPRANA } from '#lib/version.ts';

	let lista = $state(false);
	let error = $state('');

	const vista = $derived(juego.vista);
	const seguir = $derived(vista && dondeSeguir(vista));
	const hoy = $derived(vista?.hoy);
	const parada = $derived(vista?.paradas.findLast((p) => p.estado === 'abierta'));

	/** Las veces seguidas que se ha llevado el dial al cero. A la tercera, sale de dónde viene el juego. */
	let ceros = 0;
	let secreto = $state(false);
	/** El cajón secreto: se descarga al ganárselo y ya se queda, para que al cerrarlo el foco vuelva a su sitio. */
	let Cajon = $state.raw<typeof CajonSecreto>();
	function alDial(enElCero: boolean) {
		ceros = enElCero ? ceros + 1 : 0;
		if (ceros < 3) return;
		ceros = 0;
		secreto = true;
		import('#lib/interfaz/CajonSecreto.svelte').then((m) => (Cajon = m.default), console.error);
		explorado({ tipo: 'DialAlCero' });
	}

	onMount(abrir);

	async function abrir() {
		if (!hayWasm()) return;
		error = '';
		try {
			// Quien llega por primera vez no tiene nada que abrir: ve el menú ya, y el núcleo viene después.
			const conPartida = await juego.seguir();
			lista = true;
			if (!conPartida) await cuandoHayaUnRato(500);
			const version = await cargarWasm();
			// Marca para medir el arranque (criterios del spike S1).
			performance.mark('nucleo-listo');
			await avisarListo(version);
		} catch (e) {
			console.error(e);
			error = e instanceof Error ? e.message : String(e);
		}
	}
</script>

<svelte:head><title>Revientacajas</title></svelte:head>
<svelte:window onkeydown={(e) => esAtajo(e) && !e.repeat && alDial(e.key === '0')} />

<div class="pared">
	<main id="contenido" data-listo={lista || error ? '' : undefined}>
		<header>
			<div class="rotulo">
				<h1><Logo /></h1>
				<p class="lema">El golpe del siglo</p>
			</div>
			<ConmutadorTema />
		</header>

		{#if !hayWasm()}
			<SinWasm />
		{:else if error}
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
					<section class="noche" aria-labelledby="titulo-noche">
						<h2 id="titulo-noche">Esta noche</h2>
						<a class="golpe" href={seguir.ruta}>
							<strong>Seguir el golpe</strong>
							<span>{seguir.lugar}</span>
						</a>
						{#if seguir.ruta === '/plano'}
							<p>Has terminado la primera noche. El tranvía seguirá en una próxima versión.</p>
						{/if}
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
					<section class={{ enDos: hayMercado(vista) }} aria-labelledby="titulo-banda">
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
						{#if hayMercado(vista)}
							<a class="entrada" href="/trastienda">
								<Icono nombre="reloj" />
								<span>
									<strong>La trastienda</strong>
									<small>Tus trofeos, tu pañuelo y el dial.</small>
								</span>
							</a>
						{/if}
						<!-- En la web no se compila: en el sitio del taller, dónde se puede hacer. -->
						<a class="entrada" href={esEscritorio() ? '/taller' : '/escritorio'}>
							<Icono nombre="lapiz" />
							<span>
								<strong>{esEscritorio() ? 'Taller' : 'Versión de escritorio'}</strong>
								<small>Para escribir y compilar código de verdad.</small>
							</span>
						</a>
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
						<!-- Quien ya tiene partida no lo ve: solo se descarga la primera vez. -->
						{#await import('#lib/partidas/Importar.svelte')}
							<!-- Su hueco, para que al llegar no mueva lo de debajo. -->
							<li class="hueco"><span class="boton boton--texto"><Icono nombre="importar" />Importar progreso</span></li>
						{:then { default: Importar }}
							<li><Importar alImportar={() => {}} /></li>
						{/await}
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

		<footer class={{ abriendo: hayWasm() && !lista && !error }}>
			<div class="puerta"><PuertaCamara {vista} alTocarElDial={alDial} /></div>
			<Pestillos {vista} />
			{#if VERSION_TEMPRANA}
				<p class="version">
					<a href="/creditos#esta-version" aria-label="Versión temprana {VERSION_TEMPRANA}: qué incluye">
						<Plaquita>Versión temprana {VERSION_TEMPRANA}</Plaquita>
					</a>
				</p>
			{/if}
		</footer>
	</main>
	<div class="marco"><Fileteado /></div>
	<Cajon bind:abierto={secreto} />
</div>

<style>
	/* La caja de fuera mide el sitio que hay: en `rem`, para que cuente también el tamaño del texto. */
	.pared {
		container: pared / inline-size;
		position: relative;
		min-height: 100vh;
	}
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
		gap: var(--esp-4) var(--esp-5);
	}
	.rotulo {
		flex: 1 1 18rem;
		max-width: 30rem;
	}
	h1 {
		margin: 0;
	}
	/* La cinta con el lema: granate de esmalte, con los extremos en cola de golondrina. */
	.lema {
		width: fit-content;
		margin: var(--esp-2) auto 0;
		padding: 2px 2.25rem 4px;
		background: var(--granate);
		clip-path: polygon(0 0, 100% 0, calc(100% - 0.75rem) 50%, 100% 100%, 0 100%, 0.75rem 50%);
		color: var(--sobre-granate);
		font-family: var(--fuente-titulos);
		font-size: 1.125rem;
		text-align: center;
	}
	.puerta,
	.marco {
		display: none;
	}
	/* En estrecho, el pie va debajo del menú: si se viera antes de que llegue, daría un salto. */
	.abriendo,
	.hueco {
		visibility: hidden;
	}
	nav,
	section {
		display: grid;
		gap: var(--esp-3);
	}
	nav {
		gap: var(--esp-5);
	}
	/* Si son pares, de dos en dos: así el menú entero cabe en la primera pantalla de un portátil. */
	.enDos,
	.noche:has(.entrada + .entrada) {
		grid-template-columns: repeat(auto-fit, minmax(min(15rem, 100%), 1fr));
	}
	:is(.enDos, .noche:has(.entrada + .entrada)) .entrada {
		padding-block: var(--esp-2);
	}
	h2,
	.golpe,
	.hecho,
	/* La que se queda sin pareja (el título es el primero de la lista). */
	.enDos .entrada:last-child:nth-child(even) {
		grid-column: 1 / -1;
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
	@container pared (max-width: 37.4rem) {
		main {
			padding: var(--esp-5) var(--esp-3);
		}
		header {
			justify-content: center;
		}
	}
	/* Con sitio: a la izquierda, el rótulo y el menú; a la derecha, la puerta de la cámara, y todo, en su marco. */
	@container pared (min-width: 60rem) {
		main {
			grid-template:
				'rotulo modo' auto
				'rotulo puerta' auto
				'menu puerta' 1fr / minmax(0, 6fr) minmax(0, 7fr);
			gap: var(--esp-3) var(--esp-8);
			max-width: 84rem;
			min-height: 100vh;
			padding: var(--esp-7) var(--esp-8) var(--esp-8);
		}
		/* El rótulo y el conmutador se colocan cada uno en su hueco. */
		header {
			display: contents;
		}
		.rotulo {
			grid-area: rotulo;
			max-width: none;
			padding-bottom: var(--esp-3);
		}
		header > :global(:last-child) {
			grid-area: modo;
			justify-self: end;
			margin-right: var(--esp-5);
		}
		nav,
		main > :global(.problema),
		main > p {
			grid-area: menu;
			align-self: start;
		}
		.abriendo {
			visibility: visible;
		}
		footer {
			grid-area: puerta;
			align-self: center;
			text-align: center;
		}
		.puerta {
			display: block;
			width: min(100%, max(24rem, 100vh - 15rem));
			margin-inline: auto;
		}
		/* La puerta ya enseña los pestillos: de la tira queda solo lo que dice. */
		footer > :global(.pestillos ol) {
			display: none;
		}
		footer > :global(.pestillos p) {
			margin: var(--esp-3) auto 0;
		}
		.marco {
			display: block;
			position: absolute;
			inset: var(--esp-4);
			pointer-events: none;
		}
	}
</style>
