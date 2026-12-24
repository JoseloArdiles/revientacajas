<script lang="ts">
	// La trastienda de la Relojería La Puntual (P35, plan 4.10.1): los trofeos que deja cada distrito, y el sitio donde
	// se cambia lo que se lleva puesto. Solo es piel: ni la dificultad ni nada de lo que se lee cambian.
	//
	// Es la versión mínima: la estantería, el pañuelo y el dial. La mesa de trabajo, las láminas y los demás modos tienen
	// ya su entrada en otras pantallas o llegan más adelante.
	import { untrack } from 'svelte';
	import { estanteria, SECCIONES } from '#lib/coleccion/genero.ts';
	import '#lib/coleccion/madera.css';
	import Percha from '#lib/coleccion/Percha.svelte';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import Reloj from '#lib/coleccion/Reloj.svelte';
	import { Tratos } from '#lib/coleccion/tratos.svelte.ts';
	import Trofeo from '#lib/coleccion/Trofeo.svelte';
	import VistaPrevia from '#lib/coleccion/VistaPrevia.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Plaquita from '#lib/interfaz/Plaquita.svelte';

	const vista = $derived(juego.vista);
	const cosmeticos = $derived(puesto.trastienda?.cosmeticos ?? []);

	const estante = $derived(vista && puesto.trastienda ? estanteria(vista, puesto.trastienda) : []);
	const conseguidos = $derived(estante.filter(({ trofeo }) => trofeo.tuyo).length);

	/** Lo que se lleva puesto y lo que hay para cambiarlo, de cada sección del mercado. */
	const armarios = $derived(
		SECCIONES.map((seccion) => {
			const cual = seccion.categoria === 'panuelo' ? puesto.panuelo : puesto.esmalte;
			const suyas = cosmeticos.filter((c) => c.tuyo && c.cosmetico.categoria === seccion.categoria);
			return { seccion, cual, suyas, nombre: suyas.find((c) => c.cosmetico.id === cual)?.cosmetico.nombre };
		}).reverse()
	);

	const TITULOS = { esmalte_dial: 'El dial', panuelo: 'Mi aspecto' };
	const tratos = new Tratos();

	$effect(() => {
		if (puesto.porRecoger) untrack(() => void tratos.recoger());
	});
</script>

<svelte:head><title>La trastienda. Revientacajas</title></svelte:head>

<Barra titulo="La trastienda" detalle="Relojería La Puntual" monedas={vista?.monedas}>
	<a class="boton boton--secundario" href="/mercado"><Icono nombre="moneda" />El mercado del Tuerto</a>
	<a class="boton boton--secundario" href="/clasico"><Icono nombre="taquilla" />La máquina del Tuerto</a>
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</Barra>

