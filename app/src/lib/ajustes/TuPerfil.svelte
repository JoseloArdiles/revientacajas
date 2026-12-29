<script lang="ts">
	// Tu perfil: cambia lo que se eligió antes de subir al tren. Se guarda en la partida, y el carné lo va enseñando.
	import { hayMercado } from '#lib/coleccion/genero.ts';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Carne from '#lib/expediente/Carne.svelte';
	import type { Perfil } from '#lib/nucleo/motor.ts';
	import Figura from '#lib/perfil/Figura.svelte';
	import Nombre from '#lib/perfil/Nombre.svelte';
	import { SIN_NOMBRE } from '#lib/perfil/perfil.ts';
	import { cambios } from './cambios.svelte.ts';

	let { guardado }: { guardado: Perfil } = $props();

	/** El que lleva puesto no es uno de los cuatro de aquí: salió del mercado, o de un rango. */
	const deFuera = $derived(puesto.panuelo !== guardado.panuelo ? puesto.panuelo : undefined);
	/** Una copia para escribir en ella: vuelve a ser la guardada cada vez que el núcleo contesta. */
	let perfil = $derived({ ...guardado, panuelo: (deFuera ?? guardado.panuelo) as Perfil['panuelo'] });

	const guardar = () => {
		const seLoQuita = deFuera !== undefined && perfil.panuelo !== deFuera;
		const nuevo: Perfil = {
			...perfil,
			alias: perfil.alias.trim() || SIN_NOMBRE,
			panuelo: deFuera === undefined || seLoQuita ? perfil.panuelo : guardado.panuelo
		};
		return cambios.hacer(async () => {
			if (seLoQuita) await juego.jugar({ tipo: 'Equipar', cosmetico: nuevo.panuelo });
			await juego.jugar({ tipo: 'CambiarPerfil', perfil: nuevo });
		});
	};
</script>

<div class="perfil">
	<div>
		<Nombre bind:perfil alias="Alias" trato="Cómo te nombra el juego" alCambiar={guardar} />
		<p class="ayuda">
			Cambia los textos que te nombran: rangos, insignias y frases. Tu alias nunca cambia solo.
		</p>
	</div>
	<div>
		<Figura bind:perfil alCambiar={guardar} />
		{#if deFuera}
			<p class="ayuda">
				Llevas puesto otro, de <a href="/trastienda">la trastienda</a>. Si eliges uno de estos, allí seguirá.
			</p>
		{/if}
	</div>
	<div>
		<Carne />
		{#if juego.vista && hayMercado(juego.vista)}
			<p class="ayuda">El marco y la placa se cambian en <a href="/trastienda">la trastienda</a>.</p>
		{/if}
	</div>
</div>

<style>
	.perfil {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
		gap: var(--esp-6);
		margin-top: var(--esp-4);
	}
	.perfil > div {
		display: grid;
		align-content: start;
		gap: var(--esp-5);
	}
	.ayuda {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
