<script lang="ts">
	// «¿Borrar la partida de Lince?» (P27-1 y P27-4). El foco empieza en lo que no borra nada, y la partida espera
	// 30 días en las borradas.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import { almacen, type EnLista } from './almacen.ts';
	import { exportarPartida } from './exportar.ts';
	import { conLaPartida } from './partida.ts';
	import { loQueTiene } from './textos.ts';

	interface Props {
		abierto: boolean;
		partida: EnLista;
		alBorrar: () => unknown;
	}

	let { abierto = $bindable(), partida, alBorrar }: Props = $props();

	const alias = $derived(partida.resumen?.perfil.alias);
	const id = $derived(partida.id);
	/** Solo se descarga si esta compilación trae los datos de uso. */
	const cargarCasilla = import.meta.env.PUBLIC_DATOS_USO
		? () => import('#lib/datos-uso/TambienLoEnviado.svelte')
		: undefined;
	let tambien = $state<{ borrar: () => Promise<void> }>();
	let problema = $state('');
	let ocupado = $state(false);

	async function borrar() {
		if (ocupado) return;
		ocupado = true;
		problema = '';
		try {
			if (juego.abierta?.motor.id === partida.id) {
				// Apagado, lo que esperaba para salir ya no sale al cerrarla.
				await juego.abierta.datosDeUso?.apagar();
				// Tiene que poderse borrar también cuando no queda sitio: es una manera de hacerlo.
				await juego.cerrar({ aunqueNoSeGuarde: true });
			}
			await conLaPartida(partida.id, async () => {
				await tambien?.borrar();
				await (await almacen()).borrar(partida.id);
			});
			abierto = false;
			await alBorrar();
		} catch (e) {
			problema = e instanceof Error ? e.message : String(e);
		} finally {
			ocupado = false;
		}
	}
</script>

<Dialogo bind:abierto titulo={alias ? `¿Borrar la partida de ${alias}?` : '¿Borrar esta partida?'}>
	{#if partida.resumen}<p>Tiene {loQueTiene(partida.resumen)}.</p>{/if}
	<p>
		Pasará a «Partidas borradas» y podrás recuperarla durante 30 días desde Ajustes, Tus datos. Después se
		borrará para siempre.
	</p>
	{#if alias}
		<p>
			Si quieres guardar una copia,
			<button class="boton boton--texto" onclick={() => void exportarPartida(partida.id, alias)}>
				exporta antes tu progreso
			</button>.
		</p>
	{/if}
	{#if cargarCasilla}
		{#await cargarCasilla() then { default: TambienLoEnviado }}
			<TambienLoEnviado bind:this={tambien} partidas={[id]} />
		{/await}
	{/if}
	{#if problema}<p class="problema" role="alert">{problema}</p>{/if}
	{#snippet botones()}
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--secundario" onclick={() => (abierto = false)}>
			Mantener la partida
		</button>
		<button class="boton boton--peligro" aria-disabled={ocupado} onclick={() => void borrar()}>
			{alias ? `Borrar la partida de ${alias}` : 'Borrar la partida'}
		</button>
	{/snippet}
</Dialogo>

<style>
	p {
		margin: 0 0 var(--esp-3);
	}
	.boton--texto {
		min-height: 0;
		padding: 0;
	}
	.problema {
		color: var(--error);
		font-weight: 600;
	}
</style>
