<script lang="ts">
	// La caja del distrito, escrita de verdad (T13, plan 4.6.4): se escribe el código, el taller lo compila con el
	// Rust del equipo y lo pone a prueba. Ni los errores ni las pruebas que fallan encienden alarmas.
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import SalidaTerminal from '#lib/cerradura/SalidaTerminal.svelte';
	import CodigoLeible from '#lib/codigo/CodigoLeible.svelte';
	import Escenas from '#lib/escena/Escenas.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import {
		cajaDeLaRuta,
		rutaDelMontaje,
		rutaDelResumen,
		rutaDeParada,
		rutaDeRueda
	} from '#lib/rutas.ts';
	import {
		probarReto,
		retoDelTaller,
		type Avance,
		type InformeReto,
		type VistaRetoTaller
	} from '#lib/taller.ts';
	import Banco from '#lib/taller/Banco.svelte';
	import { encargoDe, type Encargo } from '#lib/taller/encargo.ts';
	import Errores from '#lib/taller/Errores.svelte';
	import { mensaje, taller } from '#lib/taller/estado.svelte.ts';
	import Indicador from '#lib/taller/Indicador.svelte';
	import Marcha from '#lib/taller/Marcha.svelte';
	import Pruebas from '#lib/taller/Pruebas.svelte';
	import { resumenDelReto } from '#lib/taller/textos.ts';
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
	let avance = $state<string>();
	let error = $state('');
	/** Cuántas pistas se han pedido. */
	let pistas = $state(0);

	const total = $derived((reto?.visibles.length ?? 0) + (reto?.ocultas ?? 0));

	async function entrar() {
		error = '';
		if (!caja || caja.acceso === 'Bloqueada') {
			await goto(`${rutaDeParada(data.parada)}?aviso=bloqueada`, { replace: true });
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
			reto = await retoDelTaller(cual);
			const nuevo = new Trabajo(cual, reto.archivos, cual);
			await taller.preparado();
			await nuevo.abrir();
			trabajo = nuevo;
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
	}

	async function probar() {
		if (!trabajo || !reto || !caja || !taller.listo || taller.trabajando) return;
		const { id } = reto;
		informe = undefined;
		avance = undefined;
		const nuevo = await trabajo.probar(
			(archivos) => probarReto(id, archivos, contar),
			(i) => i.diagnosticos
		);
		informe = nuevo;
		if (!nuevo) return;
		const eventos = await taller.registrar(nuevo.apunte);
		if (!nuevo.superado) return;
		sonido.tocar('sello_conforme');
		const cobrado = eventos.find((e) => e.tipo === 'BotinCobrado');
		taller.escrita = { caja: caja.id, monedas: cobrado?.monedas ?? 0 };
	}
</script>

<svelte:head>
	<title>{encargo ? `${textos.sinMarcas(encargo.titulo)}. ` : ''}{parada?.nombre ?? ''}. Revientacajas</title>
</svelte:head>

<Barra titulo={parada?.nombre ?? ''} detalle="Caja del distrito, escrita en el taller" monedas={vista?.monedas}>
	<Indicador />
	<a class="boton boton--secundario" href={rutaDeParada(data.parada)}><Icono nombre="atras" />Salir</a>
</Barra>

<main id="contenido">
	{#if error}
		<Problema titulo="No se ha podido abrir esta caja en el taller">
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
					<ul>
						{#each reto.visibles as { nombre, codigo, programa }, i (i)}
							<li>
								<Texto texto={nombre} />
								{#if codigo}<code class="llamada" translate="no">{codigo.trim()}</code>{/if}
								{#if programa?.entrada}
									<span class="tenue">Se teclea:</span>
									<SalidaTerminal salida={{ texto: programa.entrada, panico: false }} />
								{/if}
								{#if programa?.salida}
									<span class="tenue">Tiene que salir:</span>
									<SalidaTerminal salida={{ texto: programa.salida, panico: false }} />
								{/if}
							</li>
						{/each}
					</ul>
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
				<Banco {trabajo} que="el código del principio" oncompilar={() => void probar()} alCompilar="compila y prueba">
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
					<Marcha {avance} resumen={informe && resumenDelReto(informe)} bien={informe?.superado} />
					{#if informe}
						{#if informe.nota}<p><Texto texto={informe.nota} /></p>{/if}
						{#if informe.superado}
							<a class="boton boton--principal" href={rutaDelResumen(caja)}>Ver lo que te llevas</a>
						{/if}
						{#if informe.pruebas.length + informe.propias.length > 0}
							<Pruebas pruebas={informe.pruebas} propias={informe.propias} />
						{/if}
						<Errores diagnosticos={informe.diagnosticos} />
						{#if informe.solucion.length > 0}
							<div class="jefe">
								<h2>Cómo lo hizo el Jefe</h2>
								{#each informe.solucion as { ruta, codigo } (ruta)}
									<CodigoLeible {codigo} etiqueta="El código del Jefe" />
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
	ul,
	ol {
		display: grid;
		gap: var(--esp-3);
		margin: 0 0 var(--esp-4);
		padding-left: 1.5rem;
	}
	.llamada {
		display: block;
		margin-top: var(--esp-1);
		overflow-wrap: anywhere;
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
