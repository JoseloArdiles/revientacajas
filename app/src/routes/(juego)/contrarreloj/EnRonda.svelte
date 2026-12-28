<script lang="ts">
	// Una ronda del sereno en marcha (P08.17, plan 4.6.5): diez ruedas de elegir y un farol que se va apagando. Es la mesa
	// de la cerradura sin nada de lo que aquí no hay: ni pistas, ni alarmas, ni bolsa, ni Cuaderno.
	//
	// El tiempo no aprieta. Se avisa una vez, a los 10 segundos, y con el farol apagado se puede responder igual: esa rueda
	// ya no cuenta, pero se aprende lo mismo. Parar es gratis, y mientras está parado el código no se ve.
	import { onDestroy, onMount, tick, untrack } from 'svelte';
	import { ControlDeCerradura } from '#lib/cerradura/cerradura.svelte.ts';
	import { ponEnsayo } from '#lib/cerradura/ensayo.ts';
	import Mesa from '#lib/cerradura/Mesa.svelte';
	import { relato, type Relato } from '#lib/cerradura/relato.ts';
	import Resultado from '#lib/cerradura/Resultado.svelte';
	import Ruedas from '#lib/cerradura/Ruedas.svelte';
	import { atajoDe, esAtajo, teclaDe } from '#lib/cerradura/teclas.ts';
	import type { Borrador, VerLamina } from '#lib/cerradura/tipos.ts';
	import { anunciador } from '#lib/director/anunciador.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { leido } from '#lib/estado/lecturas.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { paneles } from '#lib/interfaz/paneles.svelte.ts';
	import Pausa from '#lib/interfaz/Pausa.svelte';
	import { NOMBRES } from '#lib/ronda/rondas.ts';
	import * as textos from '#lib/textos.ts';
	import { conQueTiempo, duracion, laMarca, marcaCon, porCuanto, type Final } from './farol.ts';
	import Farol from './Farol.svelte';
	import { AVISA_A_LOS, LuzDelFarol } from './luz.svelte.ts';

	/** Se ha terminado, y se ha pedido ver el resumen. */
	let { alTerminar }: { alTerminar: (final: Final) => void } = $props();

	const TITULO = NOMBRES.Contrarreloj;
	const FLOJEA = `Quedan ${duracion(AVISA_A_LOS)}.`;
	const APAGADO = 'El farol se ha apagado. Esta rueda ya no cuenta, pero puedes responder igual.';
	const SIN_EMPEZAR: Borrador = { falta: '', empezada: false };

	const control = new ControlDeCerradura({
		alAbrirse: () => alTerminar({ tiempo, deAntes, tardado_ms: seguida ? undefined : tardado_ms }),
		alCambiarDeRueda: () => {
			anunciador().decir(`Tienes ${duracion(control.foto.tiempo_ms ?? 0)}.`);
			void tick().then(() => mesa?.enfocarEnunciado());
		}
	});
	const luz = new LuzDelFarol({
		alFlojear: () => {
			anunciador().decir(FLOJEA);
			// Un interruptor de la luz, y no una campana: es un aviso, no una alarma.
			sonido.tocar('modo_luz', 1);
		},
		alApagarse: () => anunciador().decir(APAGADO)
	});
	onDestroy(() => {
		luz.parar();
		control.cerrar();
	});

	let mesa = $state<Mesa>();
	let borrador = $state.raw<Borrador>(SIN_EMPEZAR);
	let aviso = $state('');
	let enPausa = $state(false);

	const foto = $derived(control.foto);
	ponEnsayo(() => !!foto.reto?.ensayo);
	const golpe = $derived(control.golpe);
	const contestando = $derived(control.fase === 'pregunta');
	const donde = $derived(foto.rueda ? textos.rueda(foto.rueda, foto.ruedas.length) : '');
	/** En pausa, o con la hoja de atajos o los avisos delante, el farol espera y el código se tapa. */
	const parado = $derived(enPausa || paneles.abierto !== undefined);

	const enJuego = untrack(() => control.foto);
	/** Con qué tiempo va esta ronda, y la marca que hay que mejorar. */
	const tiempo = conQueTiempo(enJuego.reto?.cuerpo.tipo ?? 'OpcionMultiple', enJuego.tiempo_ms ?? 0);
	const deAntes = marcaCon(tiempo, juego.vista?.hoy.contrarreloj?.marcas ?? []);
	/** Se dejó a medias y se sigue ahora. */
	const seguida = (enJuego.rueda ?? 1) > 1;
	let tardado_ms = 0;

	// Con cada rueda se empieza en limpio y con el farol lleno.
	$effect.pre(() => {
		void control.vez;
		borrador = SIN_EMPEZAR;
		aviso = '';
		untrack(() => luz.llenar(foto.tiempo_ms ?? 0));
	});
	$effect(() => {
		control.pausar(parado);
		const corre = contestando && !parado;
		untrack(() => (corre ? luz.seguir() : luz.parar()));
	});

	onMount(() => {
		const como = seguida ? 'Sigue la ronda que dejaste a medias' : 'Empieza la ronda';
		anunciador().decir(textos.frases(como, donde, `Tienes ${duracion(luz.dura_ms)}`));
		mesa?.enfocarEnunciado();
	});

	/** Con la pestaña tapada no se está jugando: la ronda espera. */
	function alIrse() {
		if (document.visibilityState === 'hidden' && contestando) enPausa = true;
	}

	async function probar() {
		if (!contestando || control.ocupado) return;
		if (!borrador.respuesta) {
			aviso = `${borrador.falta} antes de probar. Si no la sabes, pulsa «No lo sé todavía».`;
			await mesa?.enfocarLoQueFalta();
			return;
		}
		aviso = '';
		const gastado = Math.min(luz.gastado_ms, luz.dura_ms);
		await control.probar(borrador.respuesta, null);
		if (!control.error) tardado_ms += gastado;
	}

	function noLoSe() {
		if (control.ocupado) return;
		aviso = '';
		void control.noLoSe();
	}

	function tecla(e: KeyboardEvent) {
		if (e.key === 'Enter' && (e.ctrlKey || e.metaKey) && contestando && !parado) {
			e.preventDefault();
			void probar();
			return;
		}
		if (e.repeat) return;
		const fija = esAtajo(e) ? e.key : undefined;
		if (fija === 'Escape') enPausa = true;
		else if (!contestando) return;
		// En un botón o un enlace, Intro es pulsarlo.
		else if (fija === 'Enter' && !(e.target as Element).closest('button, a, summary')) void probar();
		else if (atajoDe(e) === 'noLoSe') noLoSe();
		else return;
		e.preventDefault();
	}

	// --- Lo que ha salido -----------------------------------------------------------------------------

	const acertada = $derived(golpe?.explicacion.veredicto.startsWith('Abierta') ?? false);
	const alineada = $derived(golpe?.eventos.some((e) => e.tipo === 'RuedaAlineada') ?? false);
	const relatado = $derived.by((): Relato | undefined => {
		if (!golpe) return undefined;
		const como = relato({ ...golpe, quienVende: '' });
		if (!acertada || alineada) return como;
		return {
			...como,
			titulo: 'Bien, pero fuera de tiempo',
			frases: ['El farol ya se había apagado: esta rueda no cuenta en la ronda.', ...como.frases]
		};
	});
	/** Al lado del farol, cómo ha acabado la rueda. */
	const comoAcabo = $derived(
		luz.como === 'apagado' ? 'El farol se apagó antes.' : `Te han sobrado ${duracion(luz.quedan * 1000)}.`
	);

	$effect(() => {
		// La ficha del Escribano que se ha visto cuenta para el Cuaderno, como en cualquier caja.
		const reto = foto.reto?.id;
		if (reto && golpe?.explicacion.dictamen?.tipo === 'NoCompila') leido({ tipo: 'Ficha', reto });
	});
