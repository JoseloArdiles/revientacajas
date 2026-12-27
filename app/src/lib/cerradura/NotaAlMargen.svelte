<script lang="ts">
	// Un aviso del compilador (plan 4.7.2): una nota al margen del Escribano, a lápiz. No impide abrir, así que
	// sale plegada: se ve de qué habla, y se abre para leerla entera. Leerla cuenta para una insignia. Si el mismo
	// aviso sale en varias líneas, van todas en una nota.
	import { leido } from '#lib/estado/lecturas.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Papel from '#lib/interfaz/Papel.svelte';
	import type { ErrorRustc, FichaError } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { lista } from '#lib/textos.ts';
	import MensajeRustc from './MensajeRustc.svelte';

	let { avisos, ficha }: { avisos: readonly [ErrorRustc, ...ErrorRustc[]]; ficha?: FichaError } = $props();

	const aviso = $derived(avisos[0]);
	const lineas = $derived([...new Set(avisos.map((a) => a.linea))].map(String));

	const dice = $derived(
		ficha?.titulo ??
			aviso.partes?.find((p) => p.clase === 'Mensaje')?.traduccion ??
			`Algo mejorable en la línea ${aviso.linea}`
	);

	let leida = false;
	/** Se apunta una vez por nota, al abrirla. */
	function alAbrir(e: Event & { currentTarget: HTMLDetailsElement }) {
		if (leida || !e.currentTarget.open) return;
		leida = true;
		leido({ tipo: 'Aviso', codigo: aviso.codigo });
	}
</script>

<Papel tipo="nota">
	<details ontoggle={alAbrir}>
		<summary>
			<Icono nombre="aviso" tam={22} />
			<span>
				<strong>Nota al margen.</strong>
				<Texto texto={dice} />{#if lineas.length > 1}: líneas {lista(lineas)}{/if}
			</span>
		</summary>
		<p>No impide abrir, pero ensucia el trabajo.</p>
		{#each avisos as suyo, i (i)}
			{#if suyo.texto}<MensajeRustc error={suyo} />{/if}
		{/each}
	</details>
</Papel>

<style>
	summary {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		min-height: var(--zona-pulsable);
		cursor: pointer;
	}
	summary::after {
		content: '▸';
		margin-left: auto;
		color: var(--laton);
	}
	details[open] > summary::after {
		content: '▾';
	}
	summary::-webkit-details-marker {
		display: none;
	}
	summary :global(svg) {
		flex: none;
		color: var(--aviso);
	}
	p {
		margin: var(--esp-2) 0 var(--esp-3);
	}
</style>
