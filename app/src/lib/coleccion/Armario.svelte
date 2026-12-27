<script lang="ts">
	// Un género de la trastienda: cómo se ve lo que se lleva puesto y, colgado de su varilla, lo que se tiene para
	// cambiarlo. Aquí elegir es ponérselo, y se quita cuando se quiera.
	import type { Snippet } from 'svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import './madera.css';
	import Percha from './Percha.svelte';
	import { puesto } from './puesto.svelte.ts';
	import * as secciones from './secciones.ts';
	import { loLleva, type Tratos } from './tratos.svelte.ts';
	import VistaPrevia from './VistaPrevia.svelte';

	interface Props {
		seccion: secciones.Seccion;
		titulo: string;
		tratos: Tratos;
		/** Lo que se añade debajo de lo que se lleva puesto. */
		children?: Snippet;
	}

	let { seccion, titulo, tratos, children }: Props = $props();

	const id = $props.id();
	/** Lo que hay cuando no se lleva ninguno, si no es una pieza de serie del catálogo. */
	const SIN_NINGUNO: Partial<Record<secciones.SeVe, string>> = {
		marco: 'Ninguno',
		esmalte_interfaz: 'De serie'
	};

	const varias = $derived(seccion.categoria === 'ferro');
	const todas = $derived(
		(puesto.trastienda?.cosmeticos ?? []).filter((c) => c.cosmetico.categoria === seccion.categoria)
	);
	const suyas = $derived(todas.filter((c) => c.tuyo));
	const puestas = $derived(suyas.filter(loLleva));
	const ninguno = $derived(SIN_NINGUNO[seccion.categoria]);
	/** Lo que falta de lo que no se vende, con cómo se consigue. Lo que se vende está en el mercado. */
	const seVende = $derived(todas.some((c) => c.cosmetico.precio !== undefined));
	const faltan = $derived(seVende ? [] : todas.filter((c) => !c.tuyo));

	const cosas = $derived([
		...(ninguno ? [{ id: '', nombre: ninguno, estado: puestas.length === 0 ? 'Puesto' : undefined, tuya: true }] : []),
		...suyas.map((c) => ({
			id: c.cosmetico.id,
			nombre: c.cosmetico.nombre,
			estado: loLleva(c) ? secciones.segun(seccion, 'Puesto', 'Puesta') : undefined,
			tuya: true
		}))
	]);
	const elegidas = $derived(puestas.length > 0 ? puestas.map((c) => c.cosmetico.id) : ['']);
	const nombres = $derived(puestas.map((c) => c.cosmetico.nombre));

	const nombreDeInsignia = (insignia: string | null) =>
		(insignia !== null && juego.motor.estuche().find((i) => i.id === insignia)?.texto?.nombre) || undefined;

	async function elegir(cual: string, marcada: boolean) {
		// Quitarse el marco es dejar el que se lleva; lo demás se cambia por otro.
		const c = suyas.find((c) => c.cosmetico.id === cual) ?? puestas[0];
		if (c) await tratos.poner(c, seccion, cual !== '' && marcada);
	}
</script>

