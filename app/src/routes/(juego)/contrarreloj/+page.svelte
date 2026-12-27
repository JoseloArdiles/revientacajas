<script lang="ts">
	// La ronda del sereno (P08.17): un contrarreloj para quien ya domina y disfruta con un poco de tensión. Viene apagado: se
	// enciende en Ajustes, y hasta entonces no sale en ningún menú.
	//
	// Antes de cada ronda se dice cómo va y cuánto dura: el tiempo no empieza hasta que se pulsa el botón.
	import { tick } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import ResumenDeRonda, { type Hecha } from '#lib/ronda/ResumenDeRonda.svelte';
	import { NOMBRES } from '#lib/ronda/rondas.ts';
	import { llaves } from '#lib/textos.ts';
	import EnRonda from './EnRonda.svelte';
	import { comparar, deCuantoACuanto, enOrden, laMarca, marcaCon, porCuanto, RUEDAS, type Final } from './farol.ts';
	import Farol from './Farol.svelte';

	const ASUNTO = { tipo: 'Contrarreloj' } as const;

	const vista = $derived(juego.vista);
	/** `null`: está apagada en los ajustes. */
	const estado = $derived(vista?.hoy.contrarreloj);
	const faltan = $derived(estado?.llaves_que_faltan ?? 0);
	const marcas = $derived(enOrden(estado?.marcas ?? []));
	const tiempo = $derived(vista?.ajustes.contrarreloj_tiempo ?? 'vez_y_media');
	/** La rueda por la que va, si es lo último que se estaba jugando. */
	const aMedias = $derived.by(() => {
		const enJuego = vista?.en_juego;
		const suya = enJuego?.ronda?.tipo === 'Contrarreloj' && !enJuego.abierta;
		return suya && enJuego.cerradura.tipo === 'Ruedas' ? enJuego.cerradura.rueda : null;
	});

	let enMarcha = $state(false);
	let empezando = $state(false);
	let error = $state('');
	let hecha = $state.raw<Hecha>();
	let final = $state.raw<Final>();

	async function empezar() {
		if (empezando) return;
		empezando = true;
		error = '';
		try {
			await juego.jugar({ tipo: 'EmpezarRonda', asunto: ASUNTO });
			hecha = undefined;
			enMarcha = true;
		} catch (e) {
			console.error(e);
			error = e instanceof Error ? e.message : String(e);
		}
		empezando = false;
	}

	async function terminar(como: Final) {
		const cerradura = juego.vista?.en_juego?.cerradura;
		if (cerradura?.tipo !== 'Ruedas' || !cerradura.resumen) return;
		final = como;
		hecha = { resumen: cerradura.resumen, total: cerradura.ruedas.length };
		enMarcha = false;
		// El botón que se ha pulsado ya no está: se sigue por el título del resumen.
		await tick();
		document.querySelector('h1')?.focus();
	}
</script>

<svelte:head>
	{#if !enMarcha}<title>{NOMBRES.Contrarreloj}. Revientacajas</title>{/if}
</svelte:head>

{#if enMarcha}
	<EnRonda alTerminar={(como) => void terminar(como)} />
{:else if hecha}
	<ResumenDeRonda asunto={ASUNTO} {hecha} {cuentas} />
{:else}
	<Barra titulo={NOMBRES.Contrarreloj}>
		<a class="boton boton--secundario" href="/trastienda"><Icono nombre="atras" />Volver a la trastienda</a>
	</Barra>
	<main id="contenido">
		{#if !estado}
			<p>
				La ronda del sereno está apagada. Es un modo opcional: {RUEDAS} ruedas a la luz de un farol que se va apagando. Se
				enciende en los ajustes de «Juego».
			</p>
			<p><a class="boton boton--principal" href="/ajustes/juego">Ir a los ajustes de juego</a></p>
		{:else if faltan > 0}
			<p>La ronda usa llaves pulidas. Te {faltan === 1 ? 'falta' : 'faltan'} {faltan}.</p>
			<p>
				Una llave se pule acertándola en días distintos y con más de una clase de pregunta: con jugar y repasar, llega
				sola.
			</p>
			<p><a class="boton boton--principal" href="/llavero"><Icono nombre="llavero" />Ver el llavero</a></p>
		{:else}
			<div class="portal">
				<Farol quedan={1} dura={1} />
				<div>
					<p class="entrada">
						El sereno sale a hacer su ronda, y tú con él: {RUEDAS} ruedas de elegir, de llaves que ya has pulido. Para cada
						una tienes lo que dure la luz del farol.
					</p>
					<ul>
						<li>
							Con el tiempo {porCuanto(tiempo)}, cada rueda dura {deCuantoACuanto(tiempo)}, según de qué sea.
							<a href="/ajustes/juego">Cambiar el tiempo</a>
						</li>
						<li>Puedes parar cuando quieras: el farol espera y el código se tapa.</li>
						<li>Si el farol se apaga, puedes responder igual. Esa rueda no cuenta, y nada más.</li>
						<li>Sin pistas, sin alarmas y sin botín. Un fallo adelanta a mañana el repaso de esa llave.</li>
					</ul>
					{#if marcas.length > 0}
						<h2>Tus marcas</h2>
						<ul>
							{#each marcas as marca (marca.tiempo)}<li>Tiempo {porCuanto(marca.tiempo)}: {laMarca(marca)}.</li>{/each}
						</ul>
					{/if}
					{@render boton(aMedias ? `Seguir la ronda por la rueda ${aMedias}` : 'Empezar una ronda', true)}
				</div>
			</div>
		{/if}
	</main>
{/if}

{#snippet boton(texto: string, principal: boolean)}
	{#if error}<p class="error" role="alert"><Icono nombre="error" tam={20} />{error}</p>{/if}
	<p>
		<button
			class={['boton', principal ? 'boton--principal' : 'boton--secundario']}
			aria-disabled={empezando}
			onclick={() => void empezar()}
		>
			{texto}
		</button>
	</p>
{/snippet}

{#snippet cuentas()}
	{#if hecha?.resumen && final}
		{@const marca = marcaCon(final.tiempo, estado?.marcas ?? [])}
		<p class="abiertas">Ruedas abiertas con el farol encendido: {hecha.resumen.aciertos} de {hecha.total}.</p>
		{#if marca}<p>{comparar(final, marca)}</p>{/if}
		{#if hecha.resumen.aciertos < hecha.total}
			<p class="tenue">No pierdes nada: de las que no has abierto, solo se adelanta a mañana el repaso.</p>
		{/if}
		{@render boton('Empezar otra ronda', false)}
	{/if}
{/snippet}

<style>
	main {
		max-width: 52rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	p {
		margin: 0 0 var(--esp-3);
	}
	.portal {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr);
		gap: var(--esp-5) var(--esp-6);
		padding: var(--esp-5);
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--puerta);
	}
	.portal > :global(svg) {
		width: 7rem;
	}
	.entrada {
		font-size: 1.125rem;
	}
	h2 {
		margin: var(--esp-5) 0 var(--esp-2);
		font-size: 1.25rem;
	}
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0 0 var(--esp-5);
		padding-left: 1.25em;
	}
	.abiertas {
		font-size: 1.125rem;
		font-weight: 600;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	.error {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		color: var(--error);
		font-weight: 600;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		.portal {
			grid-template-columns: minmax(0, 1fr);
			justify-items: center;
			padding: var(--esp-4);
		}
		.portal > :global(svg) {
			width: 5rem;
		}
	}
</style>
