<script lang="ts">
	// El plano de Herrumbre (P05, plan 4.5.1): la Línea 1, parada a parada. Es una secuencia de verdad, así que
	// es una lista ordenada con sus números.
	//
	// PROVISIONAL (H1a, «caja gris»): la línea en zigzag, la vista Ciudad y la ficha al lado llegan con su arte.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pestillos from '#lib/interfaz/Pestillos.svelte';
	import type { VistaParada, VistaPartida } from '#lib/nucleo/motor.ts';
	import { dondeSeguir, rutaDeParada } from '#lib/rutas.ts';
	import * as textos from '#lib/textos.ts';

	const vista = $derived(juego.vista);
	const seguir = $derived(vista && dondeSeguir(vista));
	/** Donde se está: la caja a medias o la primera que se puede abrir. */
	const aqui = $derived(
		(
			vista?.cajas.find((c) => c.acceso === 'AMedias') ??
			vista?.cajas.find((c) => c.acceso === 'Disponible')
		)?.parada
	);

	/** Solo la primera parada sin servicio lo dice en pantalla (plan 1.10.3); las demás, al lector de pantalla. */
	const sinServicio = $derived(vista?.paradas.find((p) => p.estado === 'sin_servicio'));

	let lista = $state<HTMLElement>();

	/** Cómo va una parada, en palabras. El dibujo del disco solo lo repite. */
	function comoVa(parada: VistaParada, { cajas, paradas }: VistaPartida): string {
		const suyas = cajas.filter((c) => c.parada === parada.parada);
		const abiertas = suyas.filter((c) => c.acceso === 'Abierta').length;
		switch (parada.estado) {
			case 'terminada':
				return `Terminada: ${abiertas} de ${textos.cuantos(suyas.length, 'caja', 'cajas')}`;
			case 'convalidada':
				return 'Convalidada: falta su caja del distrito';
			case 'abierta':
				return abiertas === 0 && parada.parada !== aqui
					? 'Disponible'
					: `${abiertas} de ${textos.cuantos(suyas.length, 'caja abierta', 'cajas abiertas')}`;
			case 'bloqueada': {
				if (parada.parada === 'banco') return 'Se abre con los 15 pestillos retirados';
				const antes = paradas[paradas.indexOf(parada) - 1];
				return antes ? `Se abre al terminar ${antes.nombre}` : 'Se abre después';
			}
			case 'sin_servicio':
				if (parada.parada === 'banco') return 'Se abre con los 15 pestillos retirados';
				return parada === sinServicio
					? 'Sin servicio todavía. El tranvía llegará hasta aquí en una próxima versión.'
					: 'Sin servicio todavía';
		}
	}

	const numero = ({ parada }: VistaParada) => (parada === 'banco' ? '★' : String(parada));

	/** Las flechas recorren la línea; Inicio y Fin van a las puntas. */
	function tecla(e: KeyboardEvent) {
		const paradas = [...(lista?.querySelectorAll('a') ?? [])];
		const cual = paradas.indexOf(document.activeElement as HTMLAnchorElement);
		const adonde = {
			ArrowDown: cual + 1,
			ArrowRight: cual + 1,
			ArrowUp: cual - 1,
			ArrowLeft: cual - 1,
			Home: 0,
			End: paradas.length - 1
		}[e.key];
		if (cual === -1 || adonde === undefined || e.ctrlKey || e.altKey || e.metaKey) return;
		e.preventDefault();
		paradas[adonde]?.focus();
	}
</script>

<svelte:head><title>Plano de Herrumbre. Revientacajas</title></svelte:head>

<Barra titulo="Plano de Herrumbre" monedas={vista?.monedas}>
	<a class="boton boton--secundario" href="/"><Icono nombre="casa" />Volver a la portada</a>
</Barra>

<main>
	{#if vista}
		<Pestillos {vista} />
		{#if seguir && aqui !== undefined}
			<p class="seguir">
				<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>
				<span>{seguir.lugar}</span>
			</p>
		{:else if vista.cajas.some((c) => c.acceso === 'Abierta')}
			<p>
				Aquí termina la primera noche. Puedes repetir cualquier caja abierta mientras llega el tranvía.
			</p>
		{/if}

		<h2 id="titulo-linea">Paradas de la Línea 1</h2>
		<!-- Las teclas las atiende la lista entera: el foco va de un enlace a otro. -->
		<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
		<ol bind:this={lista} aria-labelledby="titulo-linea" role="list" onkeydown={tecla}>
			{#each vista.paradas as parada (parada.parada)}
				{@const estaAqui = parada.parada === aqui}
				<li class={[parada.estado, estaAqui && 'aqui']}>
					<a href={rutaDeParada(parada.parada)} aria-current={estaAqui ? 'location' : undefined}>
						<span class="disco" aria-hidden="true">{numero(parada)}</span>
						<span>
							<strong>
								<span class="solo-lector"
									>{parada.parada === 'banco' ? '' : `Parada ${parada.parada}: `}</span
								>{parada.nombre}
							</strong>
							<small
								class={[
									parada.estado === 'sin_servicio' &&
										parada !== sinServicio &&
										parada.parada !== 'banco' &&
										'solo-lector'
								]}
							>
								{parada.parada === 0 ? 'Prólogo. ' : ''}{comoVa(parada, vista)}{#if estaAqui}. <b
										>Estás aquí</b
									>{/if}
							</small>
						</span>
						{#if parada.estado === 'terminada'}<Icono nombre="exito" />{/if}
						{#if parada.estado === 'bloqueada'}<Icono nombre="candado" />{/if}
					</a>
				</li>
			{/each}
		</ol>
	{/if}
</main>

<style>
	main {
		max-width: 46rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.seguir {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-4);
	}
	h2 {
		margin: var(--esp-6) 0 var(--esp-3);
		font-size: 1.375rem;
	}
	ol {
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		position: relative;
		max-width: none;
		--color: var(--borde);
	}
	/* La vía, de un disco al siguiente. */
	li:not(:last-child)::before {
		content: '';
		position: absolute;
		left: calc(var(--esp-3) + 1.25rem - 3px);
		top: 50%;
		width: 6px;
		height: 100%;
		background: var(--color);
	}
	li a {
		position: relative;
		display: grid;
		grid-template-columns: 2.5rem minmax(0, 1fr) auto;
		align-items: center;
		gap: var(--esp-4);
		min-height: 4rem;
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-ficha);
		color: var(--texto);
		text-decoration: none;
	}
	li a:hover {
		background: color-mix(in srgb, var(--esmalte-alto) 70%, transparent);
	}
	.disco {
		display: grid;
		place-items: center;
		width: 2.5rem;
		height: 2.5rem;
		border-radius: 50%;
		background: var(--esmalte);
		box-shadow: inset 0 0 0 3px var(--color);
		font-family: var(--fuente-titulos);
		font-weight: 700;
	}
	small {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	small b {
		color: var(--laton);
	}
	.terminada {
		--color: var(--laton);
	}
	.terminada .disco {
		background: var(--laton);
		color: var(--sobre-laton);
	}
	:is(.abierta, .convalidada) {
		--color: var(--laton);
	}
	.abierta::before,
	.convalidada::before {
		opacity: 0.4;
	}
	/* Las que aún no se pueden jugar, a trazos. */
	:is(.bloqueada, .sin_servicio) .disco {
		box-shadow: none;
		border: 2px dashed var(--borde);
		color: var(--texto-tenue);
	}
	.aqui a {
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	li a :global(svg) {
		color: var(--color);
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
