<script lang="ts">
	// El mensaje de `rustc`, tal como sale en la terminal, con sus notas a lápiz: debajo de cada parte, lo que
	// quiere decir en español. Va en inglés (`lang="en"`), para que el lector de pantalla lo pronuncie bien.
	import type { ErrorRustc } from '#lib/nucleo/motor.ts';
	import Texto from '#lib/texto/Texto.svelte';

	interface Props {
		error: ErrorRustc;
		notas?: boolean;
		/** Si hay varios juntos, qué número hace: dos pueden señalar la misma línea. */
		cual?: number;
	}

	let { error, notas = true, cual }: Props = $props();
	const etiqueta = $derived(`Mensaje de rustc${cual ? ` ${cual}` : ''}, línea ${error.linea}`);

	/** Las líneas del mensaje, cada una con lo que hay que traducir debajo. */
	const lineas = $derived.by(() => {
		let desde = 0;
		return (error.texto ?? '').split('\n').map((texto) => {
			const hasta = desde + texto.length;
			const suyas = (error.partes ?? []).filter(
				(p) => p.traduccion && p.en !== undefined && p.en >= desde && p.en <= hasta
			);
			desde = hasta + 1;
			return { texto, notas: suyas.map((p) => p.traduccion ?? ''), clase: claseDe(texto) };
		});
	});
	/** El número de la primera nota de cada línea: dicen en qué orden se lee el mensaje. */
	const numeros = $derived(
		lineas.map((_, i) => lineas.slice(0, i).reduce((suma, l) => suma + l.notas.length, 1))
	);

	function claseDe(linea: string): string {
		if (/^error/.test(linea)) return 'grave';
		if (/^warning/.test(linea)) return 'leve';
		if (/^(help|note)/.test(linea)) return 'ayuda';
		// Las marcas: `^^^` es donde está el problema; `---`, lo que tiene que ver.
		if (/^\s*\|.*\^/.test(linea)) return 'marca';
		return '';
	}
</script>

<!-- Las líneas largas se desplazan de lado, así que tiene que poder recibir el foco. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class="mensaje" role="region" aria-label={etiqueta} tabindex="0">
	{#each lineas as linea, i (i)}
		<span class="linea {linea.clase}" lang="en" translate="no">{linea.texto || ' '}</span>
		{#if notas}
			{#each linea.notas as nota, j (j)}
				<span class="nota">
					<span class="cual">{(numeros[i] ?? 1) + j}</span>
					<span><Texto texto={nota} /></span>
				</span>
			{/each}
		{/if}
	{/each}
</div>

<style>
	.mensaje {
		padding: var(--esp-3) var(--esp-4);
		overflow-x: auto;
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
		font-family: var(--fuente-codigo);
		font-size: calc(1rem * var(--escala-codigo, 1));
		font-variant-ligatures: none;
		line-height: 1.45;
		hyphens: none;
	}
	.linea {
		display: block;
		white-space: pre;
	}
	.grave {
		color: var(--error);
		font-weight: 700;
	}
	.leve {
		color: var(--aviso);
		font-weight: 700;
	}
	.ayuda {
		font-weight: 700;
	}
	.marca {
		color: var(--error);
	}
	.nota {
		display: flex;
		gap: var(--esp-2);
		width: fit-content;
		max-width: min(100%, 60ch);
		margin: 2px 0 var(--esp-2);
		padding: 2px var(--esp-2);
		border-left: 2px solid var(--laton);
		color: var(--laton);
		font-variation-settings: 'CASL' 1;
		overflow-wrap: anywhere;
	}
	.cual {
		display: grid;
		flex: none;
		place-items: center;
		width: 1.5rem;
		height: 1.5rem;
		border-radius: 50%;
		background: var(--laton);
		color: var(--sobre-laton);
		font-family: var(--fuente-texto);
		font-weight: 700;
	}
</style>
