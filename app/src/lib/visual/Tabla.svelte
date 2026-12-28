<script lang="ts">
	// La lámina como tabla (plan 4.7.4): una fila por paso y una columna por variable. Dice lo mismo que el dibujo,
	// sin dibujo: las casillas las escribe el motor, a partir de la memoria de cada paso.
	import type { GuionResuelto } from '#lib/nucleo/laminas.ts';
	import Texto from '#lib/texto/Texto.svelte';

	interface Props {
		guion: GuionResuelto;
		/** El paso en el que está la manivela. */
		paso: number;
		ir: (paso: number) => void;
	}

	let { guion, paso, ir }: Props = $props();

	/** Lo que escribe el motor en una casilla sin nada. */
	const NADA = '—';
	/** Una columna entera vacía no dice nada: solo quita sitio. */
	const conConsigna = $derived(guion.pasos.some((p) => p.tabla.consigna !== NADA));
	const conPases = $derived(guion.pasos.some((p) => p.tabla.pases !== NADA));
	const conTalleres = $derived(guion.pasos.some((p) => p.tabla.talleres !== NADA));
</script>

<!-- Con muchas variables no cabe: se desplaza de lado, y para eso tiene que poder recibir el foco. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div role="region" aria-label="La lámina como tabla" tabindex="0">
	<table>
		<caption class="solo-lector">Qué hay en la memoria después de la línea de cada paso</caption>
		<thead>
			<tr>
				<th scope="col">Paso</th>
				<th scope="col">Línea</th>
				{#each guion.columnas as columna (columna)}<th scope="col"><code translate="no">{columna}</code></th>{/each}
				{#if conConsigna}<th scope="col">Consigna</th>{/if}
				{#if conPases}<th scope="col">Pases</th>{/if}
				{#if conTalleres}<th scope="col">Entra y sale</th>{/if}
				<th scope="col" class="larga">Qué pasa</th>
			</tr>
		</thead>
		<tbody>
			{#each guion.pasos as p (p.numero)}
				<tr
					aria-current={p.numero === paso ? 'step' : undefined}
					class={{ error: p.error, despues: p.despues_del_error }}
				>
					<th scope="row">
						<button type="button" onclick={() => ir(p.numero)} aria-label="Ir al paso {p.numero}">{p.numero}</button>
					</th>
					<td>{p.linea}</td>
					{#each p.tabla.casillas as casilla, i (i)}<td>{casilla}</td>{/each}
					{#if conConsigna}<td>{p.tabla.consigna}</td>{/if}
					{#if conPases}<td>{p.tabla.pases}</td>{/if}
					{#if conTalleres}<td><Texto texto={p.tabla.talleres} /></td>{/if}
					<td class="larga">
						{#if p.despues_del_error}<strong>Lo que vendría después:</strong>{/if}
						<Texto texto={p.narracion} />
						{#if p.hipotesis}
							<strong>{p.otra_vez ? 'En otra ejecución:' : 'Hipótesis, no pasa:'}</strong> <Texto texto={p.hipotesis} />
						{/if}
					</td>
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	div {
		overflow-x: auto;
		border: 1px solid color-mix(in srgb, var(--borde) 40%, transparent);
		border-radius: 12px;
		background: var(--pizarra);
	}
	table {
		width: 100%;
		border-collapse: collapse;
		font-size: 1rem;
		font-variant-numeric: tabular-nums;
	}
	:is(th, td) {
		min-width: 4rem;
		padding: var(--esp-2) var(--esp-3);
		border-bottom: 1px solid color-mix(in srgb, var(--borde) 30%, transparent);
		text-align: left;
		vertical-align: top;
		hyphens: manual;
	}
	tbody tr:last-child > * {
		border-bottom: 0;
	}
	thead th {
		color: var(--texto-tenue);
		font-size: 0.875rem;
		white-space: nowrap;
	}
	td:not(:nth-child(2)) {
		min-width: 9rem;
	}
	.larga {
		min-width: 18rem;
	}
	/* El paso de la manivela, como la línea actual del código. */
	[aria-current] {
		border: var(--borde-elegido, 0);
		background: var(--linea-actual);
		box-shadow: inset 4px 0 0 var(--laton);
	}
	.error td {
		color: var(--error);
	}
	.despues td {
		color: var(--texto-tenue);
	}
	button {
		min-width: var(--zona-pulsable);
		min-height: 2rem;
		border: 1px solid var(--borde);
		border-radius: 6px;
		background: var(--esmalte-alto);
		font-weight: 700;
		cursor: pointer;
	}
</style>
