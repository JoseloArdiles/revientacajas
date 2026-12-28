<script lang="ts">
	// El mercado del Tuerto (P34, plan 4.10.2): donde se gastan las monedas en caprichos que se ven. Nada de lo que
	// enseña cuesta dinero, nada sale al azar y nada desaparece.
	//
	// Elegir algo es probarlo: el dial, el carné o Ferro se lo ponen al lado, y no se gasta nada hasta pulsar «Comprar».
	// Lo que se acaba de comprar se puede devolver. Las obras de Herrumbre se pagan donde se ven: en la vista Ciudad.
	import { untrack } from 'svelte';
	import { afterNavigate } from '$app/navigation';
	import { page } from '$app/state';
	import Carteles from '#lib/coleccion/Carteles.svelte';
	import * as genero from '#lib/coleccion/genero.ts';
	import '#lib/coleccion/madera.css';
	import Percha from '#lib/coleccion/Percha.svelte';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import * as secciones from '#lib/coleccion/secciones.ts';
	import Silenciador from '#lib/coleccion/Silenciador.svelte';
	import Toldo from '#lib/coleccion/Toldo.svelte';
	import { loLleva, Tratos } from '#lib/coleccion/tratos.svelte.ts';
	import VistaPrevia from '#lib/coleccion/VistaPrevia.svelte';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { VistaCosmetico } from '#lib/nucleo/motor.ts';
	import * as textos from '#lib/textos.ts';

	const { PRECIO_SILENCIADOR, MAX_SILENCIADORES } = genero;
	const CARTELES = secciones.SECCIONES.map((s) => ({
		ruta: secciones.rutaDeSeccion(s),
		nombre: s.cartel,
		dibujo: s.categoria
	}));

	const vista = $derived(juego.vista);
	const monedas = $derived(vista?.monedas ?? 0);
	const trato = $derived(vista?.perfil.trato ?? 'neutro');
	const seccion = $derived(secciones.seccionDe(page.url.searchParams.get('ver')));
	const cosas = $derived(secciones.enElPuesto(puesto.trastienda?.cosmeticos ?? [], seccion));

	/** Lo que se está probando en cada sección. Al llegar, lo primero que hay colgado. */
	let probado = $state<Record<string, string>>({});
	const elegida = $derived(
		cosas.find((c) => c.cosmetico.id === probado[seccion.categoria]) ?? cosas[0]
	);

	const tratos = new Tratos();
	$effect(() => {
		if (puesto.porRecoger) untrack(() => void tratos.recoger());
	});

	let elTrato = $state<HTMLElement>();
	let elSilenciador = $state<HTMLElement>();
	/** Lo que se pregunta antes de cobrar, si no se ha quitado en Ajustes. */
	let pregunta = $state<'pieza' | 'silenciador'>('pieza');
	let preguntando = $state(false);

	/** Se vuelve por donde se ha venido. */
	let desdeLaTrastienda = $state(false);
	afterNavigate(({ from }) => {
		if (from?.route.id !== page.route.id) desdeLaTrastienda = from?.route.id === '/(juego)/trastienda';
	});

	const nombreDeInsignia = (id: string | null) =>
		(id !== null && juego.motor.estuche().find((i) => i.id === id)?.texto?.nombre) || undefined;
	const mayuscula = (texto: string) => texto.charAt(0).toLocaleUpperCase('es') + texto.slice(1);
	const teQuedan = (quedan: number) =>
		`Te ${quedan === 1 ? 'queda' : 'quedan'} ${textos.monedas(quedan)}.`;

	function comprar(que: 'pieza' | 'silenciador') {
		pregunta = que;
		if (ajustes.valores.confirmarCompras) preguntando = true;
		else void cobrar();
	}

	/** Cada trato cambia los botones que hay: el foco pasa al que ha ocupado el sitio del pulsado. */
	async function cobrar() {
		preguntando = false;
		if (pregunta === 'silenciador') {
			const hecho = await tratos.conAviso(
				{ tipo: 'ComprarSilenciador' },
				'Silenciador comprado',
				(v) => `${textos.frases(genero.silenciadores(v.silenciadores))} ${teQuedan(v.monedas)}`
			);
			if (hecho) enfocar(elSilenciador);
		} else if (elegida) {
			const { id, nombre } = elegida.cosmetico;
			const hecho = await tratos.conAviso(
				{ tipo: 'Comprar', cosmetico: id },
				`${mayuscula(seccion.pieza)} ${nombre}: ${secciones.segun(seccion, 'es tuyo', 'es tuya')}`,
				(v) => teQuedan(v.monedas)
			);
			if (hecho) enfocar(elTrato);
		}
	}

	async function devolver(c: VistaCosmetico) {
		const { nombre, precio = 0 } = c.cosmetico;
		const hecho = await tratos.devolver(
			c,
			`${mayuscula(seccion.pieza)} ${nombre}: ${secciones.segun(seccion, 'devuelto', 'devuelta')}`,
			(v) => `Recuperas ${textos.monedas(precio)}. Tienes ${textos.numero(v.monedas)}.`
		);
		if (hecho) enfocar(elTrato);
	}

	async function ponerOQuitar(c: VistaCosmetico) {
		if (await tratos.poner(c, seccion, !loLleva(c))) enfocar(elTrato);
	}

	const enfocar = (donde: HTMLElement | undefined) =>
		(donde?.querySelector<HTMLElement>('button, a') ?? donde)?.focus();