</script>

<svelte:window onkeydown={tecla} />
<svelte:document onvisibilitychange={alIrse} />
<svelte:head><title>{textos.frases(TITULO, donde)} Revientacajas</title></svelte:head>

<a
	class="saltar"
	href="#titulo-reto"
	onclick={(e) => {
		e.preventDefault();
		document.getElementById('titulo-reto')?.focus();
	}}>Saltar a tu respuesta</a
>
<Barra titulo={TITULO} detalle={donde}>
	<button class="boton boton--secundario" onclick={() => (enPausa = true)}><Icono nombre="pausa" />Pausar</button>
</Barra>

<main id="contenido">
	<section class="sereno" aria-label="El farol del sereno" data-testid="farol">
		<Farol quedan={luz.quedan} dura={luz.dura_ms / 1000} />
		<div>
			<p><strong>Esta rueda: {duracion(luz.dura_ms)}.</strong></p>
			<p class="tenue">
				Tiempo {porCuanto(tiempo)}. {deAntes ? `Tu marca: ${laMarca(deAntes)}.` : 'Aún sin marca.'}
			</p>
			{#if contestando}
				<!-- Un `timer` no se lee solo: está para quien quiera ir a mirarlo. Se redondea hacia arriba, de cinco en cinco. -->
				<p class="solo-lector" role="timer">
					{luz.quedan > 0 ? `Quedan ${duracion(Math.ceil(luz.quedan / 5) * 5000)}, más o menos.` : 'El farol está apagado.'}
				</p>
			{:else}
				<p>{comoAcabo}</p>
			{/if}
		</div>
	</section>

	{#if foto.reto}
		<div class={{ tapada: parado && contestando }} data-testid="mesa">
			{#key control.vez}
				<Mesa
					bind:this={mesa}
					bind:borrador
					reto={foto.reto}
					resuelto={golpe && { respuesta: golpe.respuesta, explicacion: golpe.explicacion }}
					resultado={golpe ? lado : undefined}
				>
					{#snippet mecanismo()}<Ruedas ruedas={control.visto.ruedas} />{/snippet}

					{#snippet acciones()}
						{#if contestando}
							<p class="falta" role="alert">{aviso}</p>
							<div class="pie">
								<!-- Lo dice el anunciador: aquí solo se ve. -->
								<p class={['queda', luz.como]}>
									{luz.como === 'apagado'
										? APAGADO
										: luz.como === 'flojea'
											? FLOJEA
											: 'Con calma: el farol avisa cuando quedan 10 segundos.'}
								</p>
								<div class="botones">
									<button
										class="boton boton--principal"
										aria-disabled={control.ocupado}
										onclick={() => void probar()}
									>
										Probar combinación
									</button>
									<button class="boton boton--secundario" aria-keyshortcuts={teclaDe('noLoSe')} onclick={noLoSe}>
										No lo sé todavía
									</button>
								</div>
							</div>
						{/if}
						{#if control.error}
							<div class="problema" role="alert">
								<p><strong>No se ha podido comprobar tu combinación.</strong> {control.error}</p>
								<p>Sigue elegida: vuelve a intentarlo.</p>
							</div>
						{/if}
					{/snippet}
				</Mesa>
			{/key}
		</div>
	{/if}
</main>

{#snippet lado(verLamina: VerLamina)}
	{#if golpe && relatado && foto.reto}
		<Resultado
			reto={foto.reto}
			explicacion={golpe.explicacion}
			respuesta={golpe.respuesta}
			relato={relatado}
			eventos={golpe.eventos}
			motor={juego.motor}
			{verLamina}
		>
			{#if control.lista}
				<button class="boton boton--principal" onclick={() => control.terminar()}>Ver el resumen</button>
			{:else}
				<button
					class={['boton', relatado.tono !== 'bien' && golpe.explicacion.guion ? 'boton--secundario' : 'boton--principal']}
					onclick={() => void control.siguiente()}
				>
					Siguiente rueda
				</button>
			{/if}
		</Resultado>
	{/if}
{/snippet}

<Pausa
	bind:abierta={enPausa}
	titulo={TITULO}
	donde={textos.frases(donde, contestando ? 'El farol espera y el código está tapado' : null)}
	seguir="Seguir la ronda"
	avisoSinProbar={contestando && borrador.empezada}
/>

<style>
	main {
		max-width: 96rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	p {
		margin: 0;
	}
	.sereno {
		display: flex;
		align-items: center;
		gap: var(--esp-4);
		width: fit-content;
		max-width: 100%;
		margin-bottom: var(--esp-5);
		padding: var(--esp-3) var(--esp-5) var(--esp-3) var(--esp-4);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.sereno > div {
		display: grid;
		gap: var(--esp-1);
		min-width: 0;
	}
	.tenue {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	/* No se quita de la página: así, al seguir, el foco vuelve a donde estaba. La pausa ya la deja sin tocar ni leer. */
	.tapada {
		opacity: 0;
	}
	.falta {
		margin: var(--esp-3) 0 0;
		color: var(--error);
		font-weight: 600;
	}
	.falta:empty {
		margin: 0;
	}
	.pie {
		display: grid;
		gap: var(--esp-3);
		margin-top: var(--esp-4);
	}
	/* El sitio del aviso está guardado: al cambiar de texto, los botones no se mueven bajo el dedo. */
	.queda {
		display: flex;
		align-items: end;
		min-height: 3em;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.flojea,
	.apagado {
		color: var(--texto);
		font-weight: 600;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
	.problema {
		margin-top: var(--esp-4);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--error-fondo);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		/* En el móvil, los botones y el aviso quedan siempre a la vista, como en las demás cajas. */
		.pie {
			position: sticky;
			z-index: 10;
			bottom: 0;
			gap: var(--esp-2);
			margin-inline: calc(var(--esp-3) * -1);
			padding: var(--esp-2) var(--esp-3)
				calc(max(var(--esp-3), var(--banda-sonido, 0px)) + env(safe-area-inset-bottom));
			background: var(--esmalte);
			box-shadow: 0 -8px 16px -8px var(--sombra-caida);
		}
		.queda {
			min-height: 1.5em;
		}
		.botones .boton {
			flex: 1 1 40%;
			padding-inline: var(--esp-3);
		}
	}
</style>
