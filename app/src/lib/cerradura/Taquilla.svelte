<script lang="ts">
	// La taquilla de la estación (canon c.2 y K103): la primera caja, sin Rust todavía. Es el juego de la
	// terminal: tres cifras distintas, seis intentos, y la cerradura contesta a cada uno.
	import { onDestroy, tick } from 'svelte';
	import { anunciador } from '#lib/director/anunciador.ts';
	import { Director } from '#lib/director/director.ts';
	import { momentoDe, puesta } from '#lib/director/puesta.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pausa from '#lib/interfaz/Pausa.svelte';
	import type { Accion, VistaCaja, VistaCerradura } from '#lib/nucleo/motor.ts';
	import * as textos from '#lib/textos.ts';
	import AlAbrirla from './AlAbrirla.svelte';
	import Combinacion from './Combinacion.svelte';
	import Respuestas from './Respuestas.svelte';
	import { esAtajo } from './teclas.ts';

	interface Props {
		caja: VistaCaja;
		taquilla: Extract<VistaCerradura, { tipo: 'Taquilla' }>;
		alAbrirse: () => void;
	}

	let { caja, taquilla, alAbrirse }: Props = $props();

	// svelte-ignore state_referenced_locally
	let cifras = $state<(number | undefined)[]>(Array.from({ length: taquilla.cifras }));
	let combinacion = $state<Combinacion>();
	let aviso = $state('');
	let ocupado = $state(false);
	let abriendo = $state(false);
	let enPausa = $state(false);
	let volver = $state<HTMLButtonElement>();

	const deLaCaja = sonido.deUnaCaja();
	const director = new Director({
		anunciador: anunciador(),
		sonido: deLaCaja,
		alPaso: ({ evento }) => {
			// Con la combinación buena se abre sola: no hay ninguna explicación que leer antes.
			if (evento.tipo === 'CajaAbierta') abriendo = true;
		},
		alAcabar: () => {
			if (abriendo && !fuera) alAbrirse();
		}
	});
	/** Se ha salido de la pantalla: cerrar el director acaba lo que quede, y ya no hay que ir a ningún sitio. */
	let fuera = false;
	onDestroy(() => {
		fuera = true;
		director.cerrar();
		deLaCaja.soltar();
	});
	if (juego.vista) director.cambiarDeSitio(momentoDe(juego.vista));

	const parada = $derived(juego.vista?.paradas.find((p) => p.parada === caja.parada)?.nombre ?? '');
	const enJuego = $derived(taquilla.situacion === 'EnJuego');
	const probadas = $derived(taquilla.intentos.length);
	const quedan = $derived(
		`${taquilla.quedan === 1 ? 'Queda' : 'Quedan'} ${textos.intentos(taquilla.quedan)}`
	);
	/** Lo que el Jefe explica en cada momento: primero cómo se gira, después cómo se lee la respuesta. */
	const jefe = $derived.by(() => {
		if (taquilla.situacion === 'Abierta') return 'Ahí la tienes. Escucha.';
		if (taquilla.situacion === 'Alarma') {
			return 'Te has quedado sin intentos. Aquí nadie lleva la cuenta: cierro, cambio las cifras y vuelves a empezar.';
		}
		if (probadas === 0) {
			return 'Tres ruedas y tres cifras distintas, del 0 al 9. Gira el dial hasta una cifra para cada rueda y prueba. La cerradura siempre contesta.';
		}
		if (probadas === 1) {
			return 'Una cifra en su sitio es una rueda alineada: no la toques. Si va en otra rueda, cámbiala de sitio. Si no está, olvídala.';
		}
		if (taquilla.quedan <= 2) {
			return 'Antes de girar, repasa todo lo que ya te ha contestado. Ahí está la combinación.';
		}
		return undefined;
	});

	function tecla(e: KeyboardEvent) {
		if (e.key !== 'Escape' || !esAtajo(e) || abriendo) return;
		e.preventDefault();
		enPausa = true;
	}

	async function hacer(accion: Accion) {
		const antes = juego.vista;
		if (ocupado || !antes) return;
		ocupado = true;
		aviso = '';
		try {
			const { eventos, vista: despues } = await juego.jugar(accion);
			const rechazada = eventos.find((e) => e.tipo === 'CombinacionRechazada');
			if (rechazada) aviso = rechazada.motivo;
			director.encolar(
				puesta({
					// El motivo ya se dice solo al aparecer junto a las ruedas.
					eventos: eventos.filter((e) => e !== rechazada),
					antes,
					despues,
					movimiento: ajustes.resuelto?.movimiento ?? 'completo',
					ajusteApertura: ajustes.valores.apertura,
					sonido: ajustes.sonido,
					insignias: () => juego.motor.estuche()
				})
			);
		} catch (e) {
			console.error(e);
			aviso = `No se ha podido probar. ${e instanceof Error ? e.message : String(e)}`;
		} finally {
			ocupado = false;
		}
	}

	async function probar() {
		if (!enJuego) return;
		const vacia = cifras.findIndex((c) => c === undefined);
		if (vacia !== -1) {
			aviso = `Falta la cifra de la rueda ${vacia + 1}.`;
			combinacion?.enfocar(vacia);
			return;
		}
		await hacer({ tipo: 'ProbarCombinacion', caja: caja.id, combinacion: cifras.join('') });
		await tick();
		if (abriendo) return;
		if (volver) volver.focus();
		else combinacion?.volver();
	}

	async function otraVez() {
		await hacer({ tipo: 'EmpezarCaja', parada: caja.parada, caja: caja.id });
		cifras = Array.from({ length: taquilla.cifras });
		await tick();
		combinacion?.enfocar(0);
	}
