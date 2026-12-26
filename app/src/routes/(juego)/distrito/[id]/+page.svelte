<script lang="ts">
	// La ficha de un distrito (P06, plan 4.5.2): qué cajas tiene, por dónde se va y por dónde se sigue.
	//
	// Al llegar por primera vez sale su escena y, al terminarla, el plan del Jefe: la ficha se ve al volver.
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Escenas from '#lib/escena/Escenas.svelte';
	import Escondida from '#lib/escena/Escondida.svelte';
	import Fondo from '#lib/escena/Fondo.svelte';
	import { salaQueToca } from '#lib/escena/salas.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Parada, VistaCaja } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import {
		rutaDelMontaje,
		rutaDelPlan,
		rutaDeParada,
		rutaDeRueda,
		rutaParaEscribir
	} from '#lib/rutas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';

	let { data }: { data: { parada: Parada } } = $props();

	const parada = $derived(juego.vista?.paradas.find((p) => p.parada === data.parada));
	const nombre = $derived(parada?.nombre ?? '');
	const cajas = $derived(juego.vista?.cajas.filter((c) => c.parada === data.parada) ?? []);
	const siguiente = $derived(cajas.find((c) => ['AMedias', 'Disponible'].includes(c.acceso)));
	const abiertas = $derived(cajas.filter((c) => c.acceso === 'Abierta').length);
	const nueva = $derived(abiertas === 0 && !cajas.some((c) => c.acceso === 'AMedias'));
	const llaves = $derived(juego.indice?.conceptos.filter((c) => c.parada === data.parada) ?? []);
	/** La caja que se puede escribir entera en el taller, si ya se ha llegado a ella. */
	const deEscribir = $derived(
		esEscritorio() ? cajas.findLast((c) => c.reto_de_escribir && c.acceso !== 'Bloqueada') : undefined
	);
	/** Un solo bloque de cajas o, en el Archivo Municipal, uno por sala. */
	const salas = $derived([...new Set(cajas.map((c) => c.sala))]);
	const piden = $derived(parada?.llaves_por_repasar ?? 0);
	const seJuega = $derived(parada && !['sin_servicio', 'bloqueada'].includes(parada.estado));

	const ESTADOS: Record<VistaCaja['acceso'], string> = {
		Abierta: 'abierta',
		AMedias: 'a medias',
		Disponible: 'te espera',
		Bloqueada: 'se abre después'
	};

	// Se acaba de llegar y se ha visto la escena: lo que toca es el plan.
	const pendiente = $derived(juego.escenaPendiente(data.parada));
	let veniaDeEscena = false;
	$effect(() => {
		if (pendiente) veniaDeEscena = true;
		else if (veniaDeEscena) {
			veniaDeEscena = false;
			if (untrack(() => nueva)) void goto(rutaDelPlan(data.parada), { replace: true });
		}
	});
</script>

<svelte:head><title>{nombre}. Revientacajas</title></svelte:head>

<Barra
	titulo={nombre}
	detalle={data.parada === 0 ? 'Prólogo' : `Parada ${data.parada}`}
	monedas={juego.vista?.monedas}
>
	<a class="boton boton--secundario" href="/plano"><Icono nombre="plano" />Volver al plano</a>
</Barra>

