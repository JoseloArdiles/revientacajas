<script lang="ts">
	// La caja del distrito, escrita de verdad (T13, plan 4.6.4): se escribe el código, el taller lo compila con el
	// Rust del equipo y lo pone a prueba. Ni los errores ni las pruebas que fallan encienden alarmas.
	//
	// En el Banco Central es una fase del proyecto final: usa los archivos que quien juega escribió en las de antes, la
	// última es un atraco entero contra la cerradura del Jefe y, al superarla, el proyecto se puede medir.
	import { tick, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import { retoEnElDiario } from '#lib/diario/pantallas.svelte.ts';
	import Escenas from '#lib/escena/Escenas.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import type { Evento, Parada, Rubrica as UnaRubrica, VistaPartida } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import {
		cajaDeLaRuta,
		rutaDelMontaje,
		rutaDelResumen,
		rutaDeParada,
		rutaDeRueda
	} from '#lib/rutas.ts';
	import {
		leerTrabajo,
		medirProyecto,
		probarReto,
		retoDelTaller,
		type Archivo,
		type Avance,
		type Diagnostico,
		type InformeProyecto,
		type InformeReto,
		type VistaRetoTaller
	} from '#lib/taller.ts';
	import AbrirCamara from '#lib/taller/AbrirCamara.svelte';
	import Atraco from '#lib/taller/Atraco.svelte';
	import Banco from '#lib/taller/Banco.svelte';
	import Casos from '#lib/taller/Casos.svelte';
	import Chapuzas from '#lib/taller/Chapuzas.svelte';
	import { encargoDe, type Encargo } from '#lib/taller/encargo.ts';
	import Errores from '#lib/taller/Errores.svelte';
	import { mensaje, taller } from '#lib/taller/estado.svelte.ts';
	import Indicador from '#lib/taller/Indicador.svelte';
	import Marcha from '#lib/taller/Marcha.svelte';
	import { conPiezas, estanPuestas, piezasPropias } from '#lib/taller/piezas.ts';
	import Pruebas from '#lib/taller/Pruebas.svelte';
	import Rubrica from '#lib/taller/Rubrica.svelte';
	import { resumenDelReto, resumenDeMedir } from '#lib/taller/textos.ts';
	import { Trabajo } from '#lib/taller/trabajo.svelte.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';

	interface Props {
		data: { parada: Parada };
		params: { id: string; caja: string };
	}
	let { data, params }: Props = $props();

	const vista = $derived(juego.vista);
	const caja = $derived(vista && cajaDeLaRuta(vista, data.parada, params.caja));
	const parada = $derived(vista?.paradas.find((p) => p.parada === data.parada));
	/** Lo que se cuenta antes de esta caja. Lo de después espera a que se vea el resumen. */
	const escena = $derived(
		caja?.acceso === 'Abierta' ? undefined : juego.escenaPendiente(data.parada)
	);

	let encargo = $state.raw<Encargo>();
	let reto = $state.raw<VistaRetoTaller>();
	let trabajo = $state.raw<Trabajo>();
	let informe = $state.raw<InformeReto>();
	/** Por dónde va lo que se está haciendo, y en qué ha quedado lo último: probar el código o medir el proyecto. */
	let avance = $state<string>();
	let resumen = $state<{ frase: string; bien: boolean }>();
	/** Los errores de lo último que se ha compilado. */
	let diagnosticos = $state.raw<readonly Diagnostico[]>([]);
	let medido = $state.raw<{ rubrica: UnaRubrica; informe: InformeProyecto }>();
	/** La cámara, mientras se abre. */
	let camara = $state.raw<{ eventos: readonly Evento[]; vista: VistaPartida }>();
	/** Los archivos que quien juega escribió en las fases de antes, para esta. */
	let propias = $state.raw<readonly Archivo[]>([]);
	let error = $state('');
	/** Cuántas pistas se han pedido. */
	let pistas = $state(0);
	let premio = $state<HTMLElement>();

	const total = $derived((reto?.visibles.length ?? 0) + (reto?.ocultas ?? 0));
	const enElDiario = retoEnElDiario(() => ({ reto: reto?.id, pruebas: total, listo: taller.listo }));
	const esFase = $derived(data.parada === 'banco');
	/** Los mismos archivos que `propias`, como los hizo el Jefe. */
	const delJefe = $derived(reto?.archivos.filter((a) => propias.some((p) => p.ruta === a.ruta)) ?? []);
	const estanLasPropias = $derived(estanPuestas(trabajo?.archivos ?? [], propias));
	const estanLasDelJefe = $derived(estanPuestas(trabajo?.archivos ?? [], delJefe));
	/** Se puede medir desde que se supera la última fase, también otro día. */
	const seMide = $derived(
		reto?.forma === 'cerradura' && (informe?.superado || caja?.escrita)
	);

	/** Las piezas de las fases de antes que se han escrito y superado en el taller. */
	async function traerPiezas(para: VistaRetoTaller): Promise<Archivo[]> {
		const fases = vista?.cajas.filter((c) => c.parada === 'banco') ?? [];
		if (!caja || !esFase) return [];
		const antes = fases.slice(0, fases.findIndex((c) => c.id === caja.id)).filter((c) => c.escrita);
		// Si una no se puede leer, esta fase se puede hacer igual: usa la del Jefe.
		const suyas = antes.map(async ({ id }) => ({
			reto: await retoDelTaller(id),
			trabajo: await leerTrabajo(id).catch(() => null)
		}));
		return piezasPropias(para, await Promise.all(suyas));
	}

	async function entrar() {
		error = '';
		informe = undefined;
		resumen = undefined;
		medido = undefined;
		diagnosticos = [];
		pistas = 0;
		// Una caja que no existe (una dirección mal copiada) lleva a la parada sin decir que se abre después.
		if (!caja || caja.acceso === 'Bloqueada') {
			await goto(`${rutaDeParada(data.parada)}${caja ? '?aviso=bloqueada' : ''}`, { replace: true });
			return;
		}
		// En la web, y en las cajas que solo se montan, se va a la cerradura de siempre.
		const cual = caja.reto_de_escribir;
		if (!cual || !esEscritorio()) {
			await goto(rutaDeRueda(caja), { replace: true });
			return;
		}
		try {
			encargo = encargoDe(cual);
			const nuevo = await retoDelTaller(cual);
			propias = await traerPiezas(nuevo);
			const suyo = new Trabajo(cual, conPiezas(nuevo.archivos, propias), cual);
			await taller.preparado();
			await suyo.abrir();
			// Se empieza por lo que hay que escribir, no por lo que ya viene hecho.
			suyo.cual = Math.max(
				0,
				suyo.archivos.findIndex((a) => !nuevo.hechos.includes(a.ruta))
			);
			reto = nuevo;
			trabajo = suyo;
		} catch (e) {
			error = mensaje(e);
		}
	}
	$effect(() => {
		void [data.parada, params.caja];
		untrack(() => void entrar());
	});

	function contar(a: Avance) {
		if (a.tipo === 'Compilando') avance = undefined;
		else if (a.tipo === 'Probando') avance = `Prueba ${a.numero} de ${a.total}…`;
		else if (a.tipo === 'Chapuza') avance = `Tus pruebas, con la chapuza ${a.numero} de ${a.total}…`;
	}

	async function probar() {
		if (!trabajo || !reto || !caja || !taller.listo || taller.trabajando) return;
		const { id } = reto;
		informe = undefined;
		resumen = undefined;
		diagnosticos = [];
		avance = undefined;
		const nuevo = await trabajo.probar(
			(archivos) => probarReto(id, archivos, contar),
			(i) => i.diagnosticos
		);
		informe = nuevo;
		if (!nuevo) return;
		enElDiario(nuevo);
		diagnosticos = nuevo.diagnosticos;
		resumen = { frase: resumenDelReto(nuevo), bien: nuevo.superado };
		const eventos = await taller.registrar(nuevo.apunte);
		if (!nuevo.superado) return;
		sonido.tocar('sello_conforme');
		const cobrado = eventos.find((e) => e.tipo === 'BotinCobrado');
		taller.escrita = { caja: caja.id, monedas: cobrado?.monedas ?? 0 };
		if (vista && eventos.some((e) => e.tipo === 'CamaraAbierta')) camara = { eventos, vista };
	}

	async function trasLaCamara() {
		camara = undefined;
		await tick();
		premio?.focus();
	}

	async function medir() {
		if (!trabajo || !reto || !taller.listo || taller.trabajando) return;
		const { id } = reto;
		resumen = undefined;
		diagnosticos = [];
		avance = 'El Escribano está midiendo tu proyecto…';
		const nuevo = await trabajo.probar(
			(archivos) => medirProyecto(id, archivos, (a) => a.tipo !== 'Compilando' && contar(a)),
			(i) => i.diagnosticos
		);
		if (!nuevo) return;
		const eventos = await taller.registrar(nuevo.apunte);
		const rubrica = eventos.find((e) => e.tipo === 'RubricaLista')?.rubrica;
		if (rubrica) medido = { rubrica, informe: nuevo };
		diagnosticos = nuevo.diagnosticos;
		resumen = { frase: resumenDeMedir(nuevo, rubrica), bien: rubrica?.orfebre ?? false };
	}
