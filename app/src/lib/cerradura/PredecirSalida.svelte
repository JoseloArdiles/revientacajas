<script lang="ts">
	// T02, predecir la salida. En el nivel 1 se elige entre varias; en los demás, se escribe tal cual y, si se detiene,
	// se dice con qué mensaje.
	import { contestado, opcionesDadas } from './contestado.ts';
	import { conEnsayo } from './ensayo.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
	import Opciones from './Opciones.svelte';
	import type { PropsDeReto } from './tipos.ts';

	let { cuerpo, resuelto, alCambiar }: PropsDeReto<'PredecirSalida'> = $props();

	const esEnsayo = conEnsayo();
	let elegida = $state(opcionesDadas(contestado()().antes)[0]);
	let texto = $state('');
	let panico = $state(false);
	let mensaje = $state<number>();
	const id = $props.id();

	const eligiendo = $derived(cuerpo.modo === 'Elegir');
	const buenas = $derived(
		resuelto?.explicacion.soluciones.flatMap(({ respuesta: r }) =>
			r.tipo === 'Opcion' ? [r.indice] : []
		)
	);

	/** El mensaje de verdad, si se detiene. Al resolver, se marca. */
	const bueno = $derived(
		resuelto?.explicacion.soluciones.flatMap(({ respuesta: r }) =>
			r.tipo === 'Texto' ? (r.mensaje ?? []) : []
		)[0]
	);

	/** Pulsar una marca del dial. */
	export function elegir(cual: number) {
		elegida = cual;
	}

	$effect(() => {
		if (eligiendo) {
			alCambiar({
				respuesta: elegida === undefined ? undefined : { tipo: 'Opcion', indice: elegida },
				falta: 'Elige una de las salidas',
				empezada: elegida !== undefined,
				dial: { posiciones: cuerpo.salidas.length, elegida }
			});
		} else {
			// Un programa puede no imprimir nada, pero dejarlo vacío suele ser un despiste. Con la casilla
			// del pánico marcada sí vale: se detuvo antes de imprimir.
			const hayAlgo = texto.trim() !== '' || panico;
			const faltaElMensaje = panico && mensaje === undefined;
			alCambiar({
				respuesta:
					hayAlgo && !faltaElMensaje
						? { tipo: 'Texto', texto, panico, mensaje: panico ? mensaje : undefined }
						: undefined,
				falta: faltaElMensaje ? 'Elige con qué mensaje se detiene' : 'Escribe lo que imprime el programa',
				empezada: hayAlgo
			});
		}
	});
</script>

{#if eligiendo}
	<Opciones
		etiqueta={esEnsayo() ? 'Lo que dice cargo test' : 'Lo que imprime'}
		grupos={[{ opciones: cuerpo.salidas.map((salida) => ({ salida })) }]}
		elegidas={elegida === undefined ? [] : [elegida]}
		alElegir={([cual]) => (elegida = cual)}
		{buenas}
		mostrarEspacios={cuerpo.mostrar_espacios}
	/>
{:else}
	<label class="etiqueta" for="{id}-salida">Lo que aparece en la pantalla</label>
	<!-- Sin correcciones del móvil: ni mayúsculas ni cambios en las palabras. -->
	<textarea
		id="{id}-salida"
		class="campo"
		rows="4"
		bind:value={texto}
		readonly={!!resuelto}
		aria-describedby="{id}-ayuda"
		autocomplete="off"
		autocapitalize="off"
		{...{ autocorrect: 'off' }}
		spellcheck="false"
		translate="no"
	></textarea>
	<p id="{id}-ayuda" class="ayuda">
		Escríbelo tal cual: mayúsculas, tildes y signos cuentan. Los espacios al final de cada línea, no.
		Intro añade una línea; Ctrl + Intro prueba la combinación.
	</p>
	<label class="casilla">
		<input type="checkbox" bind:checked={panico} disabled={!!resuelto} />
		El programa se detiene con un error al ejecutar (pánico)
	</label>
	{#if panico}
		<fieldset class="mensajes">
			<legend>¿Con qué mensaje?</legend>
			{#each cuerpo.mensajes as texto, cual (cual)}
				{@const bien = resuelto && cual === bueno}
				{@const mal = resuelto?.respuesta && cual === mensaje && !bien}
				<label class={['casilla', { bien, mal }]}>
					<input type="radio" name="{id}-mensaje" value={cual} bind:group={mensaje} disabled={!!resuelto} />
					<code lang="en" translate="no">{texto}</code>
					{#if bien || mal}
						<Icono nombre={bien ? 'exito' : 'error'} tam={20} />
						<span class="solo-lector">{bien ? '(es este)' : '(no es este)'}</span>
					{/if}
				</label>
			{/each}
		</fieldset>
	{/if}
{/if}

<style>
	.etiqueta {
		display: block;
		margin-bottom: var(--esp-1);
		font-weight: 600;
	}
	textarea {
		display: block;
		width: 100%;
		resize: vertical;
		font-family: var(--fuente-codigo);
		line-height: 1.5;
	}
	.ayuda {
		margin: var(--esp-1) 0 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.casilla {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		min-height: var(--zona-pulsable);
	}
	.mensajes {
		display: grid;
		gap: var(--esp-1);
		margin: var(--esp-2) 0 0;
		padding: 0;
		border: none;
	}
	.mensajes legend {
		margin-bottom: var(--esp-1);
		padding: 0;
		font-weight: 600;
	}
	.mensajes code {
		min-width: 0;
		overflow-wrap: anywhere;
	}
	.mensajes .casilla {
		padding: var(--esp-1) var(--esp-3);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		cursor: pointer;
	}
	.mensajes .casilla:has(input:checked) {
		box-shadow: inset 0 0 0 2px var(--laton);
	}
	.mensajes .bien {
		color: var(--exito);
	}
	.mensajes .mal {
		color: var(--error);
	}
	.mensajes .casilla > :global(svg) {
		flex: none;
	}
	.casilla input {
		flex: none;
		width: 1.25rem;
		height: 1.25rem;
		accent-color: var(--laton);
	}
</style>
