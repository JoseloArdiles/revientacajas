<script lang="ts">
	// La casilla «Borrar también lo enviado», para los diálogos que borran partidas (P27-1 y P27-10). Sale marcada, y
	// solo si desde esas partidas se ha enviado algo.
	import { avisos } from '#lib/interfaz/avisos.svelte.ts';
	import { borrarEnviadoDe, olvidarPendientes, sesionesEnviadas } from './al-borrar.ts';

	let { partidas }: { partidas: readonly string[] } = $props();

	let cuantas = $state(0);
	let marcada = $state(true);

	$effect(() => {
		void sesionesEnviadas(partidas).then((n) => (cuantas = n));
	});

	/** Hay que llamarla antes de borrar la partida, mientras aún se sabe qué se envió. */
	export async function borrar(): Promise<void> {
		for (const id of partidas) await olvidarPendientes(id);
		if (cuantas === 0 || !marcada || (await borrarEnviadoDe(partidas))) return;
		avisos.poner({
			tipo: 'aviso',
			titulo: 'No se ha podido borrar lo enviado',
			texto: 'Hace falta conexión. Lo intentaremos solo la próxima vez que abras el juego.'
		});
	}
</script>

{#if cuantas > 0}
	<label>
		<input type="checkbox" bind:checked={marcada} />
		<span>
			<strong>Borrar también lo enviado.</strong>
			{cuantas === 1
				? 'Se borrará del servidor la sesión enviada'
				: `Se borrarán del servidor las ${cuantas} sesiones enviadas`} desde
			{partidas.length === 1 ? 'esta partida' : 'estas partidas'}.
		</span>
	</label>
{/if}

<style>
	label {
		display: flex;
		gap: var(--esp-3);
		align-items: start;
		min-height: var(--zona-pulsable);
		margin: 0 0 var(--esp-3);
	}
	input {
		flex: none;
		width: 1.5rem;
		height: 1.5rem;
		margin: 0;
		accent-color: var(--laton);
	}
</style>
