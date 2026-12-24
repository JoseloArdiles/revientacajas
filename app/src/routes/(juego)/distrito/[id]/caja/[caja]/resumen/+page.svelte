<script lang="ts">
	// El resumen de la caja (P14, plan 4.8.1): qué se ha ganado y qué se ha aprendido. Es un sitio para parar
	// con calma: seguir y dejarlo pesan lo mismo, y no hay ninguna cuenta atrás.
	import { goto } from '$app/navigation';
	import Escenas from '#lib/escena/Escenas.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import LlavesTrabajadas from '#lib/resumen/LlavesTrabajadas.svelte';
	import LoGanado from '#lib/resumen/LoGanado.svelte';
	import { cajaDeLaRuta, rutaDeParada, rutaDeRueda, rutaParaEscribir } from '#lib/rutas.ts';
	import { taller } from '#lib/taller/estado.svelte.ts';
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

	const siguiente = $derived(
		vista?.cajas.find(
			(c) => c.parada === data.parada && ['AMedias', 'Disponible'].includes(c.acceso)
		)
	);
	const terminada = $derived(parada?.estado === 'terminada' && !siguiente);
	/** Terminado el distrito, la parada que se acaba de abrir. */
	const otraParada = $derived.by(() => {
		if (!terminada || !vista) return undefined;
		const aqui = vista.paradas.findIndex((p) => p.parada === data.parada);
		return vista.paradas.slice(aqui + 1).find((p) => p.estado === 'abierta');
	});

	// Al salir, primero se ve lo que toque de la historia.
	let adonde = $state<string>();
	const escena = $derived(juego.escenaPendiente(data.parada));
	$effect(() => {
		if (adonde && !escena) void goto(adonde);
	});
</script>

<svelte:head>
	<title>Caja abierta. {textos.frases(parada?.nombre, caja && textos.cualCaja(caja))} Revientacajas</title>
</svelte:head>

{#if caja && (reciente || caja.acceso === 'Abierta')}
	<header>
		<Placa titulo="Caja abierta" detalle="{parada?.nombre}. {textos.nombreDeCaja(caja)}" />
	</header>

	<main id="contenido">
		<div class="columnas">
			<section aria-labelledby="titulo-botin">
				<h2 id="titulo-botin">Lo que te llevas</h2>
				{#if resumen && ruedas}
					<p class="cifra">
						<Icono nombre="moneda" />Botín de la caja: {textos.monedas(
							resumen.cobro.bolsa + resumen.cobro.prima
						)}
					</p>
					{#if resumen.cobro.prima > 0}
						<p class="tenue">
							{textos.numero(resumen.cobro.bolsa)} de las ruedas y {textos.numero(resumen.cobro.prima)}
							de prima por hacer poco ruido.
						</p>
					{/if}
					<p>
						Ruedas: {ruedas.alineadas} de {ruedas.ruedas.length}. A la primera: {resumen.a_la_primera}.
						{#if resumen.con_pistas > 0}Con pista: {resumen.con_pistas}.{/if}
					</p>
					{#if ruedas.marcha === 'baja'}
						<p class="tenue">Terminada con una marcha menos. Tus llaves se cuentan igual.</p>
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
						<Icono nombre="moneda" />Botín de la caja: {textos.monedas(escrita.monedas)}
					</p>
					<p>La has escrito entera, y el taller la ha compilado y ha pasado todas sus pruebas.</p>
				{:else}
					<p>Esta caja ya la habías abierto. Puedes repetirla cuando quieras.</p>
				{/if}
				<LoGanado oficio={resumen?.oficio} />
			</section>

			<LlavesTrabajadas llaves={resumen?.llaves ?? []} />
		</div>

		{#if caja.reto_de_escribir && !escrita && esEscritorio()}
			<p class="terminada">
				Esta caja también se puede escribir entera, sin piezas.
				<a href={rutaParaEscribir(caja)}>Escribirla en el taller</a>
			</p>
		{/if}

		{#if terminada}
			<p class="terminada">
				<strong>{parada?.nombre}: parada terminada.</strong>
				{#if otraParada}
					Se abre {otraParada.nombre}.
				{:else}
					Aquí termina la primera noche. La Línea 1 sigue, pero el tranvía todavía no llega: llegará en
					una próxima versión.
				{/if}
			</p>
		{/if}

		<div class="botones">
			{#if siguiente}
				<button class="boton boton--principal" onclick={() => (adonde = rutaDeRueda(siguiente))}>
					{siguiente.clase === 'Distrito' ? 'Ir a la caja del distrito' : 'Siguiente caja'}
				</button>
			{:else if otraParada}
				<button class="boton boton--principal" onclick={() => (adonde = rutaDeParada(otraParada.parada))}>
					Empezar {otraParada.nombre}
				</button>
			{/if}
			<button
				class={['boton', siguiente || otraParada ? 'boton--secundario' : 'boton--principal']}
				onclick={() => (adonde = '/plano')}
			>
				Volver al plano
			</button>
		</div>
	</main>
{/if}

{#if adonde}<Escenas parada={data.parada} />{/if}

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