<main id="contenido">
	{#if !puesto.trastienda || !vista}
		<p role="status">Encendiendo la luz de la trastienda…</p>
	{:else}
		<section class="estanteria" aria-labelledby="titulo-trofeos">
			<div class="cabeza">
				<h2 id="titulo-trofeos"><Plaquita>Trofeos</Plaquita></h2>
				<p class="papel">
					{conseguidos} de {estante.length}. Cada distrito que termines deja aquí el suyo.
				</p>
			</div>
			<div class="reloj"><Reloj /></div>
			<ul>
				{#each estante as { trofeo, parada } (trofeo.cosmetico.id)}
					<li class:falta={!trofeo.tuyo}>
						{#if trofeo.tuyo}
							<div class="trofeo"><Trofeo cual={trofeo.cosmetico.id} /></div>
							<p class="papel"><strong>{trofeo.cosmetico.nombre}</strong>{parada?.nombre ?? ''}</p>
						{:else}
							<div class="trofeo hueco" aria-hidden="true"></div>
							<p class="papel"><strong>Un sitio libre</strong>Termina «{parada?.nombre}» para llenarlo.</p>
						{/if}
					</li>
				{/each}
			</ul>
		</section>

		{#if tratos.error}
			<p class="problema" role="alert"><Icono nombre="error" tam={20} />{tratos.error}</p>
		{/if}

		<div class="armarios">
			{#each armarios as { seccion, cual, suyas, nombre } (seccion.categoria)}
				{#if cual && nombre}
					<section class="armario" aria-labelledby="titulo-{seccion.categoria}">
						<div class="puesto">
							<VistaPrevia
								que={seccion.categoria}
								{cual}
								descripcion={seccion.vistaPrevia(nombre)}
								silueta={vista.perfil.silueta}
							>
								<h2 id="titulo-{seccion.categoria}">{TITULOS[seccion.categoria]}</h2>
								<p>Llevas puesto: <strong>{nombre}</strong>.</p>
								{#if seccion.categoria === 'panuelo'}
									<a class="boton boton--texto" href="/ajustes/perfil">Cambiar la silueta</a>
								{/if}
							</VistaPrevia>
						</div>
						<div class="pared">
							<Percha
								rotulo={seccion.nombre}
								que={seccion.categoria}
								cosas={suyas.map(({ cosmetico: { id, nombre } }) => ({
									id,
									nombre,
									estado: id === cual ? 'Puesto' : undefined,
									tuya: true
								}))}
								elegida={cual}
								alElegir={(id) => {
									const elegido = suyas.find((c) => c.cosmetico.id === id)?.cosmetico.nombre;
									void tratos.dicho({ tipo: 'Equipar', cosmetico: id }, `${elegido}: puesto.`);
								}}
							/>
							<p class="papel mas">
								En <a href={seccion.ruta}>el mercado del Tuerto</a> hay más.
							</p>
						</div>
					</section>
				{/if}
			{/each}
		</div>
	{/if}
</main>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-5);
		max-width: 84rem;
		margin-inline: auto;
		padding: var(--esp-4) var(--esp-5) var(--esp-7);
	}
	h2,
	p {
		margin: 0;
	}
	h2 {
		font-size: 1.375rem;
		line-height: 1.25;
	}
	.papel {
		padding: 6px 12px;
		border-radius: var(--radio-ficha);
		background: var(--hoja);
		box-shadow:
			0 2px 0 rgb(0 0 0 / 0.34),
			0 8px 12px -8px rgb(0 0 0 / 0.6);
		font-size: 1rem;
		line-height: 1.35;
	}
	.papel a {
		color: var(--laton);
	}
	/* El mueble: el fondo de tablas dentro de su marco, y un estante grueso por cada fila de trofeos. */
	.estanteria,
	.pared {
		border-radius: 6px;
		background: linear-gradient(rgb(0 0 0 / 0.42), transparent 4.5rem), var(--tablas), var(--madera);
		box-shadow:
			inset 0 0 0 8px var(--madera),
			inset 0 0 0 9px var(--madera-luz),
			inset 0 0 0 11px var(--madera-sombra),
			inset 0 14px 18px rgb(0 0 0 / 0.45),
			var(--relieve-1);
	}
	.estanteria {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: start;
		gap: 0 var(--esp-5);
		padding: var(--esp-5);
	}
	.cabeza {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-4);
	}
	.cabeza h2 {
		font-size: 1.25rem;
	}
	.reloj {
		grid-column: 2;
		grid-row: 1 / span 2;
		width: 7.5rem;
	}
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(9.5rem, 100%), 1fr));
		row-gap: var(--esp-4);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	/* Cada trofeo trae su trozo de tabla: en fila, es un solo estante. */
	li {
		display: grid;
		grid-template-rows: auto 1fr;
		justify-items: center;
		text-align: center;
	}
	.trofeo {
		display: grid;
		justify-items: center;
		align-content: end;
		width: 100%;
		height: 9.25rem;
		padding-bottom: 1rem;
		background: var(--canto-de-madera) 0 100% / 100% 1.125rem no-repeat;
	}
	.trofeo > :global(svg) {
		width: 7.5rem;
	}
	/* Donde no hay nada, el cerco que deja el polvo. */
	.hueco::after {
		content: '';
		width: 5.5rem;
		height: 0.75rem;
		margin-bottom: 2px;
		border: 2px dashed rgb(255 255 255 / 0.4);
		border-radius: 50%;
	}
	li .papel {
		margin: -5px var(--esp-2) 0;
	}
	li strong {
		display: block;
	}
	/* Con sitio, los dos armarios al lado; en estrecho, uno debajo de otro. */
	.armarios {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(28rem, 100%), 1fr));
		gap: var(--esp-5);
	}
	.armario {
		display: grid;
		grid-template: auto 1fr / minmax(0, 1fr);
		border-radius: var(--radio-puerta) var(--radio-puerta) 6px 6px;
		background: var(--grano), var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.puesto {
		--columnas: min(12rem, 42%) minmax(0, 1fr);
		padding: var(--esp-4);
	}
	.pared {
		padding: var(--esp-5) var(--esp-5) var(--esp-4);
	}
	.mas {
		width: fit-content;
		margin-top: var(--esp-4);
	}
	.problema {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		color: var(--error);
		font-weight: 600;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-3) var(--esp-3) var(--esp-6);
		}
		.estanteria,
		.pared {
			padding: var(--esp-4);
		}
		.estanteria {
			grid-template-columns: minmax(0, 1fr);
		}
		.reloj {
			display: none;
		}
		.puesto {
			--columnas: 8.5rem minmax(0, 1fr);
		}
	}
</style>
