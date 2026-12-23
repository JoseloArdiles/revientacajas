<script lang="ts">
	// Un diálogo (CMP-11): una puerta pequeña delante de la pantalla. Es el `<dialog>` del navegador, que ya
	// deja el foco dentro, apaga lo de detrás, se cierra con Escape y devuelve el foco a donde estaba.
	import type { Snippet } from 'svelte';

	interface Props {
		abierto: boolean;
		titulo: string;
		/** Lo que va debajo, a la derecha. El primero que tenga `autofocus` recibe el foco. */
		botones?: Snippet;
		children: Snippet;
		ancho?: 'corto' | 'medio' | 'largo';
		alCerrar?: () => void;
	}

	let {
		abierto = $bindable(),
		titulo,
		botones,
		children,
		ancho = 'corto',
		alCerrar
	}: Props = $props();

	const id = $props.id();
	let dialogo: HTMLDialogElement;

	$effect(() => {
		if (abierto && !dialogo.open) dialogo.showModal();
		else if (!abierto && dialogo.open) dialogo.close();
	});
</script>

<dialog
	bind:this={dialogo}
	class={ancho}
	aria-labelledby={id}
	onclose={() => {
		abierto = false;
		alCerrar?.();
	}}
>
	{#if abierto}
		<h2 {id}>{titulo}</h2>
		{@render children()}
		{#if botones}<div class="botones">{@render botones()}</div>{/if}
	{/if}
</dialog>

<style>
	dialog {
		width: min(30rem, calc(100vw - 32px));
		max-height: calc(100dvh - 32px);
		padding: var(--esp-5);
		overflow: auto;
		border: 0;
		border-radius: var(--radio-puerta);
		background: var(--esmalte-alto);
		color: var(--texto);
		box-shadow: var(--puerta), var(--relieve-1);
	}
	.medio {
		width: min(40rem, calc(100vw - 32px));
	}
	.largo {
		width: min(55rem, calc(100vw - 32px));
	}
	dialog::backdrop {
		background: rgb(4 16 13 / 0.6);
	}
	dialog[open] {
		animation: abrir var(--dur-base) var(--curva-salida);
	}
	@keyframes abrir {
		from {
			opacity: 0;
		}
	}
	h2 {
		margin: 0 0 var(--esp-3);
		font-size: 1.5rem;
		font-weight: 600;
	}
	.botones {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: var(--esp-3);
		margin-top: var(--esp-5);
	}
</style>
