<script lang="ts">
	// El plan del Jefe (P07, plan 4.5.3): la mini-lección de antes de las cajas, por páginas. Se avanza a mano,
	// se puede saltar y se puede volver a leer cuando se quiera. Las dos preguntas del final van sin las páginas
	// de antes delante: así se practica el acordarse.
	import { tick } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import Pregunta from '#lib/cerradura/Pregunta.svelte';
	import { esAtajo } from '#lib/cerradura/teclas.ts';
	import { planEnElDiario } from '#lib/diario/pantallas.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import { leido } from '#lib/estado/lecturas.ts';
	import Barra from '#lib/interfaz/Barra.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Pausa from '#lib/interfaz/Pausa.svelte';
	import Problema from '#lib/interfaz/Problema.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import Bloque from '#lib/plan/Bloque.svelte';
	import { fueraDelJuego } from '#lib/resumen/fuera.ts';
	import { rutaDelPlan, rutaDeParada, rutaDeRueda } from '#lib/rutas.ts';
	import { bloquesQueTocan } from '#lib/texto/facil.svelte.ts';
	import Decorado from './Decorado.svelte';

	let { data }: { data: { parada: Parada } } = $props();

	let enPausa = $state(false);
	let titulo = $state<HTMLElement>();
	let copiada = $state('');
	/** Las preguntas del final que ya están bien. */
	let acertadas = $state.raw<ReadonlySet<string>>(new Set());

	const parada = $derived(juego.vista?.paradas.find((p) => p.parada === data.parada));
	const distrito = $derived(juego.indice?.distritos.find((d) => d.parada === data.parada));
	const plan = $derived(distrito && juego.motor.plan_del_jefe(distrito.id));
	const total = $derived(plan ? plan.pantallas.length + plan.sin_chuleta.length : 0);
	/** La página va en la dirección: al recargar se sigue donde se estaba. */
	const cual = $derived(
		Math.min(Math.max(1, Number(page.url.searchParams.get('pagina')) || 1), Math.max(1, total))
	);
	const enElDiario = planEnElDiario(() => ({ parada: data.parada, plan, pagina: cual }));
	const pantalla = $derived(plan?.pantallas[cual - 1]);
	const bloques = $derived(distrito && pantalla ? bloquesQueTocan(pantalla.bloques, distrito.id, cual - 1) : []);
	const sinChuleta = $derived(plan?.sin_chuleta[cual - 1 - plan.pantallas.length]);
	const ultima = $derived(cual === total);
	/** Las preguntas y las láminas ponen dos cosas a la vez, una al lado de otra. */
	const ancha = $derived(!!sinChuleta || !!pantalla?.bloques.some((b) => ['Pregunta', 'Lamina'].includes(b.tipo)));

	/** La caja con la que se sigue: la que hay a medias o la primera que se pueda abrir. */
	const caja = $derived(
		juego.vista?.cajas.find(
			(c) => c.parada === data.parada && ['AMedias', 'Disponible'].includes(c.acceso)
		)
	);
	/** El plan se puede volver a leer a mitad de la parada, y también con todo hecho. */
	const loSiguiente = $derived.by(() => {
		if (!caja) return 'Volver a la parada';
		const cosa = data.parada === 'banco' ? 'fase' : 'caja';
		if (caja.acceso === 'AMedias') return `Seguir en la ${cosa}`;
		const primera = juego.vista?.cajas.find((c) => c.parada === data.parada);
		return `Empezar la ${primera?.id === caja.id ? 'primera' : 'siguiente'} ${cosa}`;
	});
	const adonde = $derived(caja ? rutaDeRueda(caja) : rutaDeParada(data.parada));
	/** En las paradas 14 y 15, lo que se lanza son las pruebas de la etapa. */
	const orden = $derived(
		plan?.etapa &&
			(fueraDelJuego(data.parada)?.etapas.find((e) => e.nombre === plan.etapa)?.orden ??
				`cargo run --example ${plan.etapa}`)
	);
	const libro = $derived(juego.indice?.libro.filter((s) => plan?.libro.includes(s.id)) ?? []);

	async function ir(pagina: number) {
		if (pagina < 1 || pagina > total) return;
		await goto(`${rutaDelPlan(data.parada)}?pagina=${pagina}`, { replace: true, reset: false });
		await tick();
		scrollTo({ top: 0 });
		titulo?.focus({ preventScroll: true });
	}

	function tecla(e: KeyboardEvent) {
		if (!esAtajo(e)) return;
		if (e.key === 'Escape') enPausa = true;
		else {
			// En la lámina, las flechas mueven la manivela; en unas opciones, cambian de opción.
			const donde = e.target instanceof Element ? e.target : null;
			if (donde?.closest('.lamina, input, [role="region"], pre')) return;
			if (e.key === 'ArrowRight') void ir(cual + 1);
			else if (e.key === 'ArrowLeft') void ir(cual - 1);
			else return;
		}
		e.preventDefault();
	}

	function contestada(reto: string, bien: boolean) {
		enElDiario.contestada(reto, bien);
		if (!bien || !plan || acertadas.has(reto)) return;
		acertadas = new Set([...acertadas, reto]);
		if (!plan.sin_chuleta.every((r) => acertadas.has(r))) return;
		void juego
			.jugar({
				tipo: 'RegistrarExploracion',
				exploracion: { tipo: 'PlanSinChuleta', parada: data.parada }
			})
			.catch(console.error);
	}

	// Llegar a la última página es haberlo leído.
	let leidoYa = false;
	$effect(() => {
		if (!plan || !ultima || leidoYa) return;
		leidoYa = true;
		leido({ tipo: 'PlanDelJefe', parada: data.parada });
	});

	async function copiar(texto: string) {
		try {
			await navigator.clipboard.writeText(texto);
			copiada = 'Orden copiada.';
		} catch {
			copiada = 'No se ha podido copiar. Puedes seleccionarla y copiarla a mano.';
		}
	}
