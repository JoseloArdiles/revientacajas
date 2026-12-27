<script lang="ts">
	// «Para practicar fuera del juego» (plan 2.11 y 4.8.2): el programa del repositorio que toca, los ejercicios de
	// Rustlings y el capítulo del Libro. En la web, la etapa se copia como orden; en escritorio la compila el taller.
	import { MODO_CLASICO } from '#lib/enlaces.ts';
	import type { SeccionDelLibro } from '#lib/nucleo/indice.ts';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import { esEscritorio } from '#lib/plataforma.ts';
	import Orden from '#lib/taller/Orden.svelte';
	import {
		codigoDeLaEtapa,
		fueraDelJuego,
		HACE_FALTA_RUST,
		INSTALAR_RUST,
		numeroDeEtapa,
		RUSTLINGS
	} from './fuera.ts';

	interface Props {
		parada: Parada;
		/** Las secciones en las que se basa la parada. */
		libro: readonly SeccionDelLibro[];
	}
	let { parada, libro }: Props = $props();

	const fuera = $derived(fueraDelJuego(parada));
	const enEscritorio = esEscritorio();
</script>

{#snippet otraPestana()}<span class="solo-lector">{' '}(se abre en otra pestaña)</span>{/snippet}

{#if fuera}
	<dl>
		{#if fuera.etapas.length > 0}
			<div>
				<dt>{parada === 'banco' ? 'El juego de terminal, entero' : 'Un programa completo del repositorio'}</dt>
				<dd>
					{#each fuera.etapas as etapa (etapa.nombre)}
						{@const numero = numeroDeEtapa(etapa)}
						<div class="etapa">
							{#if etapa.donde}<p>{etapa.donde}:</p>{/if}
							{#if enEscritorio && numero !== undefined}
								<a class="boton boton--secundario" href="/taller/etapa/{numero}">
									Abrir la etapa {String(numero).padStart(2, '0')} en el taller
								</a>
							{:else}
								<Orden orden={etapa.orden} />
								<a href={codigoDeLaEtapa(etapa)} target="_blank" rel="external noopener">
									Ver el código{#if numero !== undefined}{' '}de la etapa {String(numero).padStart(2, '0')}{/if}{@render otraPestana()}
								</a>
							{/if}
						</div>
					{/each}
					{#if !enEscritorio}
						<p class="nota">
							{HACE_FALTA_RUST}
							<a href={INSTALAR_RUST} target="_blank" rel="external noopener">Cómo se instala{@render otraPestana()}</a>
						</p>
						{#if parada === 'banco'}
							<p class="nota">
								Sin instalar nada:
								<a href={MODO_CLASICO} target="_blank" rel="external">jugarlo en línea{@render otraPestana()}</a>
							</p>
						{/if}
					{/if}
				</dd>
			</div>
		{/if}
		<div>
			<dt>Ejercicios de Rustlings, en inglés</dt>
			<dd>
				<ul>
					{#each fuera.rustlings as carpeta (carpeta)}
						<li>
							<!-- La app de escritorio solo abre las direcciones de su lista, y esta no está. -->
							{#if enEscritorio}
								<span translate="no">{carpeta}</span>
							{:else}
								<a href={RUSTLINGS + carpeta} target="_blank" rel="external noopener">
									<span translate="no">{carpeta}</span>{@render otraPestana()}
								</a>
							{/if}
						</li>
					{/each}
				</ul>
			</dd>
		</div>
		{#if libro.length > 0}
			<div>
				<dt>El Libro de Rust, en español</dt>
				<dd>
					<ul>
						{#each libro as seccion (seccion.id)}
							<li>
								<a href={seccion.es} target="_blank" rel="external noopener">
									{seccion.id}
									{seccion.titulo}{@render otraPestana()}
								</a>
							</li>
						{/each}
					</ul>
				</dd>
			</div>
		{/if}
	</dl>
{/if}

<style>
	dl {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr));
		gap: var(--esp-4) var(--esp-6);
		margin: 0;
	}
	dt {
		font-weight: 600;
	}
	dd {
		min-width: 0;
		margin: var(--esp-1) 0 0;
	}
	.etapa {
		margin-bottom: var(--esp-2);
	}
	p {
		margin: 0;
	}
	.nota {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: 0 var(--esp-5);
		margin: 0;
		padding: 0;
		list-style: none;
	}
	li {
		max-width: none;
	}
	a:not(.boton) {
		display: inline-block;
		min-height: 1.75rem;
		overflow-wrap: anywhere;
	}
</style>
