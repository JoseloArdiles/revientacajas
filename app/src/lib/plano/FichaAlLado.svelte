<script lang="ts">
	// La ficha de una parada al lado del plano (P06, plan 4.5.2): cómo va, qué se aprende y por dónde se sigue. Es la
	// versión corta: la entera, con sus escenas y sus exámenes, está en su página.
	import { tick } from 'svelte';
	import Escondida from '#lib/escena/Escondida.svelte';
	import Fondo from '#lib/escena/Fondo.svelte';
	import { salaQueToca } from '#lib/escena/salas.ts';
	import { esAtajo } from '#lib/cerradura/teclas.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { brilla } from '#lib/expediente/llaves.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { VistaCaja } from '#lib/nucleo/motor.ts';
	import { rutaDelPlan, rutaDeParada, rutaDeRueda } from '#lib/rutas.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import * as textos from '#lib/textos.ts';
	import { pidenRepaso, type ParadaDelPlano } from './paradas.ts';

	interface Props {
		parada: ParadaDelPlano;
		alCerrar: () => void;
	}
	let { parada, alCerrar }: Props = $props();

	const cual = $derived(parada.parada);
	const enElBanco = $derived(cual === 'banco');
	const todas = $derived(juego.vista?.cajas.filter((c) => c.parada === cual) ?? []);
	const cajas = $derived(todas.filter((c) => c.clase !== 'CajaBlindada'));
	const blindada = $derived(todas.find((c) => c.clase === 'CajaBlindada'));
	const siguiente = $derived(cajas.find((c) => c.acceso === 'AMedias') ?? cajas.find((c) => c.acceso === 'Disponible'));
	const seAprende = $derived(juego.indice?.conceptos.filter((c) => c.parada === cual) ?? []);

	/** «2 pulidas, 3 talladas y 1 en bruto». */
	const llaves = $derived.by(() => {
		void juego.vista;
		const suyas = juego.motor.llavero().filter((l) => l.parada === cual);
		const cuenta: [number, string, string][] = [
			[suyas.filter(brilla).length, 'pulida', 'pulidas'],
			[suyas.filter((l) => l.talla === 'tallada').length, 'tallada', 'talladas'],
			[suyas.filter((l) => l.talla === 'en_bruto').length, 'en bruto', 'en bruto']
		];
		return textos.lista(cuenta.filter(([n]) => n > 0).map(([n, una, varias]) => textos.cuantos(n, una, varias)));
	});

	/** El plan y la escena escondida solo se saben con el distrito descargado. Si no llega, la ficha se lee igual. */
	let cargada = $state(false);
	$effect(() => {
		const esta = cual;
		cargada = false;
		if (!parada.enServicio) return;
		juego
			.cargarParada(esta)
			.then(() => (cargada = esta === cual))
			.catch(console.error);
	});
	const conPlan = $derived.by(() => {
		const distrito = juego.indice?.distritos.find((d) => d.parada === cual);
		return cargada && !!distrito && !!juego.motor.plan_del_jefe(distrito.id);
	});

	const ESTADOS: Record<VistaCaja['acceso'], string> = {
		Abierta: 'abierta',
		AMedias: 'a medias',
		Disponible: 'te espera',
		Bloqueada: 'se abre después'
	};

	// Al elegir otra, el foco vuelve al título: es otra ficha.
	let titulo = $state<HTMLElement>();
	$effect(() => {
		void cual;
		void tick().then(() => titulo?.focus({ preventScroll: true }));
	});

	function tecla(e: KeyboardEvent) {
		if (e.key !== 'Escape' || !esAtajo(e)) return;
		e.preventDefault();
		alCerrar();
	}
</script>

<svelte:window onkeydown={tecla} />

