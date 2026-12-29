<script lang="ts">
	// El golpe del día (P08.19): cinco ruedas mezcladas, con una sorpresa al final. Sale de la fecha, así que hoy
	// es el mismo aunque se cierre el juego a medias.
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Ronda from '#lib/ronda/Ronda.svelte';
	import * as textos from '#lib/textos.ts';

	const estado = $derived(juego.vista?.hoy.golpe_del_dia);
</script>

{#snippet cerrada()}
	{#if estado === 'hecho'}
		<p>Hecho. {textos.elDeManana(juego.vista?.ajustes.inicio_dia)}</p>
	{:else}
		<p>
			El golpe del día se abre al terminar el Barrio de los Casilleros, la parada 1. Mezcla lo que ya sabes, así
			que antes hace falta saber algo.
		</p>
	{/if}
	<p><a class="boton boton--principal" href="/plano">Ir al plano</a></p>
{/snippet}

<Ronda asunto={{ tipo: 'GolpeDelDia' }} cerrada={estado === 'disponible' ? undefined : cerrada} />
