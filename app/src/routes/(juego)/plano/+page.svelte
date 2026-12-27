<script lang="ts">
	// El plano de Herrumbre (P05, plan 4.5.1): la Línea 1, parada a parada. Es una secuencia de verdad, así que
	// es una lista ordenada con sus números. Se ve de dos maneras, con los mismos enlaces: la línea (`PlanoLinea1`) y la
	// maqueta de la ciudad (`VistaCiudad`), que se descarga al abrirla.
	import { tick, untrack, type Component } from 'svelte';
	import { afterNavigate, goto } from '$app/navigation';
	import { page } from '$app/state';
	import { atajoDe } from '#lib/cerradura/teclas.ts';
	import { hayMercado } from '#lib/coleccion/genero.ts';
	import { anunciador } from '#lib/director/anunciador.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { cambiarSeccion, seccion } from '#lib/estado/documento.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { consejos } from '#lib/ferro/consejos.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pestillos from '#lib/interfaz/Pestillos.svelte';
	import { cerrarFicha, elegirParada, fichaAbierta } from '#lib/plano/ficha.svelte.ts';
	import Marco from '#lib/plano/Marco.svelte';
	import { paradaActual, paradasDelPlano, sePuedeElegir } from '#lib/plano/paradas.ts';
	import PlanoLinea1 from '#lib/plano/PlanoLinea1.svelte';
	import { dondeSeguir, finalSuperado } from '#lib/rutas.ts';

	const vista = $derived(juego.vista);
	/** Solo se descarga si esta compilación trae los datos de uso (`PUBLIC_DATOS_USO`). */
	const cargarPregunta = import.meta.env.PUBLIC_DATOS_USO
		? () => import('#lib/datos-uso/EnElPlano.svelte')
		: undefined;
	/** Con el prólogo terminado: antes no se sabe qué es una rueda, y no se podría decidir con conocimiento. */
	const datosDeUso = $derived(
		vista?.paradas[0]?.estado === 'terminada' ? juego.abierta?.datosDeUso : undefined
	);
	const seguir = $derived(vista && dondeSeguir(vista));
	const aqui = $derived(vista && paradaActual(vista));
	const paradas = $derived(vista ? paradasDelPlano(vista, aqui, juego.indice?.distritos) : []);

	// --- Las dos vistas ---------------------------------------------------------------------------------

	type Vista = 'plano' | 'ciudad';
	/** Manda la dirección y, si no lo dice, la última que se eligió. */
	const PRIMERA: Vista = untrack(() => {
		const pedida = page.url.searchParams.get('vista') ?? (ajustes.activa && seccion(ajustes.activa, 'plano').vista);
		return pedida === 'ciudad' ? 'ciudad' : 'plano';
	});
	let elegida = $state<Vista>(PRIMERA);
	/** Mientras llega la ciudad, sigue puesta la que había. */
	let puesta = $state<Vista | undefined>(PRIMERA === 'plano' ? 'plano' : undefined);
	type VistaDelPlano = Component<{
		paradas: typeof paradas;
		elegida?: ReturnType<typeof fichaAbierta>;
		alElegir?: typeof elegirParada;
	}>;
	let VistaCiudad = $state.raw<VistaDelPlano>();
	let noCarga = $state(false);
	let seHaCambiado = $state(false);

	async function poner(cual: Vista) {
		elegida = cual;
		noCarga = false;
		if (cual === 'ciudad') {
			try {
				VistaCiudad ??= (await import('#lib/ciudad/VistaCiudad.svelte')).default;
			} catch (e) {
				console.error(e);
				elegida = 'plano';
				noCarga = true;
			}
		}
		// Mientras se descargaba se ha podido cambiar de idea.
		if (elegida === cual || noCarga) puesta = elegida;
	}
	$effect(() => untrack(() => void poner(PRIMERA)));

	async function cambiar(cual: Vista) {
		seHaCambiado = true;
		if (ajustes.activa) cambiarSeccion(ajustes.activa, 'plano', { vista: cual });
		await poner(cual);
	}

	let sitio = $state<HTMLElement>();
	/** Con la tecla, el foco se queda en la misma parada, que en la otra vista está en otro sitio. */
	async function tecla(e: KeyboardEvent) {
		if (atajoDe(e) !== 'vista') return;
		e.preventDefault();
		const enlaces = () => [...(sitio?.querySelectorAll<HTMLElement>('ol a') ?? [])];
		const cual = enlaces().indexOf(document.activeElement as HTMLElement);
		await cambiar(elegida === 'plano' ? 'ciudad' : 'plano');
		await tick();
		enlaces()[cual]?.focus();
		if (!noCarga) anunciador().decir(elegida === 'ciudad' ? 'Vista Ciudad.' : 'Vista Plano.');
	}

	// La dirección dice qué vista es, para poder guardarla o compartirla. Con una ficha al lado, la dirección es la suya.
	const ficha = $derived(paradas.find((p) => p.parada === fichaAbierta()));
	$effect(() => {
		const ruta = puesta === 'ciudad' ? '/plano?vista=ciudad' : '/plano';
		if (!puesta || ficha || location.pathname + location.search === ruta) return;
		void goto(ruta, { shallow: true, replace: true, reset: false });
	});

	// Al llegar desde otra pantalla, el foco va a la parada actual, y no al título (plan 4.5.1). En el móvil, la línea se
	// desplaza hasta ella; al volver con «atrás» no, que el navegador ya recuerda por dónde se iba.
	let llegada = $state<'nueva' | 'atras'>();
	afterNavigate(({ from, to, type, shallow }) => {
		if (type === 'enter' || shallow || from?.route.id === to?.route.id) return;
		llegada = type === 'popstate' ? 'atras' : 'nueva';
	});
	$effect(() => {
		if (!llegada || !puesta || !vista) return;
		const deNuevas = llegada === 'nueva';
		llegada = undefined;
		const suya = sitio?.querySelector<HTMLElement>('ol a[aria-current]');
		if (!suya) return;
		suya.focus({ preventScroll: true });
		const { top, bottom } = suya.getBoundingClientRect();
		if (deNuevas && (top < 0 || bottom > innerHeight)) suya.scrollIntoView({ block: 'center' });
	});

	/** Al cerrar la ficha, el foco vuelve a su parada. */
	let abierta: number | undefined;
	$effect(() => {
		if (ficha) abierta = paradas.indexOf(ficha);
		else if (abierta !== undefined) {
			const cual = abierta;
			abierta = undefined;
			void tick().then(() => sitio?.querySelectorAll<HTMLElement>('ol a')[cual]?.focus());
		}
	});
