<script lang="ts">
	// T10, la traza: una tabla con una fila por línea y una columna por variable. Se rellena casilla a casilla, y
	// cada una se corrige aparte.
	import Icono from '#lib/interfaz/Icono.svelte';
	import type { PropsDeReto } from './tipos.ts';

	let { cuerpo, resuelto, alCambiar }: PropsDeReto<'Traza'> = $props();

	/** Lo puesto en cada casilla: primero la línea y después la columna. */
	let casillas = $state<string[][]>([]);
	const puesto = (fila: number, columna: number) => casillas[fila]?.[columna] ?? '';

	const todas = $derived(
		cuerpo.lineas.map((_, f) => cuerpo.columnas.map((_, c) => puesto(f, c).trim()))
	);
	const vacias = $derived(todas.flat().filter((valor) => !valor).length);
	const total = $derived(cuerpo.lineas.length * cuerpo.columnas.length);
	/** En la traza de propiedad no se escribe un valor: se elige un estado («dueño», «movido»...). */
	const conEstados = $derived(cuerpo.estados.length > 0);
	const buenas = $derived.by(() => {
		const buena = resuelto?.explicacion.soluciones[0]?.respuesta;
		return buena?.tipo === 'Casillas' ? buena.valores : undefined;
	});

	$effect(() => {
		alCambiar({
			respuesta: vacias === 0 ? { tipo: 'Casillas', valores: todas } : undefined,
			falta:
				vacias === 1 ? 'Rellena la casilla que falta' : `Rellena las ${vacias} casillas que faltan`,
			empezada: vacias < total
		});
	});

	/** En un bucle, la misma línea sale una vez por vuelta: se dice cuál es, o habría dos filas iguales. */
	const filas = $derived(
		cuerpo.lineas.map((linea, f) => {
			const vuelta = cuerpo.lineas.slice(0, f + 1).filter((l) => l === linea).length;
			const seRepite = cuerpo.lineas.filter((l) => l === linea).length > 1;
			return { linea, vez: seRepite ? `, vez ${vuelta}` : '' };
		})
	);

	function poner(fila: number, columna: number, valor: string) {
		const nuevas = todas.map((f) => [...f]);
		nuevas[fila]![columna] = valor;
		casillas = nuevas;
	}

	let tabla: HTMLTableElement;

	/** Las flechas arriba y abajo cambian de línea; Intro pasa a la casilla siguiente. */
	function tecla(e: KeyboardEvent, fila: number, columna: number) {
		const campos = [...tabla.querySelectorAll<HTMLElement>('input, select')];
		const aqui = fila * cuerpo.columnas.length + columna;
		const pasos = { ArrowDown: cuerpo.columnas.length, ArrowUp: -cuerpo.columnas.length };
		// En un desplegable, las flechas eligen.
		const paso = conEstados ? undefined : pasos[e.key as keyof typeof pasos];
		const siguiente = e.key === 'Enter' && !e.ctrlKey && !e.metaKey ? 1 : paso;
		if (siguiente === undefined) return;
		e.preventDefault();
		campos[aqui + siguiente]?.focus();
	}
</script>

{#if !resuelto}
	<p class="ayuda">
		{#if conEstados}
			Elige cómo está cada variable <strong>después</strong> de cada línea. Si todavía no existe, elige la raya:
			<code>—</code>
		{:else}
			Escribe lo que vale cada variable <strong>después</strong> de cada línea. Si todavía no existe, pon un guion:
			<code>-</code>
		{/if}
	</p>
{/if}
<div class="marco">
	<table bind:this={tabla}>
		<thead>
			<tr>
				<th scope="col">Tras la línea</th>
				{#each cuerpo.columnas as columna (columna)}
					<th scope="col" translate="no"><code>{columna}</code></th>
				{/each}
			</tr>
		</thead>
		<tbody>
			{#each filas as { linea, vez }, f (f)}
				<tr>
					<th scope="row">{linea}{vez}</th>
					{#each cuerpo.columnas as columna, c (columna)}
						{@const parte = resuelto?.explicacion.partes[f * cuerpo.columnas.length + c]}
						{@const bien = parte?.estado === 'Bien'}
						{@const nombre = `${columna}, tras la línea ${linea}${vez}`}
						<td class={resuelto && parte && (bien ? 'bien' : 'mal')}>
							{#if buenas}
								<!-- Sin haber contestado no hay nada que corregir: solo se enseña la tabla buena. -->
								{#if parte && !bien}
									<s translate="no">{puesto(f, c)}</s>
									<Icono nombre="error" tam={18} /><span class="solo-lector"> (no era eso). Era: </span>
								{/if}
								<strong translate="no">{buenas[f]?.[c]}</strong>
								{#if bien}<Icono nombre="exito" tam={18} /><span class="solo-lector"> (bien)</span>{/if}
							{:else if conEstados}
								<select
									class="campo"
									aria-label={nombre}
									value={puesto(f, c)}
									onchange={(e) => poner(f, c, e.currentTarget.value)}
									onkeydown={(e) => tecla(e, f, c)}
								>
									<option value="" disabled>…</option>
									{#each cuerpo.estados as estado (estado)}<option>{estado}</option>{/each}
								</select>
							{:else}
								<input
									class="campo"
									type="text"
									aria-label={nombre}
									value={puesto(f, c)}
									oninput={(e) => poner(f, c, e.currentTarget.value)}
									onkeydown={(e) => tecla(e, f, c)}
									autocomplete="off"
									autocapitalize="off"
									spellcheck="false"
									translate="no"
								/>
							{/if}
						</td>
					{/each}
				</tr>
			{/each}
		</tbody>
	</table>
</div>

<style>
	.ayuda {
		margin: 0 0 var(--esp-3);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.marco {
		overflow-x: auto;
	}
	table {
		border-collapse: collapse;
		font-variant-numeric: tabular-nums;
	}
	th,
	td {
		padding: var(--esp-1) var(--esp-2);
		border-bottom: 1px solid var(--borde);
		text-align: left;
	}
	thead th {
		font-size: 1rem;
	}
	tbody th {
		color: var(--texto-tenue);
		text-align: center;
	}
	td {
		font-family: var(--fuente-codigo);
	}
	input {
		width: 6.5rem;
	}
	/* Tan ancho como lo elegido, y no como «pase de visita»: así caben dos o tres columnas en un móvil. Donde no
	   existe `field-sizing`, la tabla se desplaza de lado. */
	select {
		field-sizing: content;
		min-width: 6rem;
	}
	@media (max-width: 640px) {
		th,
		td {
			padding-inline: var(--esp-1);
		}
		select {
			padding-inline-start: var(--esp-2);
		}
	}
	.bien :global(svg) {
		color: var(--exito);
	}
	.mal :global(svg) {
		color: var(--error);
	}
	s {
		color: var(--texto-tenue);
	}
</style>
