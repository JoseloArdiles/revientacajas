<script module lang="ts">
	import { unaVez } from '#lib/descargas.ts';
	import { leerIndice } from '#lib/nucleo/indice.ts';
	import { descargarContenido } from '#lib/nucleo/motor.ts';

	/**
	 * Los de todas las etapas. Cada uno es un reto del distrito que enseña lo que se practica, así que vienen repartidos;
	 * la app de escritorio los lleva dentro, y leerlos no gasta red. La caja blindada va en archivos aparte y no tiene.
	 */
	const encargosDelTaller = unaVez(async () => {
		const { distritos } = await leerIndice();
		const rutas = distritos.flatMap((d) => d.archivos ?? []).filter(({ ruta }) => !ruta.includes('-blindada.'));
		return porEtapa(await Promise.all(rutas.map(({ ruta }) => descargarContenido(ruta))));
	});
</script>

<script lang="ts">
	// Los encargos de una etapa (T14, plan 4.10.5): la lista y, debajo, el que se está haciendo con su mesa. Sin ninguno
	// elegido, la etapa es para probar lo que se quiera, y eso lo pinta la pantalla (`children`).
	//
	// Todos se hacen sobre la misma copia de la etapa: lo que se cambia en uno sigue ahí en el siguiente.
	import { onMount, tick, type Snippet } from 'svelte';
	import SalidaTerminal from '#lib/cerradura/SalidaTerminal.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import {
		comprobarEncargo,
		type Ejecucion,
		type Etapa,
		type InformeEjecucion,
		type PropiaHecha
	} from '#lib/taller.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import Banco from './Banco.svelte';
	import {
		elSiguiente,
		encargosHechos,
		porEtapa,
		resumenDelEncargo,
		type EncargoDeEtapa
	} from './encargos.ts';
	import Errores from './Errores.svelte';
	import { mensaje, taller } from './estado.svelte.ts';
	import Marcha from './Marcha.svelte';
	import Pruebas from './Pruebas.svelte';
	import Terminal from './Terminal.svelte';
	import { resumenDeEjecutar } from './textos.ts';
	import type { Trabajo } from './trabajo.svelte.ts';

	interface Props {
		etapa: Etapa;
		trabajo: Trabajo;
		/** Para preguntar «¿Restaurar la etapa 01?». */
		que: string;
		ejecutar: (codigo: string, escrito: string) => Promise<InformeEjecucion>;
		/** La etapa a su aire, cuando no hay ningún encargo en la mesa. */
		children: Snippet;
	}

	let { etapa, trabajo, que, ejecutar, children }: Props = $props();

	interface Resultado {
		resumen: string;
		bien: boolean;
		informe: InformeEjecucion;
		propias: readonly PropiaHecha[];
		/** `undefined`: solo se ha ejecutado la etapa. */
		superado?: boolean;
	}

	let encargos = $state.raw<readonly EncargoDeEtapa[]>();
	let problema = $state('');
	let elegido = $state.raw<EncargoDeEtapa>();
	/** Cuántas pistas se han pedido del que está en la mesa. */
	let pistas = $state(0);
	let resultado = $state.raw<Resultado>();
	/** Todo lo que se ha tecleado al ejecutar la etapa, desde el principio. */
	let escrito = '';
	let lista = $state<HTMLElement>();
	let titulo = $state<HTMLElement>();

	const hechos = $derived.by(() => {
		// Con cada acción cambia la vista, y con ella puede haber uno más.
		void juego.vista;
		return juego.abierta ? encargosHechos(juego.motor.exportar()) : new Set<string>();
	});
	const cuantosHechos = $derived(encargos?.filter((e) => hechos.has(e.id)).length ?? 0);
	const siguiente = $derived(elegido && encargos && elSiguiente(encargos, hechos, elegido.id));

	async function leer() {
		problema = '';
		try {
			encargos = (await encargosDelTaller()).get(etapa.id) ?? [];
		} catch (e) {
			problema = mensaje(e);
		}
	}
	onMount(() => void leer());

	async function elegir(encargo: EncargoDeEtapa) {
		if (elegido?.id !== encargo.id) {
			elegido = encargo;
			pistas = 0;
			resultado = undefined;
			await tick();
		}
		titulo?.focus();
	}

	async function dejar() {
		elegido = undefined;
		resultado = undefined;
		await tick();
		lista?.focus();
	}

	async function comprobar() {
		if (!elegido || !taller.listo || taller.trabajando) return;
		const { id } = elegido;
		resultado = undefined;
		const nuevo = await trabajo.probar(
			([archivo]) => comprobarEncargo(id, archivo?.codigo ?? ''),
			(i) => i.informe.diagnosticos
		);
		if (!nuevo) return;
		// Recién abierta la partida, el motor puede no tener todavía la lista de insignias, y sin ella no daría ninguna.
		if (nuevo.apunte) await juego.coleccion;
		const eventos = await taller.registrar(nuevo.apunte);
		if (nuevo.superado) sonido.tocar('sello_conforme');
		if (elegido?.id !== id) return;
		resultado = {
			resumen: resumenDelEncargo(nuevo, eventos, !!juego.abierta),
			bien: nuevo.superado,
			superado: nuevo.superado,
			informe: nuevo.informe,
			propias: nuevo.propias
		};
	}

	async function correr(tecleado = '') {
		if (!taller.listo || taller.trabajando) return;
		const { id } = elegido ?? {};
		escrito = tecleado;
		const informe = await trabajo.probar(
			([archivo]) => ejecutar(archivo?.codigo ?? '', tecleado),
			(i) => i.diagnosticos
		);
		if (!informe || elegido?.id !== id) return;
		resultado = {
			resumen: resumenDeEjecutar(informe, 'La etapa'),
			bien: informe.ejecucion?.fin.tipo === 'termina',
			informe,
			propias: []
		};
	}

	/** Al comprobar teclea el taller, así que no se pregunta nada: la etapa se para donde se le acaba lo escrito. */
	const sinPreguntar = (ejecucion: Ejecucion): Ejecucion =>
		ejecucion.fin.tipo === 'espera_entrada'
			? {
					...ejecucion,
					fin: { tipo: 'otro', detalle: 'Aquí se queda esperando a que alguien escriba: para comprobar el encargo, basta.' }
				}
			: ejecucion;
