<script lang="ts">
	// La taquilla de la estación (canon c.2 y K103): la primera caja, sin Rust todavía. Es el juego de la
	// terminal: tres cifras distintas, seis intentos, y la cerradura contesta a cada uno.
	//
	// Cada rueda es un control de los que suben y bajan (`spinbutton`): se juega entera con el teclado, tocando
	// el dial o con los botones de cada rueda.
	import { onDestroy, tick } from 'svelte';
	import { anunciador } from '#lib/director/anunciador.ts';
	import { Director } from '#lib/director/director.ts';
	import { momentoDe, puesta } from '#lib/director/puesta.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { sonido } from '#lib/estado/sonido.svelte.ts';
	import { consejo } from '#lib/ferro/consejos.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Bocadillo from '#lib/interfaz/Bocadillo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pausa from '#lib/interfaz/Pausa.svelte';
	import type { Accion, Pista, VistaCaja, VistaCerradura } from '#lib/nucleo/motor.ts';
	import * as textos from '#lib/textos.ts';
	import AlAbrirla from './AlAbrirla.svelte';
	import Dial from './Dial.svelte';
	import { esAtajo } from './teclas.ts';

	interface Props {
		caja: VistaCaja;
		taquilla: Extract<VistaCerradura, { tipo: 'Taquilla' }>;
		alAbrirse: () => void;
	}

	let { caja, taquilla, alAbrirse }: Props = $props();

	/** Lo que quiere decir cada marca. El signo es el de la terminal, y nunca va solo. */
	const MARCAS: Record<Pista, { signo: string; texto: string }> = {
		EnSuSitio: { signo: '#', texto: 'en su sitio' },
		EnOtroSitio: { signo: '~', texto: 'en otra rueda' },
		NoEsta: { signo: '·', texto: 'no está' }
	};

	// svelte-ignore state_referenced_locally
	let cifras = $state<(number | undefined)[]>(Array.from({ length: taquilla.cifras }));
	let activa = $state(0);
	let aviso = $state('');
	let ocupado = $state(false);
	let abriendo = $state(false);
	let enPausa = $state(false);
	const ruedas: HTMLElement[] = $state([]);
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

	function poner(rueda: number, cifra: number) {
		cifras[rueda] = (cifra + 10) % 10;
		sonido.tocar('dial_trinquete');
		aviso = '';
	}

	function girar(rueda: number, cuanto: 1 | -1) {
		const ahora = cifras[rueda];
		// La primera vez, subir empieza por el 0 y bajar, por el 9.
		poner(rueda, ahora === undefined ? (cuanto === 1 ? 0 : 9) : ahora + cuanto);
		activa = rueda;
	}

	function enfocar(rueda: number) {
		activa = Math.max(0, Math.min(taquilla.cifras - 1, rueda));
		ruedas[activa]?.focus();
	}

	/** Pulsar una cifra del dial la pone en la rueda en la que se está, y pasa a la siguiente vacía. */
	function delDial(cifra: number) {
		poner(activa, cifra);
		const vacia = cifras.findIndex((c) => c === undefined);
		if (vacia !== -1) activa = vacia;
	}

	function teclaEnRueda(e: KeyboardEvent, rueda: number) {
		if (e.ctrlKey || e.altKey || e.metaKey) return;
		if (/^\d$/.test(e.key)) {
			poner(rueda, Number(e.key));
			enfocar(rueda + 1);
		} else if (e.key === 'ArrowUp') girar(rueda, 1);
		else if (e.key === 'ArrowDown') girar(rueda, -1);
		else if (e.key === 'ArrowLeft') enfocar(rueda - 1);
		else if (e.key === 'ArrowRight') enfocar(rueda + 1);
		else if (e.key === 'Home') poner(rueda, 0);
		else if (e.key === 'End') poner(rueda, 9);
		else if (e.key === 'Backspace' || e.key === 'Delete') cifras[rueda] = undefined;
		else if (e.key === 'Enter') void probar();
		else return;
		e.preventDefault();
	}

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
			enfocar(vacia);
			return;
		}
		await hacer({ tipo: 'ProbarCombinacion', caja: caja.id, combinacion: cifras.join('') });
		await tick();
		if (!abriendo) (volver ?? ruedas[activa])?.focus();
	}

	async function otraVez() {
		await hacer({ tipo: 'EmpezarCaja', parada: caja.parada, caja: caja.id });
		cifras = Array.from({ length: taquilla.cifras });
		await tick();
		enfocar(0);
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
					<div class="dial" {@attach consejo('dial')}>
						<Dial
							dial={{ posiciones: 10, cifras: true, elegida: cifras[activa] }}
							alElegir={enJuego ? delDial : undefined}
						/>
					</div>

					<div class="ruedas" role="group" aria-label="La combinación">
						{#each cifras as cifra, i (i)}
							{@const nombre = `Rueda ${i + 1}`}
							<div class={['rueda', i === activa && enJuego && 'activa']}>
								<button
									tabindex="-1"
									aria-label="Subir la {nombre.toLowerCase()}"
									disabled={!enJuego}
									onclick={() => girar(i, 1)}><Icono nombre="subir" /></button
								>
								<div
									bind:this={ruedas[i]}
									class="cifra"
									role="spinbutton"
									tabindex={enJuego ? 0 : -1}
									aria-label="{nombre} de {taquilla.cifras}"
									aria-valuemin={0}
									aria-valuemax={9}
									aria-valuenow={cifra}
									aria-valuetext={cifra === undefined ? 'sin girar' : String(cifra)}
									aria-disabled={!enJuego}
									onfocus={() => (activa = i)}
									onkeydown={(e) => enJuego && teclaEnRueda(e, i)}
								>
									{cifra ?? '–'}
								</div>
								<button
									tabindex="-1"
									aria-label="Bajar la {nombre.toLowerCase()}"
									disabled={!enJuego}
									onclick={() => girar(i, -1)}><Icono nombre="bajar" /></button
								>
							</div>
						{/each}
					</div>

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
						<ol>
							{#each taquilla.intentos as intento, i (i)}
								<li>
									{#each intento.cifras as cifra, k (k)}
										{@const pista = intento.pistas[k] ?? 'NoEsta'}
										<span class="respuesta {pista}">
											<strong>{cifra}</strong>
											<span class="signo" aria-hidden="true">{MARCAS[pista].signo}</span>
											<span class="que">{MARCAS[pista].texto}</span>
										</span>
									{/each}
								</li>
							{/each}
						</ol>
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
	.dial {
		width: min(100%, 17rem);
		margin: var(--esp-4) auto;
	}
	.ruedas {
		display: flex;
		justify-content: center;
		gap: var(--esp-3);
	}
	.rueda {
		display: grid;
		gap: var(--esp-1);
		justify-items: center;
	}
	.rueda button {
		display: grid;
		place-items: center;
		width: 4rem;
		min-height: var(--zona-pulsable);
		padding: 0;
		border: 0;
		border-radius: var(--radio-boton);
		background: none;
		color: var(--texto);
		cursor: pointer;
	}
	.rueda button:hover:enabled {
		background: var(--esmalte);
	}
	.rueda button:disabled {
		cursor: default;
		opacity: 0.4;
	}
	.cifra {
		display: grid;
		place-items: center;
		width: 4rem;
		height: 4.5rem;
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-family: var(--fuente-codigo);
		font-size: 2.25rem;
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}
	.activa .cifra {
		box-shadow:
			var(--grabado),
			inset 0 0 0 2px var(--laton);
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
	ol {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
		counter-reset: intento;
	}
	li {
		display: grid;
		grid-template-columns: 1.5rem repeat(3, minmax(0, 1fr));
		gap: var(--esp-2);
		align-items: center;
		max-width: none;
		counter-increment: intento;
	}
	li::before {
		content: counter(intento);
		color: var(--texto-tenue);
		text-align: right;
	}
	.respuesta {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0 var(--esp-2);
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: inset 0 -3px 0 var(--color);
		line-height: 1.3;
		--color: var(--borde);
	}
	.respuesta strong,
	.signo {
		font-family: var(--fuente-codigo);
		font-size: 1.375rem;
	}
	.signo {
		color: var(--color);
		font-weight: 700;
	}
	.que {
		font-size: 1rem;
	}
	.EnSuSitio {
		--color: var(--exito);
	}
	.EnOtroSitio {
		--color: var(--laton);
	}
	.NoEsta {
		color: var(--texto-tenue);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		.puerta {
			padding: var(--esp-4);
		}
		.dial {
			width: min(100%, 14rem);
		}
	}
</style>
