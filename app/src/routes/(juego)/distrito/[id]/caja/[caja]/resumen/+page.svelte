<script lang="ts">
	// El resumen de la caja (P14, plan 4.8.1): qué se ha ganado y qué se ha aprendido. Es un sitio para parar
	// con calma: seguir y dejarlo pesan lo mismo, y no hay ninguna cuenta atrás.
	//
	// Al abrir la última caja de una parada va dentro del resumen del distrito (P15). Desde aquí también se repite una
	// caja que ya se abrió: es la dirección que se puede enlazar, porque entrar no empieza nada.
	//
	// En el Banco Central, las cajas son las fases del proyecto final. Al terminar la última se acaba el juego: de aquí
	// se va a su escena, y de ella, a los créditos.
	import { goto } from '$app/navigation';
	import Escenas from '#lib/escena/Escenas.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Carne from '#lib/expediente/Carne.svelte';
	import FerroDeCasa from '#lib/ferro/FerroDeCasa.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import BarraDeBotin from '#lib/resumen/BarraDeBotin.svelte';
	import DelDistrito from '#lib/resumen/DelDistrito.svelte';
	import { lasQueSeAbren } from '#lib/resumen/distrito.ts';
	import * as frases from '#lib/resumen/frases.ts';
	import LlavesTrabajadas from '#lib/resumen/LlavesTrabajadas.svelte';
	import LoGanado from '#lib/resumen/LoGanado.svelte';
	import { repetir } from '#lib/resumen/repetir.ts';
	import RuedasDeLaCaja from '#lib/resumen/RuedasDeLaCaja.svelte';
	import { cajaDeLaRuta, rutaDeParada, rutaDeRueda, rutaParaEscribir } from '#lib/rutas.ts';
	import { taller } from '#lib/taller/estado.svelte.ts';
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
	const enJuego = $derived(vista?.en_juego);
	/** Es la caja que se acaba de abrir. De una de otro día ya no se sabe qué dio. */
	const reciente = $derived(!!enJuego?.abierta && enJuego.caja?.id === caja?.id);
	/** Se acaba de escribir en el taller: no ha habido ruedas. */
	const escrita = $derived(taller.escrita?.caja === caja?.id ? taller.escrita : undefined);
	const cerradura = $derived(reciente ? enJuego?.cerradura : undefined);
	const ruedas = $derived(cerradura?.tipo === 'Ruedas' ? cerradura : undefined);
	const resumen = $derived(ruedas?.resumen);

	// Una caja que aún no se ha abierto no tiene resumen: se juega.
	$effect(() => {
		if (reciente || caja?.acceso === 'Abierta') return;
		void goto(caja ? rutaDeRueda(caja) : rutaDeParada(data.parada), { replace: true });
	});

	const cajas = $derived(vista?.cajas.filter((c) => c.parada === data.parada) ?? []);
	const siguiente = $derived(frases.laQueToca(cajas));
	/** La opcional, si se puede abrir y todavía no se ha abierto. */
	const blindada = $derived(
		cajas.find((c) => frases.esOpcional(c) && c.id !== caja?.id && ['AMedias', 'Disponible'].includes(c.acceso))
	);
	/** Con la última caja se termina la parada. Puede quedar alguna de las otras: al convalidarla se dejan para después. */
	const terminada = $derived(
		parada?.estado === 'terminada' && (caja?.clase === 'Distrito' || !siguiente)
	);
	const enElBanco = $derived(data.parada === 'banco');
	const titulo = $derived(enElBanco ? 'Fase terminada' : 'Caja abierta');
	const que = $derived(enElBanco ? 'fase' : 'caja');
	const esta = $derived(`Esta ${que}`);
	const seAbren = $derived(terminada && vista ? lasQueSeAbren(data.parada, vista) : []);
	/** Terminado el distrito, por dónde se sigue: lo que se acaba de abrir o, si no se abre nada, lo que haya abierto. */
	const otraParada = $derived.by(() => {
		if (!terminada || !vista) return undefined;
		const aqui = vista.paradas.findIndex((p) => p.parada === data.parada);
		return seAbren[0] ?? vista.paradas.slice(aqui + 1).find((p) => p.estado === 'abierta');
	});

	const costo = $derived(
		resumen && ruedas && vista
			? frases.loQueCosto(
					resumen,
					ruedas.llaves,
					(id) => juego.indice?.conceptos.find((c) => c.id === id)?.nombre,
					vista.hoy.dia
				)
			: undefined
	);

	let empezando = $state(false);
	let noSePuede = $state(false);
	async function otraVez() {
		if (!caja || empezando) return;
		empezando = true;
		noSePuede = false;
		try {
			await repetir(caja);
		} catch (e) {
			console.error(e);
			noSePuede = true;
		} finally {
			empezando = false;
		}
	}
	const repitiendo = $derived(!!caja && frases.seEstaRepitiendo(vista, caja));

	// Al salir, primero se ve lo que toque de la historia.
	let adonde = $state<string>();
	const escena = $derived(juego.escenaPendiente(data.parada));
	$effect(() => {
		if (adonde && !escena) void goto(adonde);
	});
