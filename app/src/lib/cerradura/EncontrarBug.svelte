<script lang="ts">
	// T08, encontrar el fallo. El programa compila, pero no hace lo que debería. Primero se toca en el código la
	// línea que falla; después se elige cómo queda, o se escribe.
	import type { Ficha } from '#lib/nucleo/motor.ts';
	import { conEnsayo } from './ensayo.ts';
	import Opciones from './Opciones.svelte';
	import { textoDe } from './orden.ts';
	import SalidaTerminal from './SalidaTerminal.svelte';
	import type { PropsDeReto } from './tipos.ts';

	interface Props extends PropsDeReto<'EncontrarBug'> {
		/** Las líneas tocadas en el código: aquí, una como mucho. */
		lineas: number[];
		fichas: readonly Ficha[];
	}
	let { cuerpo, resuelto, alCambiar, lineas, fichas }: Props = $props();

	const esEnsayo = conEnsayo();
	const eligiendo = $derived(cuerpo.modo === 'Elegir');
	const linea = $derived(lineas[0]);
	let elegido = $state<number>();
	/** Lo escrito en cada línea que se ha probado a cambiar: al volver a una, sigue ahí. */
	let escritos = $state<Record<number, string>>({});

	const programa = $derived(textoDe(fichas).split('\n'));
	const original = $derived(linea === undefined ? '' : (programa[linea - 1] ?? '').trim());
	const escrito = $derived(linea === undefined ? '' : (escritos[linea] ?? original));
	const cambiada = $derived(escrito.trim() !== original);

	/** Pulsar una marca del dial. Sin la línea, los arreglos todavía no se enseñan. */
	export function elegir(cual: number) {
		if (eligiendo && linea !== undefined) elegido = cual;
	}

	const buenas = $derived(
		resuelto?.explicacion.soluciones.flatMap(({ respuesta: r }) =>
			r.tipo === 'Bug' ? [cuerpo.arreglos.indexOf(r.arreglo)] : []
		)
	);

	$effect(() => {
		const arreglo = !eligiendo ? escrito : elegido === undefined ? undefined : cuerpo.arreglos[elegido];
		const lista = linea !== undefined && arreglo !== undefined && (eligiendo || cambiada);
		alCambiar({
			respuesta: lista ? { tipo: 'Bug', linea, arreglo } : undefined,
			falta:
				linea === undefined
					? 'Toca en el código la línea que falla'
					: eligiendo
						? 'Elige cómo queda la línea'
						: `Cambia la línea ${linea}`,
			empezada: linea !== undefined,
			pideLineas: 'una',
			dial: eligiendo ? { posiciones: cuerpo.arreglos.length, elegida: elegido } : undefined
		});
	});
</script>

{#if !resuelto}
	<div class={['salidas', { apiladas: esEnsayo() }]}>
		<div>
			<h3>{esEnsayo() ? 'cargo test debería decir' : 'Debería imprimir'}</h3>
			<SalidaTerminal salida={{ texto: cuerpo.salida_esperada, panico: false }} />
		</div>
		<div>
			<h3>{esEnsayo() ? 'Pero dice' : 'Pero imprime'}</h3>
			<SalidaTerminal salida={cuerpo.salida} />
		</div>
	</div>
	<p class="paso">
		<strong>1. La línea que falla.</strong>
		{#if linea === undefined}
			<span class="tenue">Tócala en el código.</span>
		{:else}
			Has elegido la línea {linea}.
		{/if}
	</p>
	{#if linea === undefined}
		<p class="paso tenue"><strong>2. El arreglo.</strong> Después de elegir la línea.</p>
	{:else if eligiendo}
		<p class="paso"><strong>2. El arreglo.</strong> ¿Cómo tiene que quedar?</p>
	{/if}
{/if}

{#if eligiendo}
	{#if resuelto || linea !== undefined}
		<Opciones
			etiqueta="Tu arreglo"
			grupos={[{ opciones: cuerpo.arreglos.map((a) => ({ texto: `\`${a.trim()}\`` })) }]}
			elegidas={elegido === undefined ? [] : [elegido]}
			alElegir={([cual]) => (elegido = cual)}
			{buenas}
		/>
	{/if}
{:else if linea !== undefined && !resuelto}
	<label class="paso">
		<strong>2. El arreglo.</strong> Cambia lo que haga falta en la línea {linea}:
		<input
			class="campo"
			type="text"
			value={escrito}
			oninput={(e) => (escritos = { ...escritos, [linea]: e.currentTarget.value })}
			translate="no"
			autocomplete="off"
			autocapitalize="off"
			{...{ autocorrect: 'off' }}
			spellcheck="false"
		/>
	</label>
{/if}

<style>
	.salidas {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
		gap: var(--esp-3);
		margin-bottom: var(--esp-4);
	}
	.salidas.apiladas {
		grid-template-columns: 1fr;
	}
	h3 {
		margin: 0 0 var(--esp-1);
		font-family: var(--fuente-texto);
		font-size: 1rem;
	}
	.paso {
		display: block;
		margin: 0 0 var(--esp-2);
	}
	.tenue {
		color: var(--texto-tenue);
	}
	input {
		width: 100%;
		margin-top: var(--esp-2);
		font-family: var(--fuente-codigo);
		font-size: calc(1.125rem * var(--escala-codigo, 1));
		font-variant-ligatures: none;
	}
</style>