<section class="ficha" aria-labelledby="titulo-ficha">
	<div class="decorado"><Fondo parada={cual} sala={salaQueToca(todas)} franja /></div>
	<div class="cuerpo">
		<div class="titulo">
			<h2 id="titulo-ficha" tabindex="-1" bind:this={titulo}>{parada.nombre}</h2>
			<button class="boton boton--texto" onclick={alCerrar}><Icono nombre="quitar" />Cerrar la ficha</button>
		</div>
		<p class="tenue">{textos.detalleDeParada(cual)}. {parada.comoVa}.</p>

		{#if parada.enServicio}
			<ol>
				{#each cajas as caja (caja.id)}
					<li class={caja.acceso}>
						<Icono
							nombre={caja.acceso === 'Abierta' ? 'exito' : caja.acceso === 'Bloqueada' ? 'candado' : 'dial'}
							tam={20}
						/>
						<span><strong>{caja.nombre}</strong><span class="solo-lector">:</span> {enElBanco && caja.acceso === 'Abierta'
								? 'terminada'
								: ESTADOS[caja.acceso]}</span>
					</li>
				{/each}
			</ol>
			{#if blindada}
				<p class="tenue">
					Aparte, la caja blindada: {blindada.acceso === 'Abierta'
						? 'abierta'
						: blindada.acceso === 'Bloqueada'
							? 'se abre después'
							: 'opcional, sin abrir'}.
				</p>
			{/if}
			{#if llaves}
				<p>
					<Icono nombre="llave" tam={20} /> Llaves: {llaves}{#if parada.repaso > 0}. {pidenRepaso(parada.repaso)}{/if}.
				</p>
			{/if}
		{/if}

		<div class="botones">
			{#if parada.enServicio && siguiente}
				<a class="boton boton--principal" href={rutaDeRueda(siguiente)}>
					Seguir {enElBanco ? `con la ${textos.minuscula(textos.cualCaja(siguiente))}` : `en ${parada.nombre}`}
				</a>
			{/if}
			{#if parada.repaso > 0}
				<a class="boton boton--secundario" href="/repaso?parada={cual}">Repasar aquí</a>
			{/if}
			{#if conPlan}<a class="boton boton--secundario" href={rutaDelPlan(cual)}>Leer el plan del Jefe</a>{/if}
			{#if cargada}<Escondida parada={cual} />{/if}
		</div>

		{#if seAprende.length > 0}
			<h3>Qué se aprende</h3>
			<ul>
				{#each seAprende as llave (llave.id)}<li><Texto texto={llave.nombre} /></li>{/each}
			</ul>
		{/if}
		<p><a href={rutaDeParada(cual)}>Ver la ficha entera</a></p>
	</div>
</section>

<style>
	.ficha {
		overflow: hidden;
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.decorado {
		overflow: hidden;
		height: 8.5rem;
		border-bottom: 3px solid var(--laton);
	}
	:global(:root[data-fondos='sencillos']) .decorado {
		display: none;
	}
	.cuerpo {
		display: grid;
		gap: var(--esp-3);
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
	}
	.titulo {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-1) var(--esp-3);
	}
	h2 {
		margin: 0;
		font-size: 1.375rem;
		line-height: 1.2;
	}
	h3 {
		margin: var(--esp-2) 0 0;
		font-size: 1.125rem;
	}
	p {
		margin: 0;
	}
	p > :global(svg) {
		vertical-align: -0.2em;
	}
	.tenue {
		color: var(--texto-tenue);
	}
	ol,
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	ul {
		gap: var(--esp-1);
		padding-left: 1.2em;
		list-style: disc;
	}
	ol li {
		display: flex;
		gap: var(--esp-3);
	}
	ol li :global(svg) {
		flex: none;
		margin-top: 0.15em;
		color: var(--laton);
	}
	.Abierta :global(svg) {
		color: var(--exito);
	}
	.Bloqueada {
		color: var(--texto-tenue);
	}
	.Bloqueada :global(svg) {
		color: inherit;
	}
	.botones {
		display: grid;
		justify-items: start;
		gap: var(--esp-3);
	}
</style>
