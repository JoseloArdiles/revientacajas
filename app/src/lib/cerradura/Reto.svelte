<script lang="ts" module>
	import type { VistaCuerpo } from '#lib/nucleo/motor.ts';

	/** Los tipos de reto que ya tienen pantalla. Los demás llegan con sus distritos. */
	export const conPantalla = ({ tipo }: VistaCuerpo): boolean =>
		[
			'OpcionMultiple',
			'PredecirSalida',
			'Compila',
			'Hueco',
			'Ordenar',
			'LeerFicha',
			'Senalar'
		].includes(tipo);
</script>

<script lang="ts">
	// Lo que hay que contestar, según el tipo de reto. Cada uno tiene su componente (ver `tipos.ts`).
	import Compila from './Compila.svelte';
	import Hueco, { type EnLosHuecos } from './Hueco.svelte';
	import LeerFicha from './LeerFicha.svelte';
	import OpcionMultiple from './OpcionMultiple.svelte';
	import Ordenar from './Ordenar.svelte';
	import PredecirSalida from './PredecirSalida.svelte';
	import Senalar from './Senalar.svelte';
	import type { Borrador, Resuelto } from './tipos.ts';

	interface Props {
		cuerpo: VistaCuerpo;
		resuelto?: Resuelto;
		alCambiar: (borrador: Borrador) => void;
		/** Las líneas del código que se han tocado. */
		lineas: number[];
		/** Lo que hay puesto en los huecos del código. */
		huecos: EnLosHuecos;
	}

	let { cuerpo, resuelto, alCambiar, lineas, huecos }: Props = $props();

	let puesto = $state<{ elegir?: (cual: number) => void }>();

	/** Pulsar una marca del dial es lo mismo que elegir su opción. */
	export function elegir(cual: number) {
		puesto?.elegir?.(cual);
	}
</script>

{#if cuerpo.tipo === 'OpcionMultiple'}
	<OpcionMultiple bind:this={puesto} {cuerpo} {resuelto} {alCambiar} />
{:else if cuerpo.tipo === 'PredecirSalida'}
	<PredecirSalida bind:this={puesto} {cuerpo} {resuelto} {alCambiar} />
{:else if cuerpo.tipo === 'Compila'}
	<Compila bind:this={puesto} {cuerpo} {resuelto} {alCambiar} linea={lineas[0]} />
{:else if cuerpo.tipo === 'Hueco'}
	<Hueco {cuerpo} {resuelto} {alCambiar} {huecos} />
{:else if cuerpo.tipo === 'Ordenar'}
	<Ordenar {cuerpo} {resuelto} {alCambiar} />
{:else if cuerpo.tipo === 'LeerFicha'}
	<LeerFicha {cuerpo} {resuelto} {alCambiar} />
{:else if cuerpo.tipo === 'Senalar'}
	<Senalar {cuerpo} {resuelto} {alCambiar} {lineas} />
{:else}
	<p>Este tipo de reto todavía no tiene pantalla.</p>
{/if}
