<script lang="ts">
	// Escribir un programa y ejecutarlo: el taller libre y cada etapa del juego de terminal son esto mismo.
	import type { Archivo, InformeEjecucion, InformePruebas, PropiaHecha } from '#lib/taller.ts';
	import Banco from './Banco.svelte';
	import Errores from './Errores.svelte';
	import { taller } from './estado.svelte.ts';
	import Marcha from './Marcha.svelte';
	import Pruebas from './Pruebas.svelte';
	import Terminal from './Terminal.svelte';
	import { pasa, resumenDeEjecutar, resumenDePruebas } from './textos.ts';
	import type { Trabajo } from './trabajo.svelte.ts';

	interface Props {
		trabajo: Trabajo;
		/** Para preguntar «¿Restaurar la etapa 01?». */
		que: string;
		/** Quién termina o no compila: «La etapa», «Tu programa». */
		quien: string;
		ejecutar: (archivos: Archivo[], escrito: string) => Promise<InformeEjecucion>;
		/** Sin ella, no hay pruebas que pasar. */
		probar?: (archivos: Archivo[]) => Promise<InformePruebas>;
		botones: { ejecutar: string; probar: string };
	}

	let { trabajo, que, quien, ejecutar, probar, botones: rotulos }: Props = $props();

	let informe = $state.raw<InformeEjecucion>();
	/** Las de lo último que se ha pedido, si eran pruebas. */
	let propias = $state.raw<readonly PropiaHecha[]>();
	/** Todo lo que se ha tecleado en su entrada, desde el principio. */
	let escrito = '';

	const resumen = $derived.by(() => {
		if (!informe) return undefined;
		return propias ? resumenDePruebas(informe, propias, quien) : resumenDeEjecutar(informe, quien);
	});
	const bien = $derived(
		!!informe?.compila && (propias ? propias.every(pasa) : informe.ejecucion?.fin.tipo === 'termina')
	);

	async function correr(tecleado = '') {
		if (!taller.listo || taller.trabajando) return;
		escrito = tecleado;
		const nuevo = await trabajo.probar(
			(archivos) => ejecutar(archivos, tecleado),
			(i) => i.diagnosticos
		);
		informe = nuevo;
		propias = undefined;
	}

	async function pasarPruebas() {
		if (!probar || !taller.listo || taller.trabajando) return;
		const nuevo = await trabajo.probar(probar, (i) => i.informe.diagnosticos);
		informe = nuevo?.informe;
		propias = nuevo?.propias;
	}
</script>

<div class="programa">
	<Banco {trabajo} {que} oncompilar={() => void correr()} alCompilar="compila y ejecuta">
		{#snippet botones()}
			{#if taller.listo}
				<button class="boton boton--principal" aria-disabled={taller.trabajando} onclick={() => void correr()}>
					{rotulos.ejecutar}
				</button>
				{#if probar}
					<button
						class="boton boton--secundario"
						aria-disabled={taller.trabajando}
						onclick={() => void pasarPruebas()}
					>
						{rotulos.probar}
					</button>
				{/if}
			{:else if taller.estado}
				<a class="boton boton--principal" href="/taller/preparar">Preparar el taller</a>
			{/if}
		{/snippet}
	</Banco>

	<section aria-label="Resultado">
		<Marcha {resumen} {bien} />
		{#if informe}
			{#if propias && propias.length > 0}
				<Pruebas {propias} />
			{:else if informe.ejecucion}
				<Terminal
					ejecucion={informe.ejecucion}
					ocupado={taller.trabajando}
					alEscribir={(linea) => void correr(`${escrito}${linea}\n`)}
				/>
			{/if}
			<Errores diagnosticos={informe.diagnosticos} />
		{/if}
	</section>
</div>

<style>
	.programa {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 32rem), 1fr));
		gap: var(--esp-5);
		align-items: start;
	}
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
	}
</style>
