<script lang="ts">
	// «Volver a ver escenas», en el Cuaderno (plan 4.11.5): las que ya se han visto o saltado, por paradas. Las demás ni se
	// nombran. Volver a verlas no cambia nada de la partida.
	//
	// Solo se sabe cuáles son con los distritos cargados, y de eso se encarga el Cuaderno.
	import { tick } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Escena, Parada } from '#lib/nucleo/motor.ts';
	import { salaQueToca } from './salas.ts';

	let abierto = $state(false);
	let puesta = $state.raw<{ escena: Escena; parada: Parada }>();
	let elegida: HTMLElement;

	const vistas = $derived(
		(juego.vista?.paradas ?? []).flatMap(({ parada, nombre, escenas_vistas }) => {
			const escenas = escenas_vistas.flatMap((id) => juego.motor.escena(id) ?? []);
			return escenas.length > 0 ? [{ parada, nombre, escenas }] : [];
		})
	);
	const cajasDe = (parada: Parada) => juego.vista?.cajas.filter((c) => c.parada === parada) ?? [];

	function ver(boton: HTMLElement, escena: Escena, parada: Parada) {
		elegida = boton;
		puesta = { escena, parada };
	}
	async function acabar() {
		puesta = undefined;
		await tick();
		elegida.focus();
	}
</script>

{#if vistas.length > 0}
	<!-- Escape cierra lo de aquí, y no además el Cuaderno que se abre dentro de una caja. -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div onkeydown={(e) => e.key === 'Escape' && e.stopPropagation()}>
		<p>
			<button class="boton boton--texto" onclick={() => (abierto = true)}>
				<Icono nombre="reproducir" />Volver a ver escenas
			</button>
		</p>

		<Dialogo bind:abierto titulo="Volver a ver escenas" ancho="medio">
			{#each vistas as { parada, nombre, escenas } (parada)}
				<h3>{nombre}</h3>
				<ul>
					{#each escenas as escena (escena.id)}
						<li>
							<button class="boton boton--texto" onclick={(e) => ver(e.currentTarget, escena, parada)}
								>{escena.titulo}</button
							>
						</li>
					{/each}
				</ul>
			{/each}
			{#snippet botones()}
				<button class="boton boton--principal" onclick={() => (abierto = false)}>Cerrar</button>
			{/snippet}
		</Dialogo>

		<!-- Encima de la lista, que se queda abierta: al acabar, el foco vuelve a la que se ha elegido. -->
		{#if puesta}
			{@const { escena, parada } = puesta}
			{#await import('./Escena.svelte') then { default: LaEscena }}
				<LaEscena
					{escena}
					{parada}
					sala={salaQueToca(cajasDe(parada), escena.cuando)}
					repetida
					alTerminar={() => void acabar()}
				/>
			{/await}
		{/if}
	</div>
{/if}

<style>
	p {
		/* El botón tiene su propio aire: así su icono queda a plomo con la búsqueda. */
		margin: calc(-1 * var(--esp-3)) 0 var(--esp-3) -6px;
	}
	h3 {
		margin: var(--esp-4) 0 var(--esp-1);
		font-size: 1.125rem;
	}
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(14rem, 100%), 1fr));
		gap: 0 var(--esp-3);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li .boton {
		margin-left: -6px;
		text-align: left;
	}
</style>
