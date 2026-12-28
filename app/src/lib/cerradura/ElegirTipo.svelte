<script lang="ts">
	// T07, elegir el tipo: una tabla con un dato por fila y, en cada una, un desplegable nativo con forma de
	// molde. Cada fila se corrige aparte. Con poco sitio (o con el texto muy grande) las filas pasan a bloques.
	import Icono from '#lib/interfaz/Icono.svelte';
	import Texto from '#lib/texto/Texto.svelte';
	import { contestado } from './contestado.ts';
	import type { PropsDeReto } from './tipos.ts';

	let { cuerpo, resuelto, alCambiar }: PropsDeReto<'ElegirTipo'> = $props();

	const id = $props.id();
	const estado = contestado();
	const { antes } = estado();

	/** Lo elegido en cada fila. Vacío: todavía nada. */
	let elegidos = $state(antes?.tipo === 'Tipos' ? antes.por_fila : []);
	const todos = $derived(cuerpo.filas.map((_, i) => elegidos[i] ?? ''));
	const faltan = $derived(todos.filter((tipo) => !tipo).length);
	/** En capítulos avanzados se elige la firma: `&self`, `&mut self` o `self`. */
	const columna = $derived(cuerpo.firma ? 'Firma' : 'Tipo');
	const falta = $derived.by(() => {
		if (faltan === todos.length) {
			return cuerpo.firma ? 'Elige la firma de cada fila' : 'Elige el tipo de cada dato';
		}
		if (faltan === 1) return cuerpo.firma ? 'Elige la firma que falta' : 'Elige el tipo que falta';
		return cuerpo.firma ? `Elige las ${faltan} firmas que faltan` : `Elige los ${faltan} tipos que faltan`;
	});
	const mejores = $derived.by(() => {
		const buena = resuelto?.explicacion.soluciones[0]?.respuesta;
		return buena?.tipo === 'Tipos' ? buena.por_fila : undefined;
	});

	$effect(() => {
		alCambiar({
			respuesta: faltan === 0 ? { tipo: 'Tipos', por_fila: todos } : undefined,
			falta,
			empezada: faltan < todos.length
		});
	});
</script>

<div class="marco">
	<table>
		<thead>
			<tr>
				<th scope="col">Dato</th>
				<th scope="col">Por ejemplo</th>
				<th scope="col" id="{id}-columna">{columna}</th>
			</tr>
		</thead>
		<tbody>
			{#each cuerpo.filas as fila, i (fila.variable)}
				{@const parte = resuelto?.explicacion.partes[i]}
				{@const mejor = mejores?.[i]}
				<tr class={parte && (parte.estado === 'Mal' ? 'mal' : 'bien')}>
					<th scope="row" id="{id}-{i}"><Texto texto={fila.dato} /></th>
					<td data-que="Por ejemplo"><code translate="no">{fila.valor}</code></td>
					<td>
						{#if mejor === undefined}
							<select
								class="campo"
								aria-labelledby="{id}-columna {id}-{i}"
								bind:value={() => elegidos[i] ?? '', (tipo) => (elegidos[i] = tipo)}
								disabled={estado().dada}
								translate="no"
							>
								<option value="" disabled>Elige…</option>
								{#each cuerpo.opciones as opcion (opcion)}<option>{opcion}</option>{/each}
							</select>
						{:else if !parte}
							<!-- Sin haber contestado no hay nada que corregir: solo se enseña la tabla buena. -->
							<code class="molde" translate="no">{mejor}</code>
						{:else if parte.estado === 'Mal'}
							<span class="elegido">
								<span class="solo-lector">Elegiste </span><s translate="no">{todos[i]}</s>
								<Icono nombre="error" tam={20} />
							</span>
							<span class="era">Era <code class="molde" translate="no">{mejor}</code></span>
						{:else}
							<span class="elegido">
								<code class="molde" translate="no">{todos[i]}</code>
								<Icono nombre="exito" tam={20} /><span class="solo-lector">, bien</span>
							</span>
							{#if parte.estado === 'BienConNota'}
								<span class="era">Vale. Mejor aún, <code translate="no">{mejor}</code></span>
							{/if}
						{/if}
					</td>
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	.marco {
		container-type: inline-size;
	}
	table {
		width: 100%;
		max-width: 46rem;
		border-collapse: collapse;
	}
	th,
	td {
		padding: var(--esp-2) var(--esp-4) var(--esp-2) 0;
		border-bottom: 1px solid var(--borde);
		text-align: left;
	}
	thead th {
		color: var(--texto-tenue);
		font-size: 1rem;
		white-space: nowrap;
	}
	tbody th {
		font-weight: 600;
	}
	td:last-child {
		width: 15rem;
		padding-right: 0;
	}
	/* Un molde: las esquinas de una ficha y el nombre del tipo con la letra del código. */
	select {
		width: 100%;
		min-width: 10rem;
		border-radius: var(--radio-ficha);
		font-family: var(--fuente-codigo);
	}
	.molde {
		padding: 2px var(--esp-2);
		border-radius: var(--radio-ficha);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-weight: 700;
	}
	.elegido {
		display: inline-flex;
		align-items: center;
		gap: var(--esp-2);
		margin-right: var(--esp-3);
	}
	/* Si no cabe al lado, baja entero: el tipo no se queda solo en otra línea. */
	.era {
		display: inline-block;
	}
	.bien :global(svg) {
		color: var(--exito);
	}
	.mal :global(svg) {
		color: var(--error);
	}
	s {
		color: var(--texto-tenue);
		font-family: var(--fuente-codigo);
	}
	/* En `rem`: con el texto al 200 %, un monitor también es estrecho. */
	@container (max-width: 32rem) {
		table,
		tbody,
		tr,
		tbody th,
		td {
			display: block;
		}
		/* La cabecera sigue ahí para el lector de pantalla, sin ocupar sitio. */
		thead {
			display: block;
			position: absolute;
			width: 1px;
			height: 1px;
			overflow: hidden;
			clip-path: inset(50%);
		}
		tr {
			padding: var(--esp-3) 0;
			border-bottom: 1px solid var(--borde);
		}
		tbody th,
		td,
		td:last-child {
			width: auto;
			padding: 0;
			border: 0;
		}
		td[data-que]::before {
			content: attr(data-que) ': ';
			color: var(--texto-tenue);
		}
		td:last-child {
			margin-top: var(--esp-2);
		}
		select {
			min-width: 0;
		}
	}
</style>
