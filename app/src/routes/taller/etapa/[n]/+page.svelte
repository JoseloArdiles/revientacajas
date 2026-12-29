<script lang="ts">
	// Una etapa del juego de terminal, en una copia: se ejecuta, se cambia, se pasan sus pruebas y se le hacen encargos.
	import { onMount, untrack } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import { esEscritorio } from '#lib/plataforma.ts';
	import {
		copiaDeEtapa,
		ejecutarEtapa,
		etapasDelTaller,
		probarEtapa,
		type Etapa,
		type InformeEtapa
	} from '#lib/taller.ts';
	import { PRINCIPAL } from '#lib/taller/diagnosticos.ts';
	import Encargos from '#lib/taller/Encargos.svelte';
	import { mensaje, taller } from '#lib/taller/estado.svelte.ts';
	import Indicador from '#lib/taller/Indicador.svelte';
	import Programa from '#lib/taller/Programa.svelte';
	import SoloEscritorio from '#lib/taller/SoloEscritorio.svelte';
	import { Trabajo } from '#lib/taller/trabajo.svelte.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { sinMarcas } from '#lib/textos.ts';

	let { data }: { data: { numero: number } } = $props();

	const escritorio = esEscritorio();
	let etapa = $state.raw<Etapa>();
	let trabajo = $state.raw<Trabajo>();
	let error = $state('');

	async function abrir(numero: number) {
		error = '';
		trabajo = undefined;
		try {
			const suya = (await etapasDelTaller()).find((e) => e.numero === numero);
			if (!suya) throw new Error(`No hay ninguna etapa ${numero}.`);
			const nuevo = new Trabajo(suya.id, [{ ruta: PRINCIPAL, codigo: await copiaDeEtapa(suya.id) }]);
			await taller.preparado();
			await nuevo.abrir();
			if (numero !== data.numero) return;
			etapa = suya;
			trabajo = nuevo;
		} catch (e) {
			// La de una etapa que ya se ha dejado no se cuenta en la siguiente.
			if (numero === data.numero) error = mensaje(e);
		}
	}

	onMount(() => {
		if (escritorio) void juego.seguir().catch(console.error);
	});
	$effect(() => {
		const { numero } = data;
		if (escritorio) untrack(() => void abrir(numero));
	});

	/** Haberla ejecutado, o pasado sus pruebas, se le cuenta al núcleo. */
	function apuntada(informe: InformeEtapa): InformeEtapa {
		void taller.registrar(informe.apunte);
		return informe;
	}

	const ejecutar = async (codigo: string, escrito: string) =>
		apuntada(await ejecutarEtapa(etapa?.id ?? '', codigo, escrito)).informe;
</script>

<svelte:head>
	<title>Etapa {data.numero}. {etapa ? sinMarcas(etapa.titulo) : ''} Taller. Revientacajas</title>
</svelte:head>

<Barra
	titulo="Etapa {data.numero}"
	detalle={etapa ? sinMarcas(etapa.titulo) : 'Taller'}
	monedas={escritorio ? juego.vista?.monedas : undefined}
>
	{#if escritorio}<Indicador />{/if}
	<a class="boton boton--secundario" href="/taller"><Icono nombre="atras" />Volver al taller</a>
</Barra>

<main id="contenido">
	{#if !escritorio}
		<SoloEscritorio />
	{:else if error}
		<Problema titulo="No se ha podido abrir esta etapa">
			<p>{error}</p>
			{#snippet botones()}
				<button class="boton boton--principal" onclick={() => void abrir(data.numero)}>
					Volver a intentarlo
				</button>
			{/snippet}
		</Problema>
	{:else if etapa && trabajo}
		{@const { id, con_azar, con_pruebas, numero } = etapa}
		{@const que = `la etapa ${String(numero).padStart(2, '0')}`}
		<p>
			Es una copia de <code>examples/{id}.rs</code>: cambia lo que quieras, y si se estropea, «Restaurar el
			original».
			{#if con_azar}
				<Texto
					texto="Lleva al final un módulo `azar` que hace de `rand`: así se compila sin descargar nada."
				/>
			{/if}
		</p>
		{#key trabajo}
			<Encargos {etapa} {trabajo} {que} {ejecutar}>
				<Programa
					{trabajo}
					{que}
					quien="La etapa"
					ejecutar={([archivo], escrito) => ejecutar(archivo?.codigo ?? '', escrito)}
					probar={con_pruebas
						? async ([archivo]) => apuntada(await probarEtapa(id, archivo?.codigo ?? ''))
						: undefined}
					botones={{ ejecutar: 'Ejecutar la etapa', probar: 'Pasar las pruebas' }}
				/>
			</Encargos>
		{/key}
		<nav aria-label="Otras etapas">
			{#if numero > 1}<a href="/taller/etapa/{numero - 1}">Etapa {numero - 1}</a>{/if}
			{#if numero < 14}<a href="/taller/etapa/{numero + 1}">Etapa {numero + 1}</a>{/if}
		</nav>
	{:else}
		<p role="status">Abriendo la etapa…</p>
	{/if}
</main>

<style>
	main {
		max-width: 96rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	main > p {
		margin: 0 0 var(--esp-4);
	}
	/* Hay etapas de 600 líneas: el editor se desplaza por dentro, y los botones y el resultado quedan a la vista. */
	main :global(.cm-editor) {
		max-height: min(70vh, 44rem);
	}
	main :global(.cm-scroller) {
		overflow: auto;
	}
	nav {
		display: flex;
		justify-content: space-between;
		margin-top: var(--esp-6);
	}
	nav a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
	}
</style>