</script>

<svelte:head><title>El mercado del Tuerto. Revientacajas</title></svelte:head>

<Barra titulo="El mercado del Tuerto" {...vista && { monedas }}>
	{#if desdeLaTrastienda}
		<a class="boton boton--secundario" href="/trastienda"><Icono nombre="atras" />Volver a la trastienda</a>
	{:else}
		<a class="boton boton--secundario" href="/plano"><Icono nombre="plano" />Volver al plano</a>
	{/if}
</Barra>

<main id="contenido">
	{#if vista && !genero.hayMercado(vista)}
		<!-- Ni la portada ni el plano traen aquí hasta entonces, pero con la dirección se llega. -->
		<p>El mercado se abre al terminar el prólogo. Hasta entonces, guarda las monedas.</p>
		<p><a class="boton boton--principal" href="/plano">Ir al plano</a></p>
	{:else}
		<div class="tuerto">
			<Bocadillo
				quien="Tuerto"
				gesto="contento"
				texto="Psst. Género fino. Las pistas te las cobro en la caja; aquí, solo caprichos."
			/>
		</div>

		<div class="secciones">
			<Carteles nombre="El género" partes={CARTELES} actual={secciones.rutaDeSeccion(seccion)} />
		</div>

		<div class="puesto">
			<Toldo />
			<div class="pared">
				{#if elegida}
					<p class="papel que"><strong>{seccion.nombre}.</strong> {seccion.que}</p>
					<Percha
						rotulo={seccion.nombre}
						que={seccion.categoria}
						cosas={cosas.map((c) => ({
							id: c.cosmetico.id,
							nombre: c.cosmetico.nombre,
							precio: c.cosmetico.precio,
							estado: secciones.enLaEtiqueta(c, seccion, { tiene: monedas, puesto: loLleva(c) }),
							tuya: c.tuyo
						}))}
						elegidas={[elegida.cosmetico.id]}
						alElegir={(id) => {
							probado[seccion.categoria] = id;
							tratos.error = '';
						}}
					/>
				{:else}
					<p class="papel" role="status">Montando el puesto…</p>
				{/if}
			</div>
		</div>

		{#if elegida}
			{@const { cosmetico, insignia, tuyo } = elegida}
			{@const loLlevo = loLleva(elegida)}
			{@const falta = genero.loQueFalta(cosmetico.precio ?? 0, monedas)}
			<section
				class={['probador', { pegado: ajustes.valores.tamano < 1.5 }]}
				aria-labelledby="titulo-probador"
			>
				<VistaPrevia
					que={seccion.categoria}
					cual={cosmetico.id}
					descripcion={seccion.vistaPrevia(cosmetico.nombre)}
				>
					<h2 id="titulo-probador">{cosmetico.nombre}</h2>
					<div class="trato" bind:this={elTrato}>
						{#if tuyo}
							<p class="tuyo">
								<Icono nombre="exito" tam={20} />
								{loLlevo
									? secciones.segun(seccion, 'Es tuyo y está puesto.', 'Es tuya y está puesta.')
									: secciones.segun(seccion, 'Es tuyo.', 'Es tuya.')}
							</p>
							<div class="botones">
								<button
									class={['boton', loLlevo ? 'boton--secundario' : 'boton--principal']}
									aria-disabled={tratos.ocupado}
									onclick={() => void ponerOQuitar(elegida)}
								>
									{loLlevo ? seccion.quitar : seccion.poner}
								</button>
								{#if puesto.trastienda?.se_puede_devolver.includes(cosmetico.id)}
									<button
										class="boton boton--secundario"
										aria-disabled={tratos.ocupado}
										onclick={() => void devolver(elegida)}
									>
										Devolver al Tuerto
									</button>
								{/if}
							</div>
						{:else if secciones.seGana(elegida)}
							{@const nombre = nombreDeInsignia(insignia)}
							<p>No se vende. {secciones.comoSeGana(elegida, nombre, trato)}.</p>
							{#if nombre}
								<a class="boton boton--texto" href="/insignias?ver={insignia}">
									<Icono nombre="insignia" tam={20} />Ver la insignia
								</a>
							{/if}
						{:else}
							<p class="precio"><Icono nombre="moneda" tam={22} />{textos.monedas(cosmetico.precio ?? 0)}</p>
							{#if falta}
								<p class="no-se-fia"><span class="solo-lector">El Tuerto: </span>«Aquí no se fía, colega.»</p>
								<p>{falta}. {genero.comoSeJunta(vista!)}.</p>
							{:else}
								<button
									class="boton boton--principal"
									aria-disabled={tratos.ocupado}
									onclick={() => comprar('pieza')}
								>
									Comprar {secciones.conArticulo(seccion)}
								</button>
							{/if}
						{/if}
					</div>
					{#if tratos.error}
						<p class="problema" role="alert"><Icono nombre="error" tam={20} />{tratos.error}</p>
					{/if}
				</VistaPrevia>
			</section>
		{/if}

		{#if vista}
			{@const lleva = vista.silenciadores}
			{@const falta = genero.loQueFalta(PRECIO_SILENCIADOR, monedas)}
			<section class="mostrador" aria-labelledby="titulo-silenciador">
				<div class="bolsillo" aria-hidden="true">
					{#each { length: MAX_SILENCIADORES }, i (i)}<Silenciador hueco={i >= lleva} />{/each}
				</div>
				<div class="silenciador" bind:this={elSilenciador} tabindex="-1">
					<h2 id="titulo-silenciador">El silenciador</h2>
					<p>
						Se pone en la cerradura antes de probar: si esa combinación falla, no se enciende el piloto. Se gasta al
						probar.
					</p>
					<p>
						<strong>{genero.silenciadores(lleva)}.</strong>
						{#if lleva >= MAX_SILENCIADORES}No caben más.{/if}
					</p>
					{#if vista.ajustes.dificultad === 'aprendiz'}
						<p>Con la dificultad Aprendiz no hace falta: las alarmas no cuestan nada.</p>
					{:else if lleva < MAX_SILENCIADORES && falta}
						<p>Cuesta {textos.monedas(PRECIO_SILENCIADOR)}. {falta}.</p>
					{:else if lleva < MAX_SILENCIADORES}
						<button
							class="boton boton--secundario"
							aria-disabled={tratos.ocupado}
							onclick={() => comprar('silenciador')}
						>
							Comprar un silenciador por {PRECIO_SILENCIADOR}
						</button>
					{/if}
				</div>
				<p class="regla">
					Aquí no se vende nada que enseñe: ni pistas, ni láminas, ni distritos, ni llaves. Las obras de Herrumbre se
					pagan <a href="/plano?vista=ciudad">en la vista Ciudad del plano</a>.
				</p>
			</section>
		{/if}
	{/if}
</main>

<Dialogo
	bind:abierto={preguntando}
	titulo={pregunta === 'silenciador'
		? '¿Comprar un silenciador?'
		: `¿Comprar ${secciones.conArticulo(seccion)} ${elegida?.cosmetico.nombre}?`}
>
	{@const precio = pregunta === 'silenciador' ? PRECIO_SILENCIADOR : (elegida?.cosmetico.precio ?? 0)}
	<p>
		Cuesta {textos.monedas(precio)}. Te {monedas - precio === 1 ? 'quedará' : 'quedarán'}
		{textos.numero(monedas - precio)}.
		{pregunta === 'silenciador'
			? 'El silenciador no se puede devolver.'
			: `Mientras no salgas del mercado, puedes ${secciones.segun(seccion, 'devolverlo', 'devolverla')}.`}
	</p>
	{#snippet botones()}
		<button class="boton boton--secundario" onclick={() => (preguntando = false)}>Seguir mirando</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => void cobrar()}>
			Comprar {pregunta === 'silenciador' ? 'el silenciador' : secciones.conArticulo(seccion)}
		</button>
	{/snippet}
</Dialogo>

<style>
	main {
		max-width: 84rem;
		margin-inline: auto;
		padding: var(--esp-4) var(--esp-5) var(--esp-7);
	}
	h2 {
		margin: 0;
		font-size: 1.375rem;
		line-height: 1.25;
	}
	p {
		margin: 0;
	}
	/* El puesto: la lona, la pared de tablas de la que cuelga el género y, debajo, el mostrador. */
	.pared {
		margin-top: -1.25rem;
		padding: 2.25rem var(--esp-4) var(--esp-5);
		background: linear-gradient(rgb(0 0 0 / 0.55), transparent 5rem), var(--tablas), var(--madera);
		box-shadow:
			inset 7px 0 0 -1px var(--madera-luz),
			inset 9px 0 6px rgb(0 0 0 / 0.4),
			inset -7px 0 0 -1px var(--madera-sombra),
			inset -9px 0 6px rgb(0 0 0 / 0.4);
	}
	.papel {
		width: fit-content;
		margin-inline: auto;
		padding: var(--esp-2) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--hoja);
	}
	.que {
		width: auto;
		margin: 0 0 var(--esp-2);
	}
	.secciones {
		margin-bottom: var(--esp-3);
	}
	.probador {
		padding: var(--esp-4);
		border-radius: var(--radio-puerta);
		background: var(--grano), var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.trato,
	.silenciador {
		display: grid;
		justify-items: start;
		gap: var(--esp-2);
	}
	.precio,
	.tuyo,
	.problema {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		font-weight: 600;
	}
	.precio :global(svg) {
		color: var(--laton);
	}
	.tuyo {
		color: var(--exito);
	}
	.no-se-fia {
		font-style: italic;
	}
	.problema {
		color: var(--error);
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-2) var(--esp-3);
	}
	/* El mostrador: el canto de una tabla gruesa y, delante, su frente esmaltado. */
	.mostrador {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4) var(--esp-5);
		padding: calc(var(--esp-5) + 1rem) var(--esp-5) var(--esp-4);
		border-radius: 0 0 var(--radio-ventanilla) var(--radio-ventanilla);
		background:
			var(--canto-de-madera) 0 0 / 100% 1.125rem no-repeat,
			linear-gradient(rgb(0 0 0 / 0.3), transparent) 0 1.125rem / 100% 0.75rem no-repeat,
			var(--grano),
			var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.bolsillo {
		display: grid;
		flex: 0 1 14.5rem;
		grid-template-columns: repeat(3, minmax(0, 1fr));
		gap: var(--esp-2);
	}
	/* Si no caben los dos, el bolsillo se queda encima. */
	.silenciador {
		flex: 1 1 18rem;
		min-width: 0;
	}
	.silenciador .boton {
		hyphens: manual;
	}
	.silenciador:focus-visible {
		outline: var(--foco-anillo);
		outline-offset: var(--foco-separacion);
	}
	.regla {
		flex: 1 0 100%;
		max-width: none;
		padding-top: var(--esp-3);
		border-top: 1px solid color-mix(in srgb, var(--borde) 45%, transparent);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	/* Con sitio, el puesto a la izquierda y el probador a la derecha, siempre a la vista. */
	@media (min-width: 1000px) {
		main {
			display: grid;
			grid-template: auto auto 1fr auto / minmax(0, 1fr) min(24rem, 38%);
			column-gap: var(--esp-6);
		}
		/* Las dos columnas no comparten filas: el Tuerto asoma al lado del toldo. */
		.secciones {
			grid-area: 1 / 1;
			min-width: 0;
		}
		.puesto {
			grid-area: 2 / 1 / span 2;
			display: grid;
			grid-template-rows: auto 1fr;
		}
		.mostrador {
			grid-area: 4 / 1;
		}
		.tuerto {
			grid-area: 1 / 2 / span 2;
			margin-bottom: var(--esp-4);
		}
		.probador {
			grid-area: 3 / 2 / span 2;
			align-self: start;
			position: sticky;
			top: var(--esp-4);
		}
	}
	/* Sin él, el probador se queda pegado abajo mientras se mira el género, si no tapa demasiado. */
	@media (max-width: 999px) {
		.tuerto {
			margin-bottom: var(--esp-4);
		}
		.puesto {
			margin-bottom: var(--esp-3);
		}
		.probador {
			margin-bottom: var(--esp-5);
		}
	}
	@media (max-width: 999px) and (min-height: 600px) {
		.pegado {
			position: sticky;
			z-index: 3;
			bottom: 0;
			box-shadow: var(--relieve-1), 0 -10px 24px -10px var(--sombra-puerta);
		}
		/* Lo que tiene el foco no se queda nunca debajo. */
		:global(html:has(.probador.pegado)) {
			scroll-padding-bottom: 15rem;
		}
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-3) var(--esp-3) var(--esp-6);
		}
		.pared {
			padding-inline: var(--esp-3);
		}
		.pegado {
			--columnas: 7.5rem minmax(0, 1fr);
			--hueco-del-marco: 4px;
			margin-inline: calc(-1 * var(--esp-3));
			padding: var(--esp-3) var(--esp-3) max(var(--esp-3), var(--banda-sonido, 0px));
			border-radius: var(--radio-puerta) var(--radio-puerta) 0 0;
		}
		.mostrador {
			padding-inline: var(--esp-4);
		}
	}
	@media (min-width: 600px) and (max-width: 999px) {
		.probador {
			--columnas: min(13rem, 42%) minmax(0, 1fr);
		}
	}
</style>