<section class="armario" aria-labelledby="{id}-titulo">
	<div class="puesto">
		<VistaPrevia
			que={seccion.categoria}
			cual={varias ? '' : elegidas[0]!}
			descripcion={varias
				? nombres.length > 0
					? `Ferro, y encima: ${nombres.join(', ')}`
					: 'Ferro, sin nada encima'
				: nombres[0]
					? seccion.vistaPrevia(nombres[0])
					: `${titulo}, como viene de serie`}
		>
			<h2 id="{id}-titulo">{titulo}</h2>
			<p>
				{#if varias}
					{#if nombres.length > 0}Lleva: <strong>{nombres.join(', ')}</strong>.{:else}No lleva nada encima.{/if}
				{:else}
					Llevas {secciones.segun(seccion, 'puesto', 'puesta')}: <strong>{nombres[0] ?? ninguno}</strong>.
				{/if}
			</p>
			{@render children?.()}
		</VistaPrevia>
	</div>
	<div class="pared">
		{#if cosas.length > 0}
			<Percha rotulo={seccion.nombre} que={seccion.categoria} {cosas} {elegidas} {varias} alElegir={elegir} />
		{:else}
			<p class="papel">Todavía no tienes {varias ? 'ningún accesorio' : 'nada de esto'}.</p>
		{/if}
		{#if seVende}
			<p class="papel mas">
				En <a href={secciones.rutaDeSeccion(seccion)}>el mercado del Tuerto</a> hay {cosas.length > 0 ? 'más' : 'dónde elegir'}.
			</p>
		{:else if faltan.length > 0}
			<details class="papel mas">
				<summary>Por conseguir: {faltan.length}</summary>
				<ul>
					{#each faltan as c (c.cosmetico.id)}
						{@const insignia = nombreDeInsignia(c.insignia)}
						<li>
							<strong>{c.cosmetico.nombre}</strong>:
							{#if insignia}con la insignia <a href="/insignias?ver={c.insignia}">{insignia}</a>.{:else}con una insignia
								secreta.{/if}
						</li>
					{/each}
				</ul>
			</details>
		{/if}
	</div>
</section>

<style>
	.armario {
		display: grid;
		grid-template: auto 1fr / minmax(0, 1fr);
		border-radius: var(--radio-puerta) var(--radio-puerta) 6px 6px;
		background: var(--grano), var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	.puesto {
		--columnas: min(12rem, 42%) minmax(0, 1fr);
		padding: var(--esp-4);
	}
	h2,
	p {
		margin: 0;
	}
	h2 {
		font-size: 1.375rem;
		line-height: 1.25;
	}
	.pared {
		padding: var(--esp-5) var(--esp-5) var(--esp-4);
		border-radius: 6px;
		background: linear-gradient(rgb(0 0 0 / 0.42), transparent 4.5rem), var(--tablas), var(--madera);
		box-shadow:
			inset 0 0 0 8px var(--madera),
			inset 0 0 0 9px var(--madera-luz),
			inset 0 0 0 11px var(--madera-sombra),
			inset 0 14px 18px rgb(0 0 0 / 0.45),
			var(--relieve-1);
	}
	.papel {
		width: fit-content;
		padding: 6px 12px;
		border-radius: var(--radio-ficha);
		background: var(--hoja);
		box-shadow:
			0 2px 0 rgb(0 0 0 / 0.34),
			0 8px 12px -8px rgb(0 0 0 / 0.6);
		font-size: 1rem;
		line-height: 1.35;
	}
	.papel a {
		color: var(--laton);
	}
	.mas {
		margin-top: var(--esp-4);
	}
	summary {
		display: list-item;
		align-content: center;
		min-height: calc(var(--zona-pulsable) - 12px);
		font-weight: 600;
		cursor: pointer;
	}
	/* El anillo, por dentro del papel: fuera, sobre la madera, el latón de día no se vería. */
	summary:focus-visible {
		outline-offset: -2px;
	}
	ul {
		display: grid;
		gap: var(--esp-1);
		margin: var(--esp-1) 0 var(--esp-2);
		padding-left: 1.25em;
	}
	/* Solo en su fila y con sitio, de lado: la vista previa a la izquierda, más grande. */
	@container armarios (min-width: 56rem) {
		.armario {
			grid-template: auto / 24rem minmax(0, 1fr);
			border-radius: var(--radio-puerta) 6px 6px var(--radio-puerta);
		}
		.puesto {
			--columnas: minmax(0, 1fr);
		}
	}
	@media (max-width: 599px) {
		.pared {
			padding: var(--esp-4);
		}
		.puesto {
			--columnas: 8.5rem minmax(0, 1fr);
		}
	}
</style>