</script>

<svelte:window onkeydown={tecla} />

<svelte:head><title>Plano de Herrumbre. Revientacajas</title></svelte:head>

<Barra titulo="Plano de Herrumbre" monedas={vista?.monedas}>
	{#if vista && hayMercado(vista)}
		<a class="boton boton--secundario" href="/mercado"><Icono nombre="moneda" />El mercado del Tuerto</a>
	{/if}
	<a class="boton boton--secundario" href="/cuaderno/apuntes"><Icono nombre="cuaderno" />Cuaderno</a>
	<!-- Con cuatro cosas en la barra, la casa va sola: así cabe todo en una fila. -->
	<a class="boton boton--icono" href="/" aria-label="Volver a la portada"><Icono nombre="casa" /></a>
</Barra>

<main id="contenido">
	{#if vista}
		<div class="arriba">
			<Pestillos {vista} />
			{#if seguir && aqui !== undefined}
				<p class="seguir">
					<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>
					<span>{seguir.lugar}</span>
				</p>
			{:else if vista.cajas.some((c) => c.acceso === 'Abierta')}
				<p>
					{finalSuperado(vista)
						? 'Noches libres. El golpe del siglo está hecho: puedes repetir cualquier caja.'
						: 'Aquí termina la primera noche. Puedes repetir cualquier caja abierta mientras llega el tranvía.'}
				</p>
			{/if}
		</div>
		{#if cargarPregunta && datosDeUso && !consejos.actual}
			{#await cargarPregunta() then { default: EnElPlano }}
				<EnElPlano datos={datosDeUso} />
			{/await}
		{/if}
		<div class={['mesa', { conFicha: ficha }]} bind:this={sitio}>
			<Marco
				vista={elegida}
				alCambiar={cambiar}
				nota={sePuedeElegir(paradas) ? 'Puedes elegir el orden' : undefined}
			>
				{#if noCarga}
					<p class="no-carga" role="alert">
						<Icono nombre="aviso" />La vista Ciudad no se ha podido cargar. Puedes seguir con el plano.
					</p>
				{/if}
				{#key puesta}
					<div class={{ fundido: seHaCambiado }}>
						{#if puesta === 'ciudad' && VistaCiudad}
							<VistaCiudad {paradas} elegida={ficha?.parada} alElegir={elegirParada} />
						{:else if puesta}
							<PlanoLinea1 {paradas} elegida={ficha?.parada} alElegir={elegirParada} />
						{:else}
							<!-- Se ha entrado ya en la ciudad, y está llegando. -->
							<div class="llegando" aria-busy="true"></div>
						{/if}
					</div>
				{/key}
			</Marco>
			{#if ficha}
				{#await import('#lib/plano/FichaAlLado.svelte') then { default: FichaAlLado }}
					<div class="al-lado"><FichaAlLado parada={ficha} alCerrar={cerrarFicha} /></div>
				{/await}
			{/if}
		</div>
	{/if}
</main>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-5);
		max-width: 78rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	/* Con sitio, los pestillos a un lado y por dónde se sigue al otro: así el plano empieza más arriba. */
	.arriba {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-4) var(--esp-6);
	}
	.arriba > :global(.pestillos) {
		flex: 1 1 40rem;
		max-width: 46rem;
		min-width: 0;
	}
	.arriba > p {
		flex: 1 1 18rem;
		margin: 0;
	}
	.seguir {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-4);
	}
	.mesa {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		align-items: start;
		gap: var(--esp-5);
	}
	/* Al cambiar de vista, la otra se enciende: en 120 ms con movimiento reducido y de una vez sin él. */
	.fundido {
		animation: aparecer var(--dur-media) var(--curva-salida);
	}
	@keyframes aparecer {
		from {
			opacity: 0;
		}
	}
	.no-carga {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		max-width: none;
		margin: 0;
		padding: var(--esp-3) var(--esp-5);
	}
	.llegando {
		min-height: 60vh;
	}
	@media (min-width: 1200px) {
		main:has(.conFicha) {
			max-width: 100rem;
		}
		.conFicha {
			grid-template-columns: minmax(0, 1fr) 22rem;
		}
		.al-lado {
			position: sticky;
			top: var(--esp-4);
			max-height: calc(100vh - 2 * var(--esp-4));
			overflow: auto;
			border-radius: var(--radio-puerta);
		}
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
