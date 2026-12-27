<script lang="ts">
	// El trabajito de la noche (P17): las llaves que tocan hoy, mezcladas y sin alarmas. `?parada=5` y
	// `?llave=C05.2` repasan solo esas; `?puesta=si`, las más oxidadas después de una semana sin venir.
	import { page } from '$app/state';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Ronda from '#lib/ronda/Ronda.svelte';
	import { REGLAS, repasoDeLaRuta } from '#lib/ronda/rondas.ts';
	import { dondeSeguir } from '#lib/rutas.ts';
	import * as textos from '#lib/textos.ts';

	const asunto = $derived(repasoDeLaRuta(page.url.searchParams));
	const vista = $derived(juego.vista);
	const seguir = $derived(vista && dondeSeguir(vista));
	const piden = $derived(vista?.hoy.llaves_por_repasar ?? 0);
	const aMedias = $derived(vista?.en_juego?.ronda?.tipo === asunto.tipo && !vista.en_juego.abierta);
	/** «Noche libre»: no hay nada que repasar. */
	const libre = $derived(piden === 0 && !aMedias);
	const esperan = $derived(piden - (vista?.hoy.llaves_del_repaso ?? 0));
	const todas = $derived(asunto.tipo === 'Repaso' && asunto.filtro.tipo === 'Todo');
	const nota = $derived(
		todas && esperan > 0
			? `${REGLAS.Repaso} Otras ${textos.llaves(esperan)} ${esperan === 1 ? 'espera' : 'esperan'} sin prisa.`
			: undefined
	);
</script>

{#snippet noche()}
	<p><strong>Todas tus llaves brillan.</strong> Vuelve mañana{seguir ? ' o sigue el golpe' : ''}.</p>
	<p class="botones">
		{#if seguir}<a class="boton boton--principal" href={seguir.ruta}>Seguir el golpe</a>{/if}
		<a class="boton boton--texto" href="/practica">Practicar una llave</a>
	</p>
{/snippet}

<Ronda {asunto} {nota} cerrada={libre ? noche : undefined} />

<style>
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
</style>