</script>

<svelte:window onkeydown={tecla} />

<svelte:head>
	<title>El plan del Jefe. {parada?.nombre ?? ''}. Revientacajas</title>
</svelte:head>

<Barra titulo="El plan del Jefe" detalle={parada?.nombre}>
	<button class="boton boton--secundario" onclick={() => (enPausa = true)}>
		<Icono nombre="pausa" />Pausa
	</button>
</Barra>

<main id="contenido">
	{#if !plan}
		<Problema titulo="Esta parada todavía no tiene plan">
			<p>Puedes ir directamente a sus cajas.</p>
			{#snippet botones()}<a class="boton boton--principal" href={adonde}>Seguir</a>{/snippet}
		</Problema>
	{:else}
		<Decorado parada={data.parada} ancho={ancha} />
		{#key cual}
			<div class={['pagina', { ancha }]}>
				<h2 bind:this={titulo} tabindex="-1">{pantalla?.titulo ?? 'Sin chuleta'}</h2>
				{#if pantalla}
					{#each bloques as { bloque, clave } (clave)}
						<Bloque {bloque} alContestar={enElDiario.contestada} />
					{/each}
				{:else if sinChuleta}
					<p>Lo de antes ya no está delante, a propósito. Si no te sale, no pasa nada: se explica.</p>
					<Pregunta id={sinChuleta} alContestar={(bien) => contestada(sinChuleta, bien)} />
				{/if}
				{#if ultima}
					<section class="fuera" aria-labelledby="titulo-fuera">
						<h3 id="titulo-fuera">Para seguir por tu cuenta</h3>
						<ul>
							{#each libro as seccion (seccion.id)}
								<li>
									<a href={seccion.es} target="_blank" rel="external noopener">
										Leer más en el Libro: {seccion.id}
										{seccion.titulo}<span class="solo-lector"> (se abre en otra pestaña)</span></a
									>
								</li>
							{/each}
							{#if orden}
								<li>
									Para verlo en un programa completo, con Rust instalado:
									<span class="orden">
										<code translate="no">{orden}</code>
										<button class="boton boton--secundario" onclick={() => void copiar(orden)}>
											Copiar orden
										</button>
									</span>
									<span role="status">{copiada}</span>
								</li>
							{/if}
						</ul>
					</section>
				{/if}
			</div>
		{/key}

		<nav aria-label="Páginas del plan">
			<button class="boton boton--secundario" disabled={cual === 1} onclick={() => void ir(cual - 1)}>
				<Icono nombre="atras" />Anterior
			</button>
			<span>Página {cual} de {total}</span>
			{#if ultima}
				<a class="boton boton--principal" href={adonde}>{loSiguiente}</a>
			{:else}
				<button class="boton boton--principal" onclick={() => void ir(cual + 1)}>
					Siguiente<Icono nombre="adelante" />
				</button>
				<a class="saltar-plan" href={adonde} onclick={enElDiario.saltar}>Saltar el plan</a>
			{/if}
		</nav>
	{/if}
</main>

<Pausa
	bind:abierta={enPausa}
	titulo={parada?.nombre ?? ''}
	donde="El plan del Jefe. Página {cual} de {total}."
	seguir="Seguir leyendo"
/>

<style>
	main {
		max-width: 96rem;
		margin-inline: auto;
		padding: var(--esp-5);
	}
	.pagina {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-5);
		max-width: 50rem;
		margin-inline: auto;
	}
	.ancha {
		max-width: none;
	}
	h2 {
		margin: 0;
		font-size: 1.75rem;
	}
	h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.125rem;
	}
	p {
		margin: 0;
	}
	ul {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding-left: 1.25rem;
	}
	.fuera {
		padding-top: var(--esp-5);
		border-top: 1px solid var(--borde);
	}
	.orden {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3);
		margin-top: var(--esp-1);
	}
	.orden code {
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
	}
	nav {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-3) var(--esp-4);
		max-width: 50rem;
		margin: var(--esp-6) auto 0;
	}
	nav span {
		font-variant-numeric: tabular-nums;
	}
	.saltar-plan {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		margin-left: auto;
	}
	@media (max-width: 599px) {
		main {
			padding: var(--esp-4) var(--esp-3);
		}
		h2 {
			font-size: 1.5rem;
		}
	}
</style>
