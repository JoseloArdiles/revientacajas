<script lang="ts">
	// El Cuaderno por dentro (P20, plan 4.9.5): los separadores, la búsqueda, la lista y la hoja elegida. Lo usan su
	// pantalla y el panel que se abre dentro de una caja. Todo son enlaces: cada hoja tiene su dirección.
	import { onMount, tick } from 'svelte';
	import { atajoDe, teclaDe } from '#lib/cerradura/teclas.ts';
	import Portada from '#lib/coleccion/Portada.svelte';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import OtraVez from '#lib/escena/OtraVez.svelte';
	import AlLado from '#lib/expediente/AlLado.svelte';
	import Separadores from '#lib/expediente/Separadores.svelte';
	import { consejo } from '#lib/ferro/consejos.svelte.ts';
	import { distritosDescargados } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import * as cuaderno from './cuaderno.ts';
	import Detalle from './Detalle.svelte';
	import Sellos from './Sellos.svelte';

	interface Props {
		seccion: cuaderno.Seccion;
		/** La hoja abierta. */
		cual?: string;
		alCerrar: () => unknown;
	}
	let { seccion, cual, alCerrar }: Props = $props();

	let listo = $state(false);
	let texto = $state('');
	let campo: HTMLInputElement;
	let sitio: HTMLElement;

	const partes = Object.entries(cuaderno.SECCIONES).map(([ruta, nombre]) => ({
		ruta: `/cuaderno/${ruta}`,
		nombre
	}));
	const VACIOS: Record<cuaderno.Seccion, string> = {
		apuntes:
			'Tu cuaderno está en blanco. Cada concepto que aprendas se apuntará aquí solo, con su ejemplo.',
		glosario: 'El glosario se está cargando.',
		laminas: 'Todavía no has visto ninguna lámina.',
		articulos: 'Todavía no hay ningún artículo del Escribano.',
		ideas: 'No tienes ninguna idea a revisar. Aquí se apuntan las que se resisten, para volver sobre ellas.',
		sellos: ''
	};

	// Lo que cuentan los distritos se descarga aparte: aquí hacen falta todos a los que se ha llegado.
	const llegadas = () =>
		(juego.vista?.paradas ?? []).filter((p) =>
			['abierta', 'terminada', 'convalidada'].includes(p.estado)
		);
	onMount(async () => {
		for (const p of llegadas()) await juego.cargarParada(p.parada, { todo: true }).catch(console.error);
		listo = true;
	});

	const leidos = new Map<string, cuaderno.DistritoLeido>();
	function leer(ruta: string): cuaderno.DistritoLeido | undefined {
		const suyo = distritosDescargados.get(ruta);
		if (!leidos.has(ruta) && suyo) leidos.set(ruta, JSON.parse(suyo) as cuaderno.DistritoLeido);
		return leidos.get(ruta);
	}

	const todas = $derived.by(() => {
		const { indice, vista, conColeccion } = juego;
		if (!listo || !indice || !vista) return [];
		const { ideas_a_revisar, errores_vistos } = juego.motor.expediente();
		return cuaderno.hojas({
			indice,
			distritos: llegadas().flatMap(({ parada, estado }) => {
				const rutas = indice.distritos.find((d) => d.parada === parada)?.archivos ?? [];
				return rutas.flatMap(({ ruta }) => {
					const datos = leer(ruta);
					return datos ? { parada, terminada: estado !== 'abierta', datos } : [];
				});
			}),
			llaves: juego.motor.llavero(),
			terminos: conColeccion ? juego.motor.glosario() : [],
			ideas: ideas_a_revisar,
			errores: errores_vistos
		});
	});
	const buscando = $derived(texto.trim() !== '');
	const seVen = $derived(
		buscando ? cuaderno.buscar(todas, texto) : todas.filter((h) => h.seccion === seccion)
	);
	const grupos = $derived(
		Object.entries(cuaderno.SECCIONES)
			.map(([id, nombre]) => ({ id, nombre, suyas: seVen.filter((h) => h.seccion === id) }))
			.filter((g) => g.suyas.length > 0)
	);
	const hoja = $derived(todas.find((h) => h.seccion === seccion && h.id === cual));
	const ideas = $derived(todas.flatMap((h) => (h.seccion === 'ideas' ? [h.titulo] : [])));
	/** Las láminas que se pueden abrir: un término solo enseña la suya si es una de ellas. */
	const laminas = $derived(new Set(todas.flatMap((h) => (h.seccion === 'laminas' ? [h.id] : []))));

	/** Al volver a la lista, el foco va a la hoja que se estaba leyendo. */
	async function cerrar() {
		const enlace = `/cuaderno/${seccion}/${cual}`;
		await alCerrar();
		await tick();
		sitio.querySelector<HTMLElement>(`a[href="${enlace}"]`)?.focus();
	}

	function teclas(e: KeyboardEvent) {
		if (atajoDe(e) === 'buscar') {
			e.preventDefault();
			campo.focus();
		}
	}
