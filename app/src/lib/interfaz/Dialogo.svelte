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
		background: var(--grano), var(--esmalte-alto);
		color: var(--texto);
		/*
		 * De dentro afuera: el canto de luz, una ranura grabada que sigue el borde, como en la puerta de una caja,
		 * el grueso de la chapa y la sombra. La ranura son dos anillos que asoman 1 px debajo del de fuera.
		 */
		box-shadow:
			inset 0 1px 0 var(--luz-canto),
			inset 0 0 0 7px var(--esmalte-alto),
			inset 0 0 0 8px var(--sombra-hueco),
			inset 0 0 0 9px var(--luz-canto-suave),
			0 3px 0 var(--sombra-chapa),
			0 32px 56px -24px var(--sombra-puerta);
	}
	:global(:root[data-contraste='alto']) dialog {
		box-shadow: var(--puerta);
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
			transform: translateY(12px);
		}
	}
	:global(:root[data-movimiento='reducido']) dialog[open] {
		animation-name: aparecer;
	}
	@keyframes aparecer {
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
