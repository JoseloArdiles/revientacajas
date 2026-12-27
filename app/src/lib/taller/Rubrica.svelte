<script lang="ts">
	// La rúbrica del proyecto final (plan 2.8 y canon K38): cinco criterios, cada uno en latón, plata o pan de oro. El
	// taller mide y el núcleo pone los metales. No bloquea nada ni se compara con nadie: dice qué falta para el siguiente,
	// y se puede medir las veces que se quiera.
	import { METALES } from '#lib/expediente/insignias.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { Rubrica } from '#lib/nucleo/motor.ts';
	import type { InformeProyecto } from '#lib/taller.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { minuscula } from '#lib/textos.ts';
	import { CRITERIOS, ESCALONES, loMedido } from './rubrica.ts';

	interface Props {
		/** La última que ha dado el núcleo, con lo que midió el taller. Sin ella, todavía no se ha medido nada. */
		medido?: { rubrica: Rubrica; informe: InformeProyecto };
		/** Se está compilando algo, o el taller no está listo. */
		ocupado: boolean;
		alMedir: () => void;
	}
	let { medido, ocupado, alMedir }: Props = $props();
</script>

<section aria-labelledby="titulo-rubrica">
	<h2 id="titulo-rubrica">La rúbrica del proyecto</h2>
	<p>
		Cinco criterios, cada uno en latón, plata o pan de oro. No es una nota ni cierra nada: sirve para saber qué se puede
		pulir. Puedes cambiar el código y medirlo otra vez.
	</p>
	<button
		class="boton boton--secundario"
		aria-disabled={ocupado}
		onclick={() => {
			if (!ocupado) alMedir();
		}}
	>
		{medido ? 'Medir otra vez' : 'Medir el proyecto'}
	</button>

	{#if medido}
		{@const { rubrica, informe } = medido}
		{@const { medidas, chapuzas, detalles } = informe}
		{#if rubrica.orfebre}
			<p class="orfebre"><Icono nombre="insignia" /><strong>Trabajo de orfebre.</strong> No queda nada por pulir.</p>
		{/if}
		<ul class="criterios">
			{#each rubrica.notas as { criterio, metal, falta } (criterio)}
				{@const llega = ESCALONES.findIndex((e) => e === metal)}
				<li>
					<h3>
						{CRITERIOS[criterio].nombre}
						<span class="metal {metal ?? 'ninguno'}">
							<span class="marca" aria-hidden="true"></span>{metal ? METALES[metal] : 'Todavía sin metal'}
						</span>
					</h3>
					<ol>
						{#each ESCALONES as escalon, i (escalon)}
							<li class={{ hecho: i <= llega }}>
								<Icono nombre={i <= llega ? 'exito' : 'adelante'} tam={20} />
								<span>
									<strong>{METALES[escalon]}{i <= llega ? '' : ' (pendiente)'}:</strong>
									<Texto texto={CRITERIOS[criterio].pide[escalon]} />
								</span>
							</li>
						{/each}
					</ol>
					{#if medidas}
						<p class="medido"><Texto texto={loMedido(criterio, medidas, chapuzas).join(' ')} /></p>
					{/if}
					{#if falta}
						<p>
							<strong>
								Para {ESCALONES[llega + 1] === 'plata' ? 'la' : 'el'}
								{minuscula(METALES[ESCALONES[llega + 1] ?? 'pan_de_oro'])}:
							</strong>
							<Texto texto={minuscula(falta)} />
						</p>
					{/if}
				</li>
			{/each}
		</ul>
		{#if detalles.length > 0}
			<h3>Dónde mirar</h3>
			<ul class="detalles">
				{#each detalles as detalle, i (i)}<li><Texto texto={detalle} /></li>{/each}
			</ul>
		{/if}
		{#if chapuzas.length > 0}
			<details>
				<summary>Las chapuzas del Palanca, una por una</summary>
				<p>El Palanca ha estropeado tu cerradura de varias maneras. Tus pruebas tendrían que notarlo.</p>
				<ul class="detalles">
					{#each chapuzas as { nombre, descubierta, por }, i (i)}
						<li>
							<Texto texto={nombre} />:
							{#if descubierta}la descubre {#if por}<code translate="no">{por}</code>{:else}tu ensayo{/if}.{:else}<strong
									>no la descubre ninguna prueba</strong
								>.{/if}
						</li>
					{/each}
				</ul>
			</details>
		{/if}
	{/if}
</section>

<style>
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-4);
		justify-items: start;
		padding: var(--esp-4) var(--esp-5) var(--esp-5);
		border-radius: var(--radio-ficha);
		background: var(--esmalte-alto);
		box-shadow: var(--relieve-1);
	}
	section > :global(*) {
		max-width: 100%;
	}
	h2,
	h3,
	p,
	ul,
	ol {
		margin: 0;
	}
	h2 {
		font-size: 1.375rem;
	}
	h3 {
		font-size: 1.125rem;
	}
	.criterios {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
		gap: var(--esp-4);
		width: 100%;
		padding: 0;
		list-style: none;
	}
	.criterios > li {
		display: grid;
		align-content: start;
		gap: var(--esp-2);
		padding: var(--esp-4);
		border: 1px solid var(--borde);
		border-radius: var(--radio-campo);
		background: var(--esmalte);
	}
	.criterios h3 {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-1) var(--esp-3);
	}
	/* El metal se lee; la marca de al lado solo lo adorna. */
	.metal {
		display: inline-flex;
		align-items: center;
		gap: var(--esp-2);
		font-family: var(--fuente-texto);
		font-size: 1rem;
		font-weight: 600;
	}
	.marca {
		width: 1.125rem;
		height: 1.125rem;
		border: 1px solid rgb(0 0 0 / 0.45);
		border-radius: 50%;
		background: var(--tono, transparent);
		box-shadow: inset 0 1px 1px rgb(255 255 255 / 0.55);
	}
	.laton {
		--tono: linear-gradient(150deg, var(--metal-claro), var(--metal-medio));
	}
	.plata {
		--tono: linear-gradient(150deg, #f4f7f6, #8d9a96);
	}
	.pan_de_oro {
		--tono: linear-gradient(150deg, #fff0bd, var(--pan-de-oro) 55%, #94711c);
	}
	.ninguno {
		color: var(--texto-tenue);
	}
	.ninguno .marca {
		border-style: dashed;
		border-color: currentColor;
		box-shadow: none;
	}
	ol {
		display: grid;
		gap: var(--esp-1);
		padding: 0;
		list-style: none;
	}
	ol li {
		display: flex;
		gap: var(--esp-2);
		color: var(--texto-tenue);
	}
	ol li > :global(svg) {
		flex: none;
		margin-top: 3px;
	}
	ol .hecho {
		color: var(--texto);
	}
	ol .hecho > :global(svg) {
		color: var(--exito);
	}
	.medido {
		padding-top: var(--esp-2);
		border-top: 1px solid var(--borde);
	}
	.orfebre {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		font-size: 1.25rem;
	}
	.orfebre > :global(svg) {
		color: var(--laton);
	}
	.detalles {
		display: grid;
		gap: var(--esp-2);
		padding-left: 1.5rem;
	}
	details p {
		margin-bottom: var(--esp-3);
	}
	summary {
		min-height: var(--zona-pulsable);
		align-content: center;
		cursor: pointer;
	}
</style>
