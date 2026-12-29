<script lang="ts">
	// T03, ¿compila? Siempre son dos números: el lado del dial (compila o no) y la posición (qué imprime o por
	// qué no compila). En el nivel 3 hay un tercero: la línea donde el Escribano pondrá la marca, que se toca
	// en el propio código.
	import { conEnsayo } from './ensayo.ts';
	import Opciones from './Opciones.svelte';
	import type { PropsDeReto } from './tipos.ts';

	interface Props extends PropsDeReto<'Compila'> {
		/** La línea tocada en el código, si se pide. */
		linea?: number;
	}
	let { cuerpo, resuelto, alCambiar, linea }: Props = $props();

	const esEnsayo = conEnsayo();
	let elegida = $state<number | undefined>();
	const deCompila = $derived(cuerpo.salidas.length);
	const pideLinea = $derived(cuerpo.pide_linea && elegida !== undefined && elegida >= deCompila);
	const buenas = $derived(
		resuelto?.explicacion.soluciones.flatMap(({ respuesta: r }) =>
			r.tipo === 'Compila' ? [r.salida] : r.tipo === 'NoCompila' ? [deCompila + r.motivo] : []
		)
	);

	const respuesta = $derived.by(() => {
		if (elegida === undefined || (pideLinea && linea === undefined)) return undefined;
		if (elegida < deCompila) return { tipo: 'Compila', salida: elegida } as const;
		return {
			tipo: 'NoCompila',
			motivo: elegida - deCompila,
			linea: pideLinea ? (linea ?? null) : null
		} as const;
	});

	/** Pulsar una marca del dial. */
	export function elegir(cual: number) {
		elegida = cual;
	}

	$effect(() => {
		alCambiar({
			respuesta,
			falta: pideLinea ? 'Toca en el código la línea del error' : 'Elige una opción',
			empezada: elegida !== undefined,
			pideLineas: pideLinea ? 'una' : undefined,
			dial: { posiciones: deCompila + cuerpo.motivos.length, elegida, deCompila }
		});
	});
</script>

<Opciones
	etiqueta="Tu respuesta"
	grupos={[
		{
			titulo: esEnsayo() ? 'Sí, compila, y cargo test dice' : 'Sí, compila, e imprime',
			opciones: cuerpo.salidas.map((salida) => ({ salida }))
		},
		{ titulo: 'No compila, porque', opciones: cuerpo.motivos.map((texto) => ({ texto })) }
	]}
	elegidas={elegida === undefined ? [] : [elegida]}
	alElegir={([cual]) => (elegida = cual)}
	{buenas}
/>
{#if pideLinea && !resuelto}
	<p class="linea">
		Toca en el código la línea donde el Escribano pondrá la marca.
		<strong>{linea === undefined ? 'Aún no hay ninguna.' : `Elegida: línea ${linea}.`}</strong>
	</p>
{/if}

<style>
	.linea {
		margin: var(--esp-3) 0 0;
	}
</style>
