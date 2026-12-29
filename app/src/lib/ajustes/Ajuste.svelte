<script lang="ts" generics="T">
	// Una fila de Ajustes: el nombre y una línea de ayuda a la izquierda, y el control a la derecha. En el móvil, el
	// control baja debajo.
	import Interruptor from '#lib/interfaz/Interruptor.svelte';
	import Regulador from '#lib/interfaz/Regulador.svelte';
	import { cambios } from './cambios.svelte.ts';
	import type { Ficha } from './fichas.ts';

	let { ficha }: { ficha: Ficha<T> } = $props();

	const id = $props.id();
	const { control } = $derived(ficha);
	const valor = $derived(ficha.valor());
	const ayuda = $derived(ficha.ayuda?.());
	const descrito = $derived(ayuda ? `${id}-ayuda` : undefined);

	const poner = (nuevo: T) => void cambios.hacer(() => ficha.poner(nuevo));
</script>

<div class="fila">
	<div class="texto">
		{#if control.tipo === 'regulador' || control.tipo === 'lista'}
			<label class="titulo" for={id}>{ficha.titulo}</label>
		{:else}
			<span class="titulo" id="{id}-titulo">{ficha.titulo}</span>
		{/if}
		{#if ayuda}<span class="ayuda" id={descrito}>{ayuda}</span>{/if}
	</div>

	{#if control.tipo === 'teclas'}
		<div class="teclas" role="radiogroup" aria-labelledby="{id}-titulo" aria-describedby={descrito}>
			{#each control.opciones as [opcion, texto] (opcion)}
				<label>
					<input
						type="radio"
						name={id}
						value={opcion}
						checked={valor === opcion}
						onchange={() => poner(opcion)}
					/>
					<span class="bola" aria-hidden="true"></span>{texto}
				</label>
			{/each}
		</div>
	{:else if control.tipo === 'lista'}
		<select
			{id}
			class="campo"
			value={valor}
			aria-describedby={descrito}
			onchange={(e) => {
				const elegida = control.opciones[e.currentTarget.selectedIndex];
				if (elegida) poner(elegida[0]);
			}}
		>
			{#each control.opciones as [opcion, texto] (opcion)}<option value={opcion}>{texto}</option>{/each}
		</select>
	{:else if control.tipo === 'regulador'}
		<Regulador
			{id}
			max={control.pasos.length - 1}
			valor={Math.max(0, control.pasos.indexOf(valor))}
			texto={(paso) => control.texto(control.pasos[paso]!)}
			muescas={control.pasos.length <= 12}
			aria-describedby={descrito}
			alCambiar={(paso) => poner(control.pasos[paso]!)}
		/>
	{:else}
		<Interruptor
			activo={valor === true}
			aria-labelledby="{id}-titulo"
			aria-describedby={descrito}
			alCambiar={(activo) => poner(activo as T)}
		/>
	{/if}
</div>

<style>
	.fila {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-6);
		padding: var(--esp-4) 0;
	}
	:global(.fila) + .fila {
		border-top: 1px solid color-mix(in srgb, var(--borde) 35%, transparent);
	}
	.texto {
		display: grid;
		gap: 2px;
		flex: 1 1 16rem;
		min-width: 0;
	}
	.titulo {
		font-weight: 600;
		font-size: 1.125rem;
	}
	.ayuda {
		max-width: 56ch;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
