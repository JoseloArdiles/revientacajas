<script lang="ts">
	// «¿Borrar lo enviado desde esta partida?» (P27-11) y, si el servidor no contesta, por qué no se ha podido (P28-15).
	// El foco empieza en lo que no borra nada.
	import { errorVisto } from '#lib/diario/errores.ts';
	import { avisos } from '#lib/interfaz/avisos.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import * as textos from '#lib/textos.ts';
	import type { DatosDeUso } from './compartir.ts';

	interface Props {
		abierto: boolean;
		datos: DatosDeUso;
		/** Las sesiones que se van a borrar. */
		cuantas: number;
		alAcabar?: () => unknown;
	}

	let { abierto = $bindable(), datos, cuantas, alAcabar }: Props = $props();

	let ocupado = $state(false);
	let fallo = $state(false);
	const comparte = $derived(datos.estado.comparte);
	$effect(() => {
		if (fallo) errorVisto('P28-15');
	});

	async function borrar() {
		if (ocupado) return;
		ocupado = true;
		fallo = false;
		try {
			const borradas = await datos.borrarEnviado();
			fallo = borradas === null;
			if (borradas !== null) {
				abierto = false;
				avisos.poner({
					tipo: 'exito',
					titulo:
						borradas === 1
							? 'Borrada 1 sesión del servidor'
							: `Borradas ${textos.numero(borradas)} sesiones del servidor`
				});
			}
		} catch (e) {
			console.error(e);
			fallo = true;
		} finally {
			ocupado = false;
			await alAcabar?.();
		}
	}
</script>

<Dialogo bind:abierto titulo="¿Borrar lo enviado desde esta partida?" alCerrar={() => (fallo = false)}>
	<p>
		{cuantas === 1 ? 'Se borrará' : 'Se borrarán'} para siempre del servidor
		{cuantas === 1 ? 'la sesión enviada' : `las ${textos.numero(cuantas)} sesiones enviadas`} desde aquí en los
		últimos 180 días. Lo que ya se sumó con lo de otras personas no se puede separar.
	</p>
	{#if comparte}<p>Seguirás compartiendo a partir de ahora, salvo que lo apagues.</p>{/if}
	{#if fallo}
		<div role="alert">
			<p><strong>No se ha podido borrar lo enviado.</strong> Hace falta conexión con el servidor.</p>
			<p>
				Lo intentaremos solo la próxima vez que abras el juego; mientras tanto, no se envía nada nuevo de esas
				sesiones.
			</p>
		</div>
	{/if}
	{#snippet botones()}
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--secundario" onclick={() => (abierto = false)}>
			{fallo ? 'Volver' : 'Mantener lo enviado'}
		</button>
		<button
			class="boton boton--peligro"
			aria-disabled={ocupado}
			aria-busy={ocupado}
			onclick={() => void borrar()}
		>
			{fallo ? 'Volver a intentarlo' : 'Borrar lo enviado'}
		</button>
	{/snippet}
</Dialogo>