</script>

<svelte:window onkeydown={teclas} />

<Separadores nombre="Partes del Cuaderno" {partes} actual="/cuaderno/{seccion}" />

<div class="dentro" bind:this={sitio}>
	<!-- Cuál se lleva se sabe un momento después de abrir la partida: hasta entonces, solo su sitio. -->
	<div class="entrada">
		<div class="chica">{#if puesto.trastienda}<Portada id={puesto.portada} />{/if}</div>
		<search>
			<label>
				<span>Buscar en el cuaderno</span>
				<input
					bind:this={campo}
					bind:value={texto}
					type="search"
					autocomplete="off"
					spellcheck="false"
					aria-keyshortcuts={teclaDe('buscar')}
					{@attach consejo('cuaderno')}
				/>
			</label>
			<p class="solo-lector" role="status">
				{buscando && listo ? textos.cuantos(seVen.length, 'resultado', 'resultados') : ''}
			</p>
		</search>
	</div>
	{#if listo}<OtraVez />{/if}

	{#if !listo}
		<p role="status">Abriendo el cuaderno…</p>
	{:else if seccion === 'sellos' && !buscando}
		<Sellos sellos={juego.motor.expediente().sellos} />
	{:else if buscando && seVen.length === 0}
		<p>
			No hay nada con «{texto.trim()}» en tu cuaderno. Prueba con otra palabra o
			<a href="/cuaderno/glosario" onclick={() => (texto = '')}>mira el glosario completo</a>.
		</p>
	{:else if seVen.length === 0}
		<p>{VACIOS[seccion]}</p>
	{:else}
		<AlLado titulo={hoja && textos.sinMarcas(hoja.titulo)} alCerrar={() => void cerrar()} ancho={seccion === 'laminas' ? 'lamina' : 'medio'} enSitio>
			{#snippet lista()}
				{#each grupos as grupo (grupo.id)}
					{#if buscando}<h2>{grupo.nombre}</h2>{/if}
					<ul>
						{#each grupo.suyas as una (una.id)}
							<li>
								<a
									href="/cuaderno/{una.seccion}/{una.id}"
									aria-current={una === hoja ? 'true' : undefined}
									data-sveltekit-reset="false"
								>
									{#if una.seccion === 'articulos'}<strong class="codigo" translate="no">{una.id}</strong>{/if}
									<Texto texto={una.titulo} />
								</a>
							</li>
						{/each}
					</ul>
				{/each}
			{/snippet}
			{#snippet detalle()}
				{#if hoja}{#key `${hoja.seccion}/${hoja.id}`}<Detalle {hoja} {ideas} {laminas} />{/key}{/if}
			{/snippet}
			{#snippet vacio()}
				<div class="cerrado">
					{#if puesto.trastienda}<Portada id={puesto.portada} ancho={216} />{/if}
					<p class="tenue">Elige una hoja para leerla.</p>
				</div>
			{/snippet}
		</AlLado>
	{/if}
</div>

<style>
	.dentro {
		max-width: 80rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.entrada {
		container-type: inline-size;
		display: flex;
		align-items: center;
		gap: var(--esp-4);
		margin-bottom: var(--esp-5);
	}
	search {
		flex: 1;
		min-width: 0;
	}
	/* La portada: grande al lado de la lista mientras no se lee ninguna hoja y, donde no cabe, con la búsqueda. */
	.chica {
		flex: none;
		width: 3.5rem;
		aspect-ratio: 102 / 131;
	}
	@container (min-width: 800px) {
		.chica {
			display: none;
		}
	}
	.cerrado {
		display: grid;
		justify-items: center;
		align-content: center;
		gap: var(--esp-4);
		min-height: 24rem;
	}
	label {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-3);
		font-weight: 600;
	}
	input {
		flex: 1;
		min-width: min(100%, 14rem);
		max-width: 28rem;
		min-height: var(--zona-pulsable);
		padding: 6px var(--esp-3);
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		font-weight: 400;
	}
	h2 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1.125rem;
	}
	ul {
		display: grid;
		gap: 2px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	ul a {
		display: block;
		min-height: var(--zona-pulsable);
		padding: 9px var(--esp-4);
		border-radius: var(--radio-ficha);
		color: var(--texto);
		text-decoration: none;
	}
	ul a:hover {
		background: var(--esmalte-alto);
	}
	ul a[aria-current] {
		border: var(--borde-elegido, 0);
		background: var(--esmalte-alto);
		box-shadow:
			var(--relieve-1),
			inset 4px 0 0 var(--laton);
		font-weight: 600;
	}
	.codigo {
		margin-right: var(--esp-2);
		font-family: var(--fuente-codigo);
	}
	.tenue {
		color: var(--texto-tenue);
	}
	@media (max-width: 599px) {
		.dentro {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
