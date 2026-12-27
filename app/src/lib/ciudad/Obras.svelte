<script lang="ts">
	// Las obras de Herrumbre (plan 3.11.4), debajo de la maqueta: cuáles hay, cuáles están pagadas y la ficha de cada una,
	// donde se ve cómo queda y se paga. Se paga aquí y no en el mercado porque aquí es donde se ve.
	import { comoSeJunta, loQueFalta } from '#lib/coleccion/genero.ts';
	import { puesto } from '#lib/coleccion/puesto.svelte.ts';
	import { Tratos } from '#lib/coleccion/tratos.svelte.ts';
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import * as textos from '#lib/textos.ts';
	import Muestra from './Muestra.svelte';
	import { lasObras, QUE_SE_VE } from './obras.ts';

	/** `alPagar`: para verla puesta en la maqueta. */
	let { alPagar }: { alPagar: (parada: Parada) => void } = $props();

	const obras = $derived(lasObras(puesto.trastienda?.cosmeticos));
	const aLaVista = $derived(obras.filter((o) => o.pagada || o.sePuedePagar));
	const pagadas = $derived(obras.filter((o) => o.pagada).length);
	const monedas = $derived(juego.vista?.monedas ?? 0);

	let cual = $state<string>();
	const obra = $derived(obras.find((o) => o.id === cual));
	const falta = $derived(loQueFalta(obra?.precio ?? 0, monedas));
	let abierta = $state(false);
	/** Se pregunta antes de cobrar, si no se ha quitado en Ajustes. */
	let preguntando = $state(false);
	const tratos = new Tratos();

	function ver(id: string) {
		cual = id;
		tratos.error = '';
		preguntando = false;
		abierta = true;
	}
	const pagar = () => (ajustes.valores.confirmarCompras ? (preguntando = true) : void cobrar());

	async function cobrar() {
		if (!obra) return;
		const { id, nombre, parada } = obra;
		const hecho = await tratos.conAviso(
			{ tipo: 'Comprar', cosmetico: id },
			`${nombre}: obra pagada`,
			(v) => `Ya se ve en su edificio. Te ${v.monedas === 1 ? 'queda' : 'quedan'} ${textos.monedas(v.monedas)}.`
		);
		preguntando = false;
		if (!hecho) return;
		abierta = false;
		alPagar(parada);
	}
</script>

{#if obras.length > 0}
	<section aria-labelledby="titulo-obras">
		<h3 id="titulo-obras">Obras de Herrumbre</h3>
		<p>
			<strong>{pagadas} de {textos.cuantos(obras.length, 'obra pagada', 'obras pagadas')}.</strong>
			Cada una arregla algo de su edificio, y se ve en la maqueta.
			{aLaVista.length < obras.length ? 'Las demás salen al llegar a su parada.' : ''}
		</p>
		<ul>
			{#each aLaVista as o (o.id)}
				<li>
					<button class={{ pagada: o.pagada }} onclick={() => ver(o.id)}>
						<span class="dibujo"><Muestra parada={o.parada} obra={o.pagada} /></span>
						<span>
							<strong>{o.nombre}</strong>
							<span class="precio">
								<Icono nombre={o.pagada ? 'exito' : 'moneda'} tam={18} />
								{o.pagada ? 'Pagada' : textos.monedas(o.precio)}
							</span>
						</span>
					</button>
				</li>
			{/each}
		</ul>
	</section>
{/if}

<Dialogo bind:abierto={abierta} titulo={preguntando ? '¿Pagar la obra?' : (obra?.nombre ?? '')} ancho="medio">
	{#if obra && preguntando}
		<p>
			<strong>{obra.nombre}.</strong> Cuesta {textos.monedas(obra.precio)}. Te {monedas - obra.precio === 1
				? 'quedará'
				: 'quedarán'}
			{textos.numero(monedas - obra.precio)}. Una obra pagada se queda en la ciudad: no se devuelve.
		</p>
	{:else if obra}
		<p>{QUE_SE_VE[obra.id]}</p>
		<!-- Lo que se ve en las dos muestras lo acaba de decir el texto. -->
		<div class="muestras" aria-hidden="true">
			<figure style:color-scheme="dark"><Muestra parada={obra.parada} obra /><figcaption>De noche</figcaption></figure>
			<figure style:color-scheme="light"><Muestra parada={obra.parada} obra /><figcaption>De día</figcaption></figure>
		</div>
		{#if obra.pagada}
			<p class="fila"><Icono nombre="exito" tam={22} />Pagada: ya se ve en la ciudad.</p>
		{:else}
			<p class="fila"><Icono nombre="moneda" tam={22} /><strong>{textos.monedas(obra.precio)}</strong></p>
			{#if falta}<p>{falta}. {comoSeJunta(juego.vista!)}.</p>{/if}
		{/if}
	{/if}
	{#if tratos.error}
		<p class="fila error" role="alert"><Icono nombre="error" tam={20} />{tratos.error}</p>
	{/if}
	{#snippet botones()}
		{#if preguntando}
			<button class="boton boton--secundario" onclick={() => (preguntando = false)}>Seguir mirando</button>
			<!-- svelte-ignore a11y_autofocus -->
			<button autofocus class="boton boton--principal" aria-disabled={tratos.ocupado} onclick={() => void cobrar()}>
				Pagar la obra
			</button>
		{:else}
			<button class="boton boton--secundario" onclick={() => (abierta = false)}>Volver a la ciudad</button>
			{#if obra && !obra.pagada && !falta}
				<!-- svelte-ignore a11y_autofocus -->
				<button autofocus class="boton boton--principal" aria-disabled={tratos.ocupado} onclick={pagar}>
					Pagar la obra
				</button>
			{/if}
		{/if}
	{/snippet}
</Dialogo>

<style>
	section {
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
		border-top: 1px solid var(--borde);
	}
	h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.25rem;
	}
	p {
		margin: 0;
	}
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 19rem), 1fr));
		gap: var(--esp-3);
		margin: var(--esp-4) 0 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	li button {
		display: grid;
		grid-template-columns: 5rem minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-3);
		width: 100%;
		height: 100%;
		padding: var(--esp-2) var(--esp-3) var(--esp-2) var(--esp-2);
		border: 0;
		border-radius: var(--radio-ficha);
		background: var(--papel);
		box-shadow: var(--relieve-1);
		color: var(--texto);
		font: inherit;
		text-align: left;
		cursor: pointer;
	}
	li button:hover {
		box-shadow:
			inset 0 0 0 2px var(--laton),
			var(--relieve-1);
	}
	.dibujo {
		height: 4.25rem;
	}
	strong {
		line-height: 1.25;
	}
	li strong {
		display: block;
	}
	.precio,
	.fila {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
	}
	.precio {
		color: var(--texto-tenue);
	}
	.pagada .precio {
		color: var(--exito);
	}
	.fila :global(svg) {
		flex: none;
	}
	.error {
		color: var(--error);
	}
	.muestras {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
		gap: var(--esp-3);
		margin-block: var(--esp-4);
	}
	figure {
		display: grid;
		grid-template-rows: 13rem auto;
		margin: 0;
		padding: var(--esp-3);
		border-radius: var(--radio-ficha);
		background: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 14%);
		box-shadow: var(--grabado);
		color: var(--texto);
	}
	figcaption {
		text-align: center;
	}
	@media (max-width: 599px) {
		section {
			padding-inline: 0;
		}
		figure {
			grid-template-rows: 9rem auto;
		}
	}
</style>