</script>

<svelte:window onkeydown={tecla} />

<svelte:head>
	<title>{textos.frases(parada, textos.cualCaja(caja))} Revientacajas</title>
</svelte:head>

<Barra titulo={parada} detalle={textos.nombreDeCaja(caja)} monedas={juego.vista?.monedas}>
	<button class="boton boton--secundario" onclick={() => (enPausa = true)}>
		<Icono nombre="pausa" />Pausa
	</button>
</Barra>

<main id="contenido">
	{#if probadas > 0}
		<AlAbrirla {abriendo} alSaltar={() => director.terminar()} />
	{/if}
	{#if !abriendo}
		<div class="marco">
			<div class="mesa">
				<section class="puerta" aria-labelledby="titulo-taquilla">
					<h2 id="titulo-taquilla">Juego clásico, todavía sin Rust</h2>
					<Combinacion
						bind:this={combinacion}
						bind:cifras
						{enJuego}
						alCambiar={() => (aviso = '')}
						alProbar={() => void probar()}
					/>

					<p class="aviso" role="alert">{aviso}</p>
					<div class="botones">
						{#if enJuego}
							<button
								class="boton boton--principal"
								aria-disabled={ocupado}
								onclick={() => void probar()}
							>
								Probar combinación
							</button>
						{:else if taquilla.situacion === 'Alarma'}
							<button
								bind:this={volver}
								class="boton boton--principal"
								onclick={() => void otraVez()}
							>
								Volver a empezar
							</button>
						{/if}
					</div>
				</section>

				<section class="respuestas" aria-labelledby="titulo-respuestas">
					{#if jefe}<Bocadillo quien="Jefe" texto={jefe} />{/if}
					{#if taquilla.situacion === 'Alarma' && taquilla.combinacion}
						<p>
							La combinación era
							<strong class="era">{textos.combinacion(taquilla.combinacion)}</strong>.
						</p>
					{/if}
					<h2 id="titulo-respuestas">Lo que contesta la cerradura</h2>
					{#if probadas === 0}
						<p class="tenue">Aquí queda apuntado cada intento, con lo que dice de cada cifra.</p>
					{:else}
						<Respuestas intentos={taquilla.intentos} />
					{/if}
					{#if enJuego}<p class="quedan">{quedan}.</p>{/if}
				</section>
			</div>
		</div>
	{/if}
</main>

<Pausa bind:abierta={enPausa} donde={`${textos.nombreDeCaja(caja)}.`} titulo={parada} />

<style>
	main {
		max-width: 72rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.marco {
		container-type: inline-size;
	}
	.mesa {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-6);
		align-items: start;
	}
	@container (min-width: 48rem) {
		.mesa {
			grid-template-columns: minmax(0, 24rem) minmax(0, 1fr);
		}
	}
	.puerta {
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--puerta), var(--relieve-1);
	}
	h2 {
		margin: 0;
		font-size: 1.25rem;
	}
	.aviso {
		margin: var(--esp-3) 0 0;
		color: var(--error);
		font-weight: 600;
		text-align: center;
	}
	.aviso:empty {
		margin: 0;
	}
	.botones {
		display: flex;
		justify-content: center;
		margin-top: var(--esp-4);
	}
	.respuestas {
		display: grid;
		gap: var(--esp-4);
	}
	.respuestas p {
		margin: 0;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	.era {
		font-family: var(--fuente-codigo);
		font-size: 1.25rem;
	}
	.quedan {
		font-weight: 600;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		.puerta {
			padding: var(--esp-4);
		}
	}
</style>