</script>

<svelte:head>
	<title>{titulo}. {textos.frases(parada?.nombre, caja && textos.cualCaja(caja))} Revientacajas</title>
</svelte:head>

{#if caja && (reciente || caja.acceso === 'Abierta')}
	<header>
		<Placa {titulo} detalle="{parada?.nombre}. {textos.nombreDeCaja(caja)}" />
	</header>

	<main id="contenido">
		{#snippet deLaCaja()}
			<div class="columnas">
				<section aria-labelledby="titulo-botin">
					<div class="cabeza">
						<h2 id="titulo-botin">Lo que te llevas</h2>
						<!-- Ferro lo celebra una vez, al llegar. En una caja de otro día no hay nada que celebrar. -->
						{#if reciente || escrita}<div class="ferro"><FerroDeCasa celebra /></div>{/if}
					</div>
					{#if resumen && ruedas}
						<p class="cifra">
							<Icono nombre="moneda" /><span
								>Botín de la {que}: {textos.monedas(resumen.cobro.bolsa + resumen.cobro.prima)}
								{#if resumen.composicion}
									<span class="posibles">de {textos.numero(frases.botinPosible(resumen.composicion))} posibles</span>
								{/if}</span
							>
						</p>
						{#if resumen.composicion}
							<BarraDeBotin composicion={resumen.composicion} cobro={resumen.cobro} alarmas={ruedas.pilotos ?? 0} />
						{/if}
						{#if resumen.repetida}
							<p class="tenue">{enElBanco ? 'Fase' : 'Caja'} repetida: 25 % del botín, sin prima.</p>
						{/if}
						<p>
							Ruedas: {ruedas.alineadas} de {ruedas.ruedas.length}. A la primera: {resumen.a_la_primera}.
							{frases.comoFueron(resumen.ruedas).join(' ')}
						</p>
						{#if ruedas.marcha === 'baja'}
							<p class="tenue">
								Terminada con una marcha menos: las ruedas guiadas dieron la mitad de botín. Tus llaves se
								cuentan igual.
							</p>
						{/if}
					{:else if cerradura?.tipo === 'Taquilla'}
						<p class="cifra"><Icono nombre="moneda" />Ya tienes {textos.monedas(vista?.monedas ?? 0)}</p>
						<p>
							La combinación era
							<strong translate="no">{textos.combinacion(cerradura.combinacion ?? [])}</strong>. La has
							sacado en {textos.intentos(cerradura.intentos.length)}.
						</p>
					{:else if escrita}
						<p class="cifra">
							<Icono nombre="moneda" />Botín de la {que}: {textos.monedas(escrita.monedas)}
						</p>
						<p>La has escrito entera, y el taller la ha compilado y ha pasado todas sus pruebas.</p>
					{:else}
						<p>{esta} ya la habías {enElBanco ? 'terminado' : 'abierto'}. Puedes repetirla cuando quieras.</p>
						<p class="tenue">{frases.queDaRepetir(data.parada)}</p>
					{/if}
					<LoGanado oficio={resumen?.oficio} />
				</section>

				<LlavesTrabajadas llaves={resumen?.llaves ?? []} />
			</div>

			{#if costo}
				<div class="costo">
					<p>
						<strong>Lo que te costó:</strong>
						{#each costo.nombres as nombre, i (nombre)}{#if i > 0}{i === costo.nombres.length - 1 ? ' y ' : ', '}{/if}<Texto
								texto={nombre}
							/>{/each}. {costo.vuelve}
					</p>
					{#if !enElBanco && caja}<Bocadillo quien="Reme" texto={frases.loQueDiceReme(caja.id)} pequeno />{/if}
				</div>
			{/if}
			{#if resumen && ruedas && resumen.ruedas.length > 0}
				<RuedasDeLaCaja ruedas={resumen.ruedas} llaves={ruedas.llaves} {que} />
			{/if}
		{/snippet}

		{#if terminada && parada && caja.clase === 'Distrito' && !enElBanco}
			<DelDistrito
				{parada}
				{seAbren}
				pendientes={cajas.filter((c) => c.acceso !== 'Abierta' && !frases.esOpcional(c))}
				conInsignia={!reciente || !!resumen?.repetida}
			>
				{@render deLaCaja()}
			</DelDistrito>
		{:else}
			{@render deLaCaja()}
		{/if}

		{#if caja.reto_de_escribir && !caja.escrita && esEscritorio()}
			<p class="terminada">
				{esta} también se puede escribir entera, sin piezas.
				<a href={rutaParaEscribir(caja)}>Escribirla en el taller</a>
			</p>
		{/if}

		{#if terminada && enElBanco}
			<p class="terminada">
				<strong>El golpe del siglo está hecho.</strong> Has terminado las {cajas.length} fases, y con la última llega
				el rango más alto: <strong>{vista && textos.rango(vista.oficio.rango, vista.perfil.trato)}</strong>.
			</p>
			{#if juego.rangoNuevo === undefined}<Carne />{/if}
			{#if !esEscritorio()}
				<p>
					En la versión de escritorio, esta fase se escribe entera, y el taller la compila con tu Rust.
					<a href="/escritorio">Ver la versión de escritorio</a>
				</p>
			{/if}
		{:else if enElBanco && siguiente}
			<p class="terminada">Ahora viene la {textos.minuscula(textos.nombreDeCaja(siguiente))}.</p>
		{/if}
		{#if blindada}
			<p class="opcional">
				<Icono nombre="abierto" /><span>
					<strong>{frases.comoVaLaBlindada(blindada)}.</strong> «{blindada.nombre}» es opcional: aprieta lo que ya
					sabes, y es la que mejor paga.
					<a href={rutaDeRueda(blindada)}>{blindada.acceso === 'AMedias' ? 'Seguir con ella' : 'Abrirla'}</a>
				</span>
			</p>
		{/if}
		{#if terminada && !otraParada && vista?.paradas.some((p) => p.estado === 'sin_servicio')}
			<p>
				Aquí termina la primera noche. La Línea 1 sigue, pero el tranvía todavía no llega: llegará en una
				próxima versión.
			</p>
		{/if}

		<div class="botones">
			{#if terminada && enElBanco}
				<button class="boton boton--principal" onclick={() => (adonde = escena ? '/creditos' : '/')}>
					{escena ? 'Ver cómo acaba' : 'Volver a la portada'}
				</button>
			{:else if otraParada}
				<button class="boton boton--principal" onclick={() => (adonde = rutaDeParada(otraParada.parada))}>
					{frases.irA(otraParada, seAbren.includes(otraParada))}
				</button>
			{:else if siguiente}
				<button class="boton boton--principal" onclick={() => (adonde = rutaDeRueda(siguiente))}>
					{#if enElBanco}
						Seguir con la fase {siguiente.contador?.numero}
					{:else}
						{siguiente.clase === 'Distrito' ? 'Ir a la caja del distrito' : 'Siguiente caja'}
					{/if}
				</button>
			{/if}
			<button
				class={[
					'boton',
					siguiente || otraParada || (terminada && enElBanco) ? 'boton--secundario' : 'boton--principal'
				]}
				onclick={() => (adonde = '/plano')}
			>
				Volver al plano
			</button>
			{#if caja.acceso === 'Abierta'}
				<button
					class={['boton', reciente || escrita ? 'boton--texto' : 'boton--secundario']}
					aria-busy={empezando}
					onclick={() => void otraVez()}
				>
					{repitiendo ? 'Seguir repitiéndola' : `Repetir esta ${que}`}
				</button>
			{/if}
		</div>
		{#if noSePuede}
			<p role="alert">No se ha podido empezar. Comprueba la conexión y vuelve a intentarlo.</p>
		{/if}
	</main>
{/if}

{#if adonde}
	<Escenas
		parada={data.parada}
		alVer={({ cuando }) => {
			if (cuando.tipo === 'Epilogo') adonde = '/creditos';
		}}
	/>
{/if}

<style>
	header {
		padding: var(--esp-4) var(--esp-5) 0;
	}
	main {
		max-width: 72rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.columnas {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr));
		gap: var(--esp-6);
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	/* De pie al final del título, sin mover nada: lo que sobresale sube al margen de arriba. */
	.cabeza {
		position: relative;
		padding-right: 4.5rem;
	}
	.ferro {
		position: absolute;
		right: 0;
		bottom: 0;
		width: 4rem;
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	.cifra {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		color: var(--laton);
		font-family: var(--fuente-titulos);
		font-size: 1.375rem;
		font-weight: 600;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	.posibles {
		color: var(--texto-tenue);
		font-weight: 500;
	}
	.cifra > :global(svg) {
		flex: none;
	}
	.costo {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr));
		gap: var(--esp-3) var(--esp-6);
		align-items: center;
		margin-top: var(--esp-5);
	}
	.costo p {
		margin: 0;
	}
	.opcional {
		display: flex;
		gap: var(--esp-3);
		margin-top: var(--esp-5);
	}
	.opcional > :global(svg) {
		flex: none;
		color: var(--laton);
	}
	.terminada {
		margin-top: var(--esp-5);
		font-size: 1.25rem;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin-top: var(--esp-6);
	}
	@media (max-width: 599px) {
		header {
			padding: var(--esp-3) var(--esp-3) 0;
		}
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