</script>

<svelte:head>
	<title>{encargo ? `${textos.sinMarcas(encargo.titulo)}. ` : ''}{parada?.nombre ?? ''}. Revientacajas</title>
</svelte:head>

<Barra titulo={parada?.nombre ?? ''} detalle={caja ? `${textos.cualCaja(caja)}, escrita en el taller` : 'Escrita en el taller'} monedas={vista?.monedas}>
	<Indicador />
	<a class="boton boton--secundario" href={rutaDeParada(data.parada)}><Icono nombre="atras" />Salir</a>
</Barra>

<main id="contenido">
	{#if error}
		<Problema titulo="No se ha podido abrir esta {esFase ? 'fase' : 'caja'} en el taller">
			<p>{error}</p>
			{#snippet botones()}
				<button class="boton boton--principal" onclick={() => void entrar()}>Volver a intentarlo</button>
				{#if caja}
					<a class="boton boton--secundario" href={rutaDelMontaje(caja)}>Montarla por piezas</a>
				{/if}
			{/snippet}
		</Problema>
	{:else if escena}
		<Escenas parada={data.parada} />
	{:else if caja && encargo && reto && trabajo}
		<div class="columnas">
			<section class="encargo" aria-labelledby="titulo-encargo">
				<h2 id="titulo-encargo"><Texto texto={encargo.titulo} /></h2>
				<p><Texto texto={encargo.enunciado} /></p>
				{#if reto.visibles.length > 0}
					<h3>Casos de ejemplo</h3>
					{#if reto.ocultas > 0}
						<p class="tenue">Las pruebas tienen más casos que estos: son {total} en total.</p>
					{/if}
					<Casos casos={reto.visibles} />
				{/if}

				{#if propias.length > 0}
					<h3>Lo que ya tienes hecho</h3>
					<p>
						{#if estanLasPropias}
							Se usa lo que escribiste en las fases de antes:
						{:else if estanLasDelJefe}
							Se usa lo que hizo el Jefe:
						{:else}
							Has cambiado algo de esto desde que lo escribiste:
						{/if}
						<Texto texto={textos.lista(propias.map((p) => `\`${p.ruta}\``))} />.
					</p>
					<div class="piezas">
						{#if !estanLasDelJefe}
							<button
								class="boton boton--secundario"
								onclick={() => void trabajo?.cambiarPiezas(delJefe, 'Ahora se usan los archivos del Jefe.')}
							>
								Usar los del Jefe
							</button>
						{/if}
						{#if !estanLasPropias}
							<button
								class="boton boton--secundario"
								onclick={() => void trabajo?.cambiarPiezas(propias, 'Ahora se usan los archivos que escribiste.')}
							>
								Usar los míos
							</button>
						{/if}
					</div>
				{/if}

				{#if pistas > 0}
					<h3>Pistas del Tuerto</h3>
					<ol>
						{#each encargo.pistas.slice(0, pistas) as pista, i (i)}
							<li><Texto texto={pista.texto} /></li>
						{/each}
					</ol>
				{/if}
				{#if pistas < encargo.pistas.length}
					<button class="boton boton--secundario" onclick={() => (pistas += 1)}>
						<Icono nombre="chuleta" />{pistas === 0 ? 'Pedir pista al Tuerto' : 'Pedir otra pista'}
					</button>
					<p class="tenue">En el taller no cuestan nada.</p>
				{/if}
			</section>

			<div class="mesa">
				<Banco
					{trabajo}
					que="el código del principio"
					hechos={reto.hechos}
					oncompilar={() => void probar()}
					alCompilar="compila y prueba"
				>
					{#snippet botones()}
						{#if taller.listo}
							<button
								class="boton boton--principal"
								aria-disabled={taller.trabajando}
								onclick={() => void probar()}
							>
								Compilar y probar
							</button>
						{:else}
							<a class="boton boton--principal" href="/taller/preparar">Preparar el taller</a>
							<a class="boton boton--secundario" href={rutaDelMontaje(caja)}>Montarla por piezas</a>
						{/if}
					{/snippet}
				</Banco>

				<section aria-label="Resultado">
					<Marcha {avance} resumen={resumen?.frase} bien={resumen?.bien} />
					<Errores {diagnosticos} />
					{#if informe?.nota}<p><Texto texto={informe.nota} /></p>{/if}
					{#if informe?.superado}
						<a class="boton boton--principal" bind:this={premio} href={rutaDelResumen(caja)}>Ver lo que te llevas</a>
					{/if}
					{#if seMide}
						<Rubrica {medido} ocupado={taller.trabajando || !taller.listo} alMedir={() => void medir()} />
					{/if}
					{#if informe}
						<!-- El atraco es la única prueba de la última fase, y se cuenta mejor en su cuadro. -->
						{@const pruebas = informe.atraco ? [] : informe.pruebas}
						{#if informe.atraco}<Atraco atraco={informe.atraco} />{/if}
						{#if pruebas.length + informe.propias.length > 0}
							<Pruebas {pruebas} propias={informe.propias} />
						{/if}
						{#if informe.chapuzas.length > 0}
							<div class="jefe">
								<h2>Las chapuzas del Palanca</h2>
								<p>El taller pone cada una en tu código y vuelve a pasar tus pruebas: alguna tiene que fallar.</p>
								<Chapuzas chapuzas={informe.chapuzas} />
							</div>
						{/if}
						{#if informe.solucion.length > 0}
							{@const suya = informe.solucion.filter((a) => !reto?.hechos.includes(a.ruta))}
							<div class="jefe">
								<h2>Cómo lo hizo el Jefe</h2>
								{#each suya as { ruta, codigo } (ruta)}
									{#if reto.archivos.length > 1}<h3><code translate="no">{ruta}</code></h3>{/if}
									<CodigoLeible {codigo} etiqueta="El código del Jefe{suya.length > 1 ? `: ${ruta}` : ''}" />
								{/each}
								<p><Texto texto={encargo.explicacion} /></p>
							</div>
						{/if}
					{/if}
				</section>
			</div>
		</div>
	{:else}
		<p role="status">Preparando la mesa…</p>
	{/if}
	{#if camara}
		<AbrirCamara eventos={camara.eventos} vista={camara.vista} alAcabar={() => void trasLaCamara()} />
	{/if}
</main>

<style>
	main {
		max-width: 96rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.columnas {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-5);
		align-items: start;
	}
	@media (min-width: 1000px) {
		.columnas {
			grid-template-columns: minmax(18rem, 1fr) minmax(0, 2fr);
		}
	}
	.encargo {
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.encargo .boton {
		background: var(--esmalte);
	}
	.mesa,
	.mesa section,
	.jefe {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
	}
	.mesa section > .boton {
		justify-self: start;
	}
	h2 {
		margin: 0 0 var(--esp-2);
		font-size: 1.375rem;
	}
	h3 {
		margin: var(--esp-5) 0 var(--esp-2);
		font-size: 1.125rem;
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	.piezas {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin-bottom: var(--esp-4);
	}
	.jefe h3 {
		margin: 0;
	}
	ol {
		display: grid;
		gap: var(--esp-3);
		margin: 0 0 var(--esp-4);
		padding-left: 1.5rem;
	}
	.tenue {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		.encargo {
			padding: var(--esp-3) var(--esp-4) var(--esp-4);
		}
	}
</style>
