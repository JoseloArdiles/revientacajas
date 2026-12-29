<script lang="ts">
	// El banco de trabajo: el editor con el código de un `Trabajo`, lo que ve el Escribano mientras se escribe,
	// y las dos salidas de siempre: abrirlo en otro editor y volver al código del principio.
	import { onDestroy, type Snippet } from 'svelte';
	import EditorRust from '#lib/codigo/EditorRust.svelte';
	import ConsejoLector from '#lib/interfaz/ConsejoLector.svelte';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Icono from '#lib/interfaz/Icono.svelte';
	import { alOcultarse } from '#lib/plataforma.ts';
	import Texto from '#lib/texto/Texto.svelte';
	import { cuantos } from '#lib/textos.ts';
	import { enLlano, errores, notas, paraElEditor } from './diagnosticos.ts';
	import type { Trabajo } from './trabajo.svelte.ts';

	interface Props {
		trabajo: Trabajo;
		/** Lo que se pierde al restaurar: «la etapa 01», «tu función». */
		que: string;
		oncompilar: () => void;
		/** Qué hace Ctrl + Intro. */
		alCompilar?: string;
		/** Los archivos que ya vienen hechos: se pueden mirar, pero no hay que escribirlos. */
		hechos?: readonly string[];
		/** Los botones de la pantalla: van delante de los de siempre. */
		botones: Snippet;
	}

	let { trabajo, que, oncompilar, alCompilar = 'compila', hechos = [], botones }: Props = $props();

	let restaurando = $state(false);

	const fallos = $derived(errores(trabajo.diagnosticos));
	const avisos = $derived(notas(trabajo.diagnosticos));
	const primero = $derived(fallos[0] ?? avisos[0]);
	const resumen = $derived(
		[
			fallos.length > 0 && cuantos(fallos.length, 'error', 'errores'),
			avisos.length > 0 && cuantos(avisos.length, 'aviso', 'avisos')
		]
			.filter(Boolean)
			.join(' y ')
	);

	$effect(() => alOcultarse(() => trabajo.guardarLoQueFalte()));
	onDestroy(() => trabajo.soltar());
</script>

<svelte:window onfocus={() => void trabajo.volver()} />

<div class="banco">
	{#if trabajo.archivos.length > 1}
		<div class="archivos" role="group" aria-label="Archivos">
			{#each trabajo.archivos as { ruta }, i (ruta)}
				<button
					class="boton boton--secundario"
					aria-pressed={i === trabajo.cual}
					onclick={() => (trabajo.cual = i)}
				>
					<Icono nombre={hechos.includes(ruta) ? 'exito' : 'archivo'} />{ruta}{#if hechos.includes(ruta)}
						<span class="hecho">(ya hecho)</span>
					{/if}
				</button>
			{/each}
		</div>
	{/if}

	{#key `${trabajo.cual}/${trabajo.version}`}
		<EditorRust
			codigo={trabajo.archivo?.codigo ?? ''}
			etiqueta={trabajo.archivos.length > 1 ? `Tu código: ${trabajo.archivo?.ruta}` : 'Tu código'}
			diagnosticos={paraElEditor(trabajo.diagnosticos, trabajo.archivo?.ruta ?? '')}
			oncambio={(texto) => trabajo.escribir(texto)}
			{oncompilar}
			{alCompilar}
		/>
	{/key}
	<ConsejoLector sobre="editor" />

	<!-- Cambia cada poco mientras se escribe: no se anuncia, o no dejaría escribir a quien usa lector. -->
	<div class="margen">
		{#if primero}
			<p>
				<Icono nombre={fallos.length > 0 ? 'error' : 'nota'} tam={20} />
				<span><strong>{resumen}.</strong> Línea {primero.linea}: <Texto texto={enLlano(primero)} /></span>
			</p>
		{/if}
		{#each trabajo.firmas as { esperada, escrita }, i (i)}
			<p>
				<Icono nombre="aviso" tam={20} />
				<span>
					Las pruebas llaman a <code>{esperada}</code>, y {#if escrita}aquí pone <code>{escrita}</code
						>{:else}esa función ya no está{/if}.
				</span>
			</p>
		{/each}
	</div>

	<div class="botones">
		{@render botones()}
		<button class="boton boton--secundario" onclick={() => void trabajo.abrirFuera()}>
			<Icono nombre="lapiz" />Abrir en mi editor
		</button>
		{#if trabajo.tocado}
			<button class="boton boton--secundario" onclick={() => (restaurando = true)}>
				<Icono nombre="reiniciar" />Restaurar el original
			</button>
		{/if}
	</div>
	{#if trabajo.problema}<p class="problema" role="alert"><Icono nombre="error" tam={20} />{trabajo.problema}</p>{/if}
	<p class="aviso" role="status">{#if trabajo.aviso}<Texto texto={trabajo.aviso} />{/if}</p>
</div>

<Dialogo bind:abierto={restaurando} titulo="¿Restaurar {que}?">
	<p>Se perderán tus cambios en la copia de trabajo. El repositorio no se toca.</p>
	{#snippet botones()}
		<button
			class="boton boton--secundario"
			onclick={() => {
				restaurando = false;
				void trabajo.restaurar();
			}}
		>
			Restaurar el original
		</button>
		<!-- svelte-ignore a11y_autofocus -->
		<button autofocus class="boton boton--principal" onclick={() => (restaurando = false)}>
			Mantener mis cambios
		</button>
	{/snippet}
</Dialogo>

<style>
	.banco {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: var(--esp-3);
	}
	.archivos,
	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
	}
	.archivos [aria-pressed='true'] {
		border: var(--borde-elegido, 0);
		box-shadow: inset 0 -3px 0 var(--laton);
	}
	.margen {
		display: grid;
		gap: var(--esp-1);
		min-height: 1.75rem;
	}
	.margen p,
	.problema {
		display: flex;
		align-items: flex-start;
		gap: var(--esp-2);
	}
	p {
		margin: 0;
	}
	p > :global(svg) {
		flex: none;
		margin-top: 3px;
		color: var(--aviso);
	}
	.problema > :global(svg) {
		color: var(--error);
	}
	.aviso:empty {
		display: none;
	}
</style>