</script>

<section class="encargos" aria-labelledby="titulo-encargos">
	<div class="cabecera">
		<h2 id="titulo-encargos" tabindex="-1" bind:this={lista}>Encargos</h2>
		{#if encargos}<p>{cuantosHechos} de {encargos.length} hechos</p>{/if}
	</div>
	{#if problema}
		<p class="problema" role="alert">
			<Icono nombre="error" tam={20} />No se han podido leer los encargos. {problema}
		</p>
		<button class="boton boton--secundario" onclick={() => void leer()}>Volver a intentarlo</button>
	{:else if encargos}
		{#if !elegido}
			<p>Cambios que pide la banda, de menos a más. El taller los comprueba, y cada uno se paga la primera vez.</p>
		{/if}
		<ol>
			{#each encargos as encargo (encargo.id)}
				{@const hecho = hechos.has(encargo.id)}
				{@const enLaMesa = elegido?.id === encargo.id}
				<li>
					<button class={{ hecho }} aria-current={enLaMesa ? 'true' : undefined} onclick={() => void elegir(encargo)}>
						<Icono nombre={hecho ? 'exito' : 'lapiz'} />
						<span>
							<strong><Texto texto={encargo.titulo} /></strong>
							<span class="tenue">{hecho ? 'Hecho' : 'Por hacer'}{enLaMesa ? '. En la mesa' : ''}</span>
						</span>
					</button>
				</li>
			{/each}
		</ol>
	{:else}
		<p role="status">Leyendo los encargos…</p>
	{/if}
</section>

{#if elegido}
	<div class="columnas">
		<section class="encargo" aria-labelledby="titulo-encargo">
			<h2 id="titulo-encargo" tabindex="-1" bind:this={titulo}><Texto texto={elegido.titulo} /></h2>
			<p><Texto texto={elegido.enunciado} /></p>
			{#if elegido.texto}<div class="sale"><SalidaTerminal salida={{ texto: elegido.texto, panico: false }} /></div>{/if}
			{#if pistas > 0}
				<h3>Pistas del Tuerto</h3>
				<ol class="pistas">
					{#each elegido.pistas.slice(0, pistas) as pista, i (i)}
						<li><Texto texto={pista.texto} /></li>
					{/each}
				</ol>
			{/if}
			<div class="botones">
				{#if pistas < elegido.pistas.length}
					<button class="boton boton--secundario" onclick={() => (pistas += 1)}>
						<Icono nombre="chuleta" />{pistas === 0 ? 'Pedir pista al Tuerto' : 'Pedir otra pista'}
					</button>
				{/if}
				<button class="boton boton--secundario" onclick={() => void dejar()}>Dejar el encargo</button>
			</div>
			{#if pistas < elegido.pistas.length}<p class="tenue">En el taller, las pistas no cuestan nada.</p>{/if}
		</section>

		<div class="mesa">
			<Banco {trabajo} {que} oncompilar={() => void comprobar()} alCompilar="comprueba el encargo">
				{#snippet botones()}
					{#if taller.listo}
						<button
							class="boton boton--principal"
							aria-disabled={taller.trabajando}
							onclick={() => void comprobar()}
						>
							Comprobar el encargo
						</button>
						<button
							class="boton boton--secundario"
							aria-disabled={taller.trabajando}
							onclick={() => void correr()}
						>
							Ejecutar la etapa
						</button>
					{:else if taller.estado}
						<a class="boton boton--principal" href="/taller/preparar">Preparar el taller</a>
					{/if}
				{/snippet}
			</Banco>

			<section aria-label="Resultado">
				<Marcha resumen={resultado?.resumen} bien={resultado?.bien} />
				{#if resultado}
					{@const { informe, propias, superado } = resultado}
					{#if superado}
						<div class="hecho-ya">
							<p><Texto texto={elegido.explicacion} /></p>
							{#if siguiente}
								{@const otro = siguiente}
								<button class="boton boton--secundario" onclick={() => void elegir(otro)}>Siguiente encargo</button>
							{:else}
								<p>No queda ningún encargo por hacer en esta etapa.</p>
								{#if etapa.numero < 14}
									<a class="boton boton--secundario" href="/taller/etapa/{etapa.numero + 1}">
										Ir a la etapa {etapa.numero + 1}
									</a>
								{/if}
							{/if}
						</div>
					{/if}
					{#if propias.length > 0}
						<Pruebas {propias} />
					{:else if informe.ejecucion}
						<Terminal
							ejecucion={superado === undefined ? informe.ejecucion : sinPreguntar(informe.ejecucion)}
							ocupado={taller.trabajando}
							alEscribir={(linea) => void correr(`${escrito}${linea}\n`)}
						/>
					{/if}
					<Errores diagnosticos={informe.diagnosticos} />
				{/if}
			</section>
		</div>
	</div>
{:else}
	{@render children()}
{/if}

<style>
	.encargos {
		margin-bottom: var(--esp-5);
	}
	.cabecera {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: var(--esp-1) var(--esp-4);
		margin-bottom: var(--esp-2);
	}
	.cabecera p {
		margin: 0;
		font-weight: 600;
	}
	h2 {
		margin: 0;
		font-size: 1.375rem;
	}
	/* Reciben el foco para que se sepa dónde se está, pero no se pulsan: el aro sobra. */
	h2:focus {
		outline: none;
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1.125rem;
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	.problema {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
	}
	.problema > :global(svg) {
		flex: none;
		color: var(--error);
	}
	.encargos ol {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	.encargos li button {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		width: 100%;
		height: 100%;
		min-height: 4rem;
		padding: var(--esp-2) var(--esp-4);
		border: 0;
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
		color: var(--texto);
		font: inherit;
		text-align: left;
		cursor: pointer;
	}
	.encargos li button:hover {
		background: var(--esmalte);
	}
	.encargos [aria-current] {
		border: var(--borde-elegido, 0);
		box-shadow:
			inset 5px 0 0 var(--laton),
			var(--relieve-1);
	}
	.encargos li :global(svg) {
		flex: none;
		color: var(--laton);
	}
	.encargos .hecho :global(svg) {
		color: var(--exito);
	}
	strong {
		display: block;
	}
	.tenue {
		color: var(--texto-tenue);
		font-size: 1rem;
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
	.encargo h2 {
		margin-bottom: var(--esp-2);
	}
	.encargo .boton {
		background: var(--esmalte);
	}
	.encargo .tenue {
		margin: var(--esp-3) 0 0;
	}
	.sale {
		margin-bottom: var(--esp-4);
	}
	.pistas {
		display: grid;
		gap: var(--esp-3);
		margin: 0 0 var(--esp-4);
		padding-left: 1.5rem;
		overflow-wrap: anywhere;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
	.mesa,
	.mesa section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
	}
	.hecho-ya {
		padding: var(--esp-4) var(--esp-5);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow:
			inset 5px 0 0 var(--exito),
			var(--relieve-1);
	}
	@media (max-width: 599px) {
		.encargo,
		.hecho-ya {
			padding: var(--esp-3) var(--esp-4) var(--esp-4);
		}
	}
</style>
