<script lang="ts">
	// La tabla de traza de las láminas sin memoria (L04): una fila cada vez que cambia una variable o se imprime
	// algo. Se va rellenando con la manivela, como se haría a mano.
	import type { GuionResuelto, PasoGuion } from '#lib/nucleo/laminas.ts';

	let { guion, paso }: { guion: GuionResuelto; paso: number } = $props();

	/** Lo que escribe el motor en una casilla sin nada. */
	const NADA = '—';
	const imprime = (p: PasoGuion, antes: PasoGuion | undefined) =>
		p.terminal.slice(antes?.terminal.length ?? 0).join('\n');
	const filas = $derived(
		guion.pasos
			.map((p, i) => ({ p, antes: guion.pasos[i - 1], sale: imprime(p, guion.pasos[i - 1]) }))
			.filter(
				({ p, antes, sale }) =>
					sale !== '' || p.tabla.casillas.some((c, i) => c !== NADA && c !== (antes?.tabla.casillas[i] ?? NADA))
			)
	);
	const conSalida = $derived(filas.some((f) => f.sale !== ''));
	/** La última que ya se ha rellenado: la del paso en el que se está. */
	const ultima = $derived(filas.findLast((f) => f.p.numero <= paso)?.p.numero);
</script>

{#if filas.length > 0}
	<!-- Con muchas variables no cabe: se desplaza de lado, y para eso tiene que poder recibir el foco. -->
	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<div role="region" aria-label="Tabla de traza" tabindex="0">
		<table>
			<caption>Tabla de traza</caption>
			<thead>
				<tr>
					<th scope="col">Línea</th>
					{#each guion.columnas as columna (columna)}<th scope="col"><code translate="no">{columna}</code></th>{/each}
					{#if conSalida}<th scope="col">Imprime</th>{/if}
				</tr>
			</thead>
			<tbody>
				{#each filas as { p, sale } (p.numero)}
					{@const falta = p.numero > paso}
					<tr class={{ actual: p.numero === ultima }} aria-hidden={falta || undefined}>
						<th scope="row">{falta ? ' ' : p.linea}</th>
						{#each p.tabla.casillas as casilla, i (i)}<td><code>{falta ? '' : casilla}</code></td>{/each}
						{#if conSalida}<td><code>{falta ? '' : sale}</code></td>{/if}
					</tr>
				{/each}
			</tbody>
		</table>
	</div>
{/if}

<style>
	div {
		overflow-x: auto;
	}
	table {
		border-collapse: collapse;
		font-size: 0.9375rem;
		font-variant-numeric: tabular-nums;
	}
	caption {
		padding-bottom: var(--esp-1);
		font-size: 0.875rem;
		font-weight: 600;
		text-align: left;
	}
	:is(th, td) {
		height: 1.9rem;
		min-width: 4rem;
		padding: 2px var(--esp-3);
		border: 1px solid color-mix(in srgb, var(--borde) 45%, transparent);
		text-align: left;
		white-space: pre;
	}
	thead th {
		color: var(--texto-tenue);
		font-size: 0.875rem;
	}
	.actual > * {
		background: var(--linea-actual);
	}
	.actual > :first-child {
		box-shadow: inset 4px 0 0 var(--laton);
	}
</style>
