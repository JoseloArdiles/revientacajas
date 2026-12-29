<script lang="ts">
	// Los atajos de teclado (P31, plan 4.2.6 y 4.11.4), agrupados por dónde funcionan. Se abre con `?` o con F1. Las
	// teclas son las que valen ahora, que se pueden cambiar en Ajustes.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { teclaEn, type Atajo } from '#lib/estado/atajos.ts';
	import { comoSeEscribe, DONDE, OPCIONES, QUE_HACE, type Fija } from './atajos.ts';
	import Dialogo from './Dialogo.svelte';
	import Interruptor from './Interruptor.svelte';
	import { paneles } from './paneles.svelte.ts';
	import Tecla from './Tecla.svelte';

	/** Una línea de la hoja: las teclas, qué hay entre una y la siguiente, y qué hacen. */
	interface Linea {
		teclas: string[][];
		entre: string;
		que: string;
	}

	const deAtajo = (atajo: Atajo): Linea => ({
		teclas: [comoSeEscribe(teclaEn(ajustes.valores.teclas, atajo))],
		entre: '',
		que: QUE_HACE[atajo]
	});
	const deFija = ([teclas, que]: Fija): Linea => ({
		teclas: teclas.map((t) => t.split('+')),
		entre: teclas.includes('Tab') ? 'y' : 'o',
		que
	});

	/** Las seis opciones, con las teclas de serie, son una sola línea: «1 a 6». */
	const seguidas = $derived(OPCIONES.every((o) => !ajustes.valores.teclas[o]));
	const lineasDe = (atajos: readonly (Atajo | Fija)[]): Linea[] =>
		atajos.flatMap((a) => {
			if (typeof a !== 'string') return [deFija(a)];
			if (!seguidas || !OPCIONES.includes(a)) return [deAtajo(a)];
			return a === 'opcion1'
				? [{ teclas: [['1'], ['6']], entre: 'a', que: 'Elegir esa opción, de la primera a la sexta' }]
				: [];
		});
</script>

<Dialogo
	bind:abierto={() => paneles.abierto === 'atajos', (v) => (paneles.abierto = v ? 'atajos' : undefined)}
	titulo="Atajos de teclado"
	ancho="largo"
>
	<div class="interruptor">
		<div>
			<strong id="una-tecla">Atajos de una tecla</strong>
			<p id="una-tecla-ayuda">
				Desactívalos si chocan con tu lector de pantalla o con tu programa de voz. Escape, Intro, las flechas y F1
				funcionan siempre.
			</p>
		</div>
		<Interruptor
			activo={ajustes.valores.atajos}
			aria-labelledby="una-tecla"
			aria-describedby="una-tecla-ayuda"
			alCambiar={(atajos) => ajustes.cambiar({ atajos })}
		/>
	</div>
	<div class="grupos">
		{#each DONDE as { donde, atajos } (donde)}
			<section>
				<h3>{donde}</h3>
				<dl>
					{#each lineasDe(atajos) as { teclas, entre, que } (que)}
						<div>
							<dt>
								{#each teclas as partes, i (i)}
									{#if i > 0}<span>{entre}</span>{/if}
									<Tecla {partes} />
								{/each}
							</dt>
							<dd>{que}</dd>
						</div>
					{/each}
				</dl>
			</section>
		{/each}
	</div>
	{#snippet botones()}
		<a class="boton boton--texto" href="/ajustes/accesibilidad#cambiar-atajos" onclick={() => (paneles.abierto = undefined)}>
			Cambiar los atajos
		</a>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--secundario" onclick={() => (paneles.abierto = undefined)}>
			Cerrar
		</button>
	{/snippet}
</Dialogo>

<style>
	.interruptor {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-2) var(--esp-5);
	}
	.interruptor > div {
		flex: 1 1 18rem;
	}
	p {
		margin: 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.grupos {
		columns: 22rem 2;
		column-gap: var(--esp-6);
	}
	section {
		/* Relleno y no margen: el de la primera de la segunda columna se perdería, y quedarían a distinta altura. */
		padding-top: var(--esp-5);
		break-inside: avoid;
	}
	h3 {
		margin: 0 0 var(--esp-2);
		font-size: 1.125rem;
	}
	dl {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
	}
	dl > div {
		display: grid;
		grid-template-columns: minmax(8.5rem, max-content) minmax(0, 1fr);
		align-items: center;
		gap: var(--esp-3);
	}
	dt {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 6px;
	}
	dd {
		margin: 0;
	}
</style>
