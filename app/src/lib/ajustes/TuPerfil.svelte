<script lang="ts">
	// Tu perfil: cambia lo que se eligió antes de subir al tren. Se guarda en la partida.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import type { Perfil } from '#lib/nucleo/motor.ts';
	import Figura from '#lib/perfil/Figura.svelte';
	import Nombre from '#lib/perfil/Nombre.svelte';
	import { SIN_NOMBRE } from '#lib/perfil/perfil.ts';
	import { cambios } from './cambios.svelte.ts';

	let { guardado }: { guardado: Perfil } = $props();

	/** Una copia para escribir en ella: vuelve a ser la guardada cada vez que el núcleo contesta. */
	let perfil = $derived({ ...guardado });

	const guardar = () =>
		void cambios.hacer(() =>
			juego.jugar({
				tipo: 'CambiarPerfil',
				perfil: { ...perfil, alias: perfil.alias.trim() || SIN_NOMBRE }
			})
		);
</script>

<div class="perfil">
	<div>
		<Nombre bind:perfil alias="Alias" trato="Cómo te nombra el juego" alCambiar={guardar} />
		<p class="ayuda">
			Cambia los textos que te nombran: rangos, insignias y frases. Tu alias nunca cambia solo.
		</p>
	</div>
	<div><Figura bind:perfil alCambiar={guardar} /></div>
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
