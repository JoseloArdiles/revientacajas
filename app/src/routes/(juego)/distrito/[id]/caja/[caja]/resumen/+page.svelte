<script lang="ts">
	// El resumen de la caja (P14, plan 4.8.1): qué se ha ganado y qué se ha aprendido. Es un sitio para parar
	// con calma: seguir y dejarlo pesan lo mismo, y no hay ninguna cuenta atrás.
	import { untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import { goto } from '$app/navigation';
	import Escenas from '#lib/escena/Escenas.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Placa from '#lib/interfaz/Placa.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { cajaDeLaRuta, rutaDeParada, rutaDeRueda } from '#lib/rutas.ts';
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
	const cerradura = $derived(reciente ? enJuego?.cerradura : undefined);
	const ruedas = $derived(cerradura?.tipo === 'Ruedas' ? cerradura : undefined);
	const resumen = $derived(ruedas?.resumen);

	// Una caja que aún no se ha abierto no tiene resumen: se juega.
	$effect(() => {
		if (reciente || caja?.acceso === 'Abierta') return;
		void goto(caja ? rutaDeRueda(caja) : rutaDeParada(data.parada), { replace: true });
	});

	// Las insignias se dan por vistas al enseñarlas aquí. Los nombres llegan con la colección, que se descarga
	// aparte; las que se ganan al cargarla se añaden a la lista.
	const nuevas = new SvelteSet<string>();
	$effect(() => {
		const llegan = vista?.insignias_nuevas ?? [];
		if (!juego.conColeccion || llegan.length === 0) return;
		untrack(() => {
			for (const id of llegan) nuevas.add(id);
			void juego.jugar({ tipo: 'VerInsignias' }).catch(console.error);
		});
	});
	const insignias = $derived.by(() => {
		if (nuevas.size === 0) return [];
		return juego.motor.estuche().filter((i) => nuevas.has(i.id));
	});

	const oficio = $derived(vista?.oficio);
	const trato = $derived(vista?.perfil.trato);

	/** «Vuelve mañana», «Vuelve en 3 días». */
	function vuelve(dia: number): string {
		const faltan = dia - (vista?.hoy.dia ?? dia);
		if (faltan <= 0) return 'Hoy mismo la puedes repasar.';
		return faltan === 1
			? 'Vuelve mañana, con otro código.'
			: `Vuelve en ${textos.cuantos(faltan, 'día', 'días')}, con otro código.`;
	}
	const llaves = $derived(
		(resumen?.llaves ?? []).map((ll) => ({
			...ll,
			nombre: juego.indice?.conceptos.find((c) => c.id === ll.concepto)?.nombre ?? ll.concepto,
			antesEra: textos.comoEstaLaLlave(ll.antes, ll.dientes_antes),
			ahoraEs: textos.comoEstaLaLlave(ll.ahora, ll.dientes)
		}))
	);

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

	<main>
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
				{:else}
					<p>Esta caja ya la habías abierto. Puedes repetirla cuando quieras.</p>
				{/if}
				{#if resumen && oficio}
					<p>
						Oficio: +{textos.numero(resumen.oficio)}. {textos.rango(oficio.rango, trato)}{#if oficio.hasta !== null}: faltan {textos.numero(oficio.hasta - oficio.puntos)} para
							{textos.rango(oficio.rango + 1, trato)}{/if}.
					</p>
				{/if}
				{#if juego.rangoNuevo !== undefined}
					<p class="nuevo">
						<Icono nombre="insignia" /><span
							><strong>Nuevo rango:</strong> {textos.rango(juego.rangoNuevo, trato)}</span
						>
					</p>
				{/if}
				{#each insignias as insignia (insignia.id)}
					<p class="nuevo">
						<Icono nombre="insignia" /><span>
							<strong>Insignia nueva:</strong>
							{insignia.texto?.nombre ?? 'Insignia secreta'}{#if insignia.texto?.descripcion}. <Texto
									texto={insignia.texto.descripcion}
								/>{/if}
						</span>
					</p>
				{/each}
			</section>

			{#if llaves.length > 0}
				<section aria-labelledby="titulo-llaves">
					<h2 id="titulo-llaves">Llaves que has trabajado</h2>
					<ul>
						{#each llaves as llave (llave.concepto)}
							<li>
								<Icono nombre="llave" />
								<span>
									<strong><Texto texto={llave.nombre} /></strong>
									<span class="estado">
										{textos.frases(
											llave.ahoraEs === llave.antesEra
												? `Sigue ${llave.ahoraEs}`
												: `Ahora ${llave.ahoraEs}. Antes, ${llave.antesEra}`,
											vuelve(llave.proximo_repaso)
										)}
									</span>
								</span>
							</li>
						{/each}
					</ul>
				</section>
			{/if}
		</div>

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
	.tenue,
	.estado {
		color: var(--texto-tenue);
	}
	.estado {
		display: block;
	}
	.nuevo {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow:
			inset 4px 0 0 var(--laton),
			var(--relieve-1);
	}
	:is(.nuevo, li) :global(svg) {
		flex: none;
		color: var(--laton);
	}
	ul {
		display: grid;
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		gap: var(--esp-3);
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
