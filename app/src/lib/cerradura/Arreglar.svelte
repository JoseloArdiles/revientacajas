<script lang="ts">
	// T06, arreglar el error. El programa no compila y su ficha del Escribano ya está abierta: es el enunciado. En
	// el nivel 2 se elige el arreglo; en el 3 se escribe, solo dentro de las zonas marcadas del código.
	import type { Ficha } from '#lib/nucleo/motor.ts';
	import type { EnLosHuecos } from './Hueco.svelte';
	import { enOrden, lineaDeFicha } from './huecos.ts';
	import MensajeRustc from './MensajeRustc.svelte';
	import Opciones from './Opciones.svelte';
	import SalidaTerminal from './SalidaTerminal.svelte';
	import type { PropsDeReto } from './tipos.ts';

	interface Props extends PropsDeReto<'Arreglar'> {
		/** Lo que hay escrito en las zonas del código. */
		huecos: EnLosHuecos;
		fichas: readonly Ficha[];
	}
	let { cuerpo, resuelto, alCambiar, huecos, fichas }: Props = $props();

	const eligiendo = $derived(cuerpo.modo === 'Elegir');
	let elegido = $state<number>();

	/** Pulsar una marca del dial. */
	export function elegir(cual: number) {
		if (eligiendo) elegido = cual;
	}

	const lineas = $derived(cuerpo.zonas.map((zona) => lineaDeFicha(fichas, zona.desde)));
	/** Cada arreglo, en palabras: qué queda en cada línea. */
	const opciones = $derived(
		cuerpo.arreglos.map((valores) => ({
			texto: valores
				.map((valor, i) => {
					const queda = valor.trim() ? `\`${valor}\`` : 'nada';
					return valores.length > 1 ? `Línea ${lineas[i]}: ${queda}` : queda;
				})
				.join('. ')
		}))
	);
	const buenas = $derived(
		resuelto?.explicacion.soluciones.flatMap(({ respuesta }) =>
			respuesta.tipo === 'Opcion' ? [respuesta.indice] : []
		)
	);

	const escrito = $derived(enOrden(cuerpo.zonas, huecos.valores));
	const cambiado = $derived(cuerpo.zonas.some((zona, i) => zona.texto !== escrito[i]));

	$effect(() => {
		if (eligiendo) {
			alCambiar({
				respuesta: elegido === undefined ? undefined : { tipo: 'Opcion', indice: elegido },
				falta: 'Elige un arreglo',
				empezada: elegido !== undefined,
				dial: { posiciones: cuerpo.arreglos.length, elegida: elegido }
			});
		} else {
			alCambiar({
				respuesta: cambiado ? { tipo: 'Zonas', valores: escrito } : undefined,
				falta: 'Cambia algo en las zonas marcadas',
				empezada: cambiado
			});
		}
	});
</script>

{#if !resuelto}
	<!-- Con dos errores, el Escribano entrega dos fichas. -->
	{#each cuerpo.errores as error, i (i)}<MensajeRustc {error} />{/each}
	<p class="meta">Cuando esté arreglado, imprimirá:</p>
	<SalidaTerminal salida={{ texto: cuerpo.salida_esperada }} />
{/if}

{#if eligiendo}
	<Opciones
		etiqueta="Tu arreglo"
		grupos={[{ opciones }]}
		elegidas={elegido === undefined ? [] : [elegido]}
		alElegir={([cual]) => (elegido = cual)}
		{buenas}
	/>
{:else if !resuelto}
	<p class="ayuda">
		{cuerpo.zonas.length === 1 ? 'Se cambia solo la zona marcada' : 'Se cambian solo las zonas marcadas'} del código,
		con el borde a trazos{cuerpo.zonas.length > 1 ? '. Puede que alguna ya esté bien' : ''}. Ctrl + Intro prueba la
		combinación.
	</p>
{/if}

<style>
	.meta,
	.ayuda {
		margin: var(--esp-3) 0 var(--esp-2);
	}
	.ayuda {
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
