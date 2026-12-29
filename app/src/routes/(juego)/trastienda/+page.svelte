<script lang="ts">
	// La trastienda de la Relojería La Puntual (P35, plan 4.10.1): el sitio donde se cambia lo que se lleva puesto, los
	// trofeos que deja cada distrito y la entrada a lo que no es la historia. Solo es piel: ni la dificultad ni nada de
	// lo que se lee cambian.
	import { untrack } from 'svelte';
	import { page } from '$app/state';
	import Armario from '#lib/coleccion/Armario.svelte';
	import Carteles from '#lib/coleccion/Carteles.svelte';
	import type { NombreCartel } from '#lib/coleccion/carteles.ts';
	import Estanteria from '#lib/coleccion/Estanteria.svelte';
	import { estanteria } from '#lib/coleccion/genero.ts';
	import ParaPracticarYJugar from '#lib/coleccion/ParaPracticarYJugar.svelte';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import { SECCIONES, SOLO_SE_GANAN, type SeVe } from '#lib/coleccion/secciones.ts';
	import { Tratos } from '#lib/coleccion/tratos.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Carne from '#lib/expediente/Carne.svelte';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';

	interface Apartado {
		ver: string;
		nombre: string;
		dibujo: NombreCartel;
		/** Sus armarios, en las dos columnas que hacen con sitio. */
		columnas: [SeVe, string][][];
	}
	/** Las pestañas del plan, más Ferro y la interfaz, que no tenían sitio. */
	const APARTADOS: Apartado[] = [
		{
			ver: 'aspecto',
			nombre: 'Mi aspecto',
			dibujo: 'aspecto',
			columnas: [
				[['marco', 'El marco']],
				[
					['placa', 'La placa'],
					['panuelo', 'El pañuelo']
				]
			]
		},
		{
			ver: 'dial',
			nombre: 'El dial',
			dibujo: 'esmalte_dial',
			columnas: [[['esmalte_dial', 'El esmalte del dial']], [['sonido_dial', 'El sonido del dial']]]
		},
		{ ver: 'estuche', nombre: 'El estuche', dibujo: 'terciopelo', columnas: [[['terciopelo', 'El forro del estuche']]] },
		{
			ver: 'cuaderno',
			nombre: 'Cuaderno y llavero',
			dibujo: 'portada',
			columnas: [[['portada', 'La portada del Cuaderno']], [['anilla', 'La anilla del llavero']]]
		},
		{ ver: 'ferro', nombre: 'Ferro', dibujo: 'ferro', columnas: [[['ferro', 'Lo que lleva Ferro']]] },
		{
			ver: 'interfaz',
			nombre: 'La interfaz',
			dibujo: 'esmalte_interfaz',
			columnas: [[['esmalte_interfaz', 'El esmalte de la interfaz']]]
		},
		{ ver: 'trofeos', nombre: 'Trofeos', dibujo: 'trofeos', columnas: [] }
	];
	const rutaDe = (ver: string) => (ver === APARTADOS[0]!.ver ? '/trastienda' : `/trastienda?ver=${ver}`);
	const CARTELES = APARTADOS.map(({ ver, nombre, dibujo }) => ({ ruta: rutaDe(ver), nombre, dibujo }));
	const seccionDe = (categoria: SeVe) =>
		[...SECCIONES, ...SOLO_SE_GANAN].find((s) => s.categoria === categoria)!;

	const vista = $derived(juego.vista);
	const apartado = $derived(APARTADOS.find((a) => a.ver === page.url.searchParams.get('ver')) ?? APARTADOS[0]!);

	/** Los títulos ganados, con su texto: los dan las insignias. */
	const titulos = $derived.by(() => {
		const ganados = puesto.trastienda?.titulos ?? [];
		if (ganados.length === 0) return [];
		return juego.motor
			.estuche()
			.flatMap((i) => (i.texto?.titulo && ganados.includes(i.id) ? { id: i.id, texto: i.texto.titulo } : []));
	});

	const tratos = new Tratos();
	const ponerTitulo = (id: string) => {
		const texto = titulos.find((t) => t.id === id)?.texto;
		void tratos.dicho({ tipo: 'PonerTitulo', titulo: id || null }, texto ? `Título: ${texto}.` : 'Sin título.');
	};

	$effect(() => {
		if (puesto.porRecoger) untrack(() => void tratos.recoger());
	});
</script>

<svelte:head><title>La trastienda. Revientacajas</title></svelte:head>

<Barra titulo="La trastienda" detalle="Relojería La Puntual" monedas={vista?.monedas}>
	<a class="boton boton--secundario" href="/mercado"><Icono nombre="moneda" />El mercado del Tuerto</a>
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</Barra>

<main id="contenido">
	{#if !puesto.trastienda || !vista}
		<p role="status">Encendiendo la luz de la trastienda…</p>
	{:else}
		<Carteles nombre="Lo que hay en la trastienda" partes={CARTELES} actual={rutaDe(apartado.ver)} />

		{#if tratos.error}
			<p class="problema" role="alert"><Icono nombre="error" tam={20} />{tratos.error}</p>
		{/if}

		{#if apartado.ver === 'trofeos'}
			<Estanteria sitios={estanteria(vista, puesto.trastienda)} />
		{:else}
			<div class="armarios">
				{#each apartado.columnas as columna, i (i)}
					<div class="columna">
						{#if apartado.ver === 'aspecto' && i === 0}
							<div class="tu-carne">
								<Carne />
								<div class="titulo">
									<label for="titulo-puesto">Tu título</label>
									{#if titulos.length > 0}
										<select
											id="titulo-puesto"
											class="campo"
											value={puesto.trastienda.titulo ?? ''}
											onchange={(e) => ponerTitulo(e.currentTarget.value)}
										>
											<option value="">Sin título</option>
											{#each titulos as { id, texto } (id)}<option value={id}>{texto}</option>{/each}
										</select>
									{:else}
										<select id="titulo-puesto" class="campo" disabled><option>Sin título</option></select>
									{/if}
									<p>Los títulos van debajo de tu nombre y los dan <a href="/insignias">las insignias</a>.</p>
								</div>
							</div>
						{/if}
						{#each columna as [categoria, titulo] (categoria)}
							<Armario seccion={seccionDe(categoria)} {titulo} {tratos}>
								{#if categoria === 'panuelo'}
									<a class="boton boton--texto" href="/ajustes/perfil">Cambiar la silueta</a>
								{:else if categoria === 'terciopelo'}
									<a class="boton boton--texto" href="/insignias">Ver el estuche</a>
								{:else if categoria === 'portada'}
									<a class="boton boton--texto" href="/cuaderno/apuntes">Abrir el Cuaderno</a>
								{:else if categoria === 'anilla'}
									<a class="boton boton--texto" href="/llavero">Ver el llavero</a>
								{/if}
							</Armario>
						{/each}
					</div>
				{/each}
			</div>
		{/if}

		<ParaPracticarYJugar />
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
	p {
		margin: 0;
	}
	/* Con sitio, dos columnas de armarios; en estrecho, uno debajo de otro. */
	.armarios {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(28rem, 100%), 1fr));
		align-items: start;
		gap: var(--esp-5);
	}
	.columna {
		container: armarios / inline-size;
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-5);
	}
	.tu-carne {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		align-content: start;
		gap: var(--esp-4);
	}
	.titulo {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		justify-items: start;
		gap: var(--esp-1);
	}
	.titulo select {
		max-width: 100%;
	}
	.titulo label {
		font-weight: 600;
	}
	.titulo p {
		color: var(--texto-tenue);
		font-size: 1rem;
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
	}
</style>
