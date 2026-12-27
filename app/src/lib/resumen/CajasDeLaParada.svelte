<script lang="ts">
	// Las cajas de una parada en su ficha (plan 4.5.2): cómo va cada una y, en las que ya se abrieron, «Repetir». Las del
	// Archivo Municipal van por salas. La blindada, aparte: es opcional y no cuenta para el pestillo.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { VistaCaja } from '#lib/nucleo/motor.ts';
	import { rutaDelResumen, rutaDeRueda } from '#lib/rutas.ts';
	import * as textos from '#lib/textos.ts';
	import * as frases from './frases.ts';
	import { enOtroSitio, repetir } from './repetir.ts';

	let { cajas }: { cajas: VistaCaja[] } = $props();

	const obligatorias = $derived(cajas.filter((c) => !frases.esOpcional(c)));
	const blindada = $derived(cajas.find(frases.esOpcional));
	const salas = $derived([...new Set(obligatorias.map((c) => c.sala))]);
	const abiertas = $derived(obligatorias.filter((c) => c.acceso === 'Abierta').length);
	const parada = $derived(cajas[0]?.parada ?? 0);

	let fallo = $state('');
	async function alPulsar(e: MouseEvent, caja: VistaCaja) {
		// Abrirlo en otra pestaña enseña su resumen, que tiene su propio botón de repetirla.
		if (enOtroSitio(e)) return;
		e.preventDefault();
		fallo = '';
		try {
			await repetir(caja);
		} catch (error) {
			console.error(error);
			fallo = caja.nombre;
		}
	}
</script>

{#snippet repetirla(caja: VistaCaja)}
	{#if frases.seEstaRepitiendo(juego.vista, caja)}
		<a class="boton boton--texto" href={rutaDeRueda(caja)}
			>Seguir<span class="solo-lector">{' '}repitiendo {textos.nombreDeCaja(caja)}</span></a
		>
	{:else}
		<a class="boton boton--texto" href={rutaDelResumen(caja)} onclick={(e) => void alPulsar(e, caja)}
			>Repetir<span class="solo-lector">{' '}{textos.nombreDeCaja(caja)}</span></a
		>
	{/if}
{/snippet}

<section aria-labelledby="titulo-cajas">
	<h2 id="titulo-cajas">Tu avance: {abiertas} de {textos.cuantasCajas(parada, obligatorias.length)}</h2>
	{#each salas as sala (sala)}
		{#if sala}<h3>{textos.avanceDeSala(sala, cajas)}</h3>{/if}
		<ol>
			{#each obligatorias.filter((c) => c.sala === sala) as caja (caja.id)}
				<li class={caja.acceso}>
					<Icono nombre={frases.ICONO_DE_CAJA[caja.acceso]} />
					<span class="que">
						<strong>{textos.nombreDeCaja(caja)}</strong>
						<span class="estado">{frases.comoVa(caja, frases.seEstaRepitiendo(juego.vista, caja))}</span>
					</span>
					{#if caja.acceso === 'Abierta'}{@render repetirla(caja)}{/if}
				</li>
			{/each}
		</ol>
	{/each}
	{#if blindada}
		<div class={['blindada', blindada.acceso]}>
			<Icono nombre={frases.ICONO_DE_CAJA[blindada.acceso]} />
			<span class="que">
				<strong>{frases.comoVaLaBlindada(blindada)}</strong>
				<span class="estado">«{blindada.nombre}», {textos.ruedas(blindada.ruedas.total)}. {frases.OPCIONAL}</span>
			</span>
			{#if blindada.acceso === 'Abierta'}
				{@render repetirla(blindada)}
			{:else if blindada.acceso !== 'Bloqueada'}
				<a class="boton boton--texto" href={rutaDeRueda(blindada)}
					>{blindada.acceso === 'AMedias' ? 'Seguir' : 'Abrir'}<span class="solo-lector">{' '}la caja blindada</span></a
				>
			{/if}
		</div>
	{/if}
	{#if abiertas > 0}<p class="nota">{frases.queDaRepetir(parada)}</p>{/if}
	{#if fallo}
		<p role="alert">No se ha podido empezar «{fallo}». Comprueba la conexión y vuelve a intentarlo.</p>
	{/if}
</section>

<style>
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.375rem;
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-2);
		font-size: 1.125rem;
	}
	ol {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li,
	.blindada {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		max-width: none;
		min-height: 3.5rem;
		padding: var(--esp-2) var(--esp-3) var(--esp-2) var(--esp-4);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	/* Como su muesca en el plano: discontinua, porque no hace falta. */
	.blindada {
		margin-top: var(--esp-4);
		border: 1px dashed var(--borde);
		background: none;
		box-shadow: none;
	}
	li > :global(svg),
	.blindada > :global(svg) {
		flex: none;
		color: var(--laton);
	}
	.Abierta > :global(svg) {
		color: var(--exito);
	}
	li.Bloqueada {
		box-shadow: inset 0 0 0 1px var(--borde);
		background: none;
	}
	.Bloqueada > :global(svg) {
		color: var(--texto-tenue);
	}
	.que {
		flex: 1;
		min-width: 0;
		line-height: 1.4;
		overflow-wrap: anywhere;
	}
	.estado {
		display: block;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.boton {
		flex: none;
	}
	p {
		margin: var(--esp-3) 0 0;
	}
	.nota {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