<main id="contenido">
	<div class="vista"><Fondo parada={data.parada} sala={salaQueToca(cajas)} franja /></div>

	{#if page.url.searchParams.get('aviso') === 'bloqueada'}
		<p class="aviso" role="status">
			<Icono nombre="candado" />Esa caja se abre después: van en orden, y cada una abre la siguiente.
		</p>
	{/if}

	{#if parada?.estado === 'sin_servicio'}
		<p>
			Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión.
			{#if llaves.length > 0}Mientras tanto, puedes leer qué se aprende en esta parada.{/if}
		</p>
	{:else if parada?.estado === 'bloqueada'}
		<p>Esta parada se abre al terminar la anterior.</p>
	{/if}

	<div class="columnas">
		{#if seJuega}
			<section aria-labelledby="titulo-cajas">
				<h2 id="titulo-cajas">Tu avance: {abiertas} de {textos.cuantos(cajas.length, 'caja', 'cajas')}</h2>
				{#each salas as sala (sala)}
					{#if sala}<h3>{textos.avanceDeSala(sala, cajas)}</h3>{/if}
					<ol>
						{#each cajas.filter((c) => c.sala === sala) as caja (caja.id)}
							<li class={caja.acceso}>
								<Icono
									nombre={caja.acceso === 'Abierta' ? 'exito' : caja.acceso === 'Bloqueada' ? 'candado' : 'dial'}
								/>
								<span>
									<strong>{textos.nombreDeCaja(caja)}</strong>
									<span class="estado">{ESTADOS[caja.acceso]}</span>
								</span>
							</li>
						{/each}
					</ol>
				{/each}
				<div class="botones">
					{#if nueva}
						<a class="boton boton--principal" href={rutaDelPlan(data.parada)}>Empezar {nombre}</a>
					{:else}
						{#if siguiente}
							<a class="boton boton--principal" href={rutaDeRueda(siguiente)}>Seguir en {nombre}</a>
						{/if}
						<a class="boton boton--secundario" href={rutaDelPlan(data.parada)}>Leer el plan del Jefe</a>
					{/if}
					{#if piden > 0}
						<a class="boton boton--secundario" href="/repaso?parada={data.parada}">Repasar aquí</a>
					{/if}
				</div>
				{#if !pendiente}<Escondida parada={data.parada} />{/if}
				{#if parada?.revision_del_jefe && siguiente?.clase === 'Distrito'}
					<div class="oferta">
						<p>El Jefe quiere repasar tus llaves flojas antes del golpe, sin alarmas. Tú decides.</p>
						<a class="boton boton--secundario" href="{rutaDeParada(data.parada)}/revision">
							Hacer la revisión del Jefe
						</a>
					</div>
				{/if}
				{#if deEscribir}
					<div class="oferta">
						<p>
							«{deEscribir.nombre}» se puede escribir entera: el taller la compila con tu Rust y la pone a
							prueba. También se puede montar por piezas, y abre lo mismo.
						</p>
						<div class="dos">
							<a class="boton boton--secundario" href={rutaParaEscribir(deEscribir)}>Escribirla en el taller</a>
							{#if deEscribir.acceso === 'Disponible'}
								<a class="boton boton--secundario" href={rutaDelMontaje(deEscribir)}>Montarla por piezas</a>
							{/if}
						</div>
					</div>
				{/if}
				{#if parada?.prueba_de_acceso && nueva}
					<div class="oferta">
						<p>
							<strong>¿Ya sabes de esto? Haz la prueba de acceso.</strong> 8 ruedas sin pistas ni alarmas. Con
							7 aciertos, la parada queda convalidada y se abre la siguiente. El pestillo sigue pidiendo su
							caja del distrito.
						</p>
						<a class="boton boton--secundario" href="{rutaDeParada(data.parada)}/prueba">
							Hacer la prueba de acceso
						</a>
					</div>
				{/if}
				{#if parada?.examen_de_acceso}
					<div class="oferta">
						<p>
							<strong>Vas muy bien: tienes un examen de acceso.</strong> 5 ruedas difíciles. Si abres 4, pasas
							directo a la caja del distrito. Si no, sigues donde estabas: no pierdes nada.
						</p>
						<a class="boton boton--secundario" href="{rutaDeParada(data.parada)}/examen">
							Hacer el examen de acceso
						</a>
					</div>
				{/if}
			</section>
		{/if}

		{#if llaves.length > 0}
			<section aria-labelledby="titulo-llaves">
				<h2 id="titulo-llaves">Qué se aprende</h2>
				<ul>
					{#each llaves as llave (llave.id)}
						<li><Icono nombre="llave" /><span><Texto texto={llave.nombre} /></span></li>
					{/each}
				</ul>
			</section>
		{/if}
	</div>
</main>

<Escenas parada={data.parada} />

<style>
	main {
		max-width: 72rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.vista {
		overflow: hidden;
		height: clamp(8rem, 22vh, 14rem);
		margin-bottom: var(--esp-5);
		border: 1px solid var(--borde);
		border-bottom: 3px solid var(--laton);
		border-radius: var(--radio-ficha);
	}
	:global(:root[data-fondos='sencillos']) .vista {
		display: none;
	}
	.columnas {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 24rem), 1fr));
		gap: var(--esp-6);
		align-items: start;
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1.125rem;
	}
	ol,
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		max-width: none;
	}
	ol li {
		min-height: 3.5rem;
		padding: var(--esp-2) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	li :global(svg) {
		flex: none;
		color: var(--laton);
	}
	.Abierta :global(svg) {
		color: var(--exito);
	}
	.Bloqueada {
		box-shadow: inset 0 0 0 1px var(--borde);
		background: none;
	}
	.Bloqueada :global(svg) {
		color: var(--texto-tenue);
	}
	.estado {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin-top: var(--esp-5);
	}
	.oferta {
		margin-top: var(--esp-5);
		padding: var(--esp-3) var(--esp-4) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
	}
	.oferta p {
		margin: 0 0 var(--esp-3);
	}
	.dos {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
	.oferta .boton {
		background: var(--esmalte);
	}
	.aviso {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		max-width: none;
		margin: 0 0 var(--esp-5);
		padding: var(--esp-3) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--aviso-fondo);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
