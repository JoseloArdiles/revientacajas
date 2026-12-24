<script lang="ts">
	// Un aviso breve (CMP-09 y CMP-10): una tira de papel de telégrafo, con la banda y el icono de lo que es, una o
	// dos líneas, su botón si lo tiene y «Cerrar».
	import type { NuevoAviso, TipoAviso } from './cola-avisos.ts';
	import Icono from './Icono.svelte';
	import type { NombreIcono } from './iconos.ts';

	interface Props {
		aviso: NuevoAviso;
		alCerrar: () => void;
	}

	let { aviso, alCerrar }: Props = $props();

	const ICONO: Record<TipoAviso, NombreIcono> = {
		informacion: 'info',
		exito: 'exito',
		aviso: 'aviso',
		insignia: 'insignia'
	};
</script>

<div class={['telegrama', aviso.tipo]}>
	<div class="tira">
		<Icono nombre={ICONO[aviso.tipo]} />
		<div class="cuerpo">
			<p class="titulo">{aviso.titulo}</p>
			{#if aviso.texto}<p>{aviso.texto}</p>{/if}
			{#if aviso.accion}
				{@const { texto, hacer } = aviso.accion}
				<button
					class="boton boton--texto"
					onclick={() => {
						hacer();
						alCerrar();
					}}>{texto}</button
				>
			{/if}
		</div>
		<button class="cerrar" aria-label="Cerrar" onclick={alCerrar}><Icono nombre="quitar" /></button>
	</div>
</div>

<style>
	.telegrama {
		--color: var(--info);
		filter: drop-shadow(0 1px 0 var(--sombra-chapa)) drop-shadow(0 10px 12px var(--sombra-caida));
	}
	.exito {
		--color: var(--exito);
	}
	.aviso {
		--color: var(--aviso);
	}
	.insignia {
		--color: var(--laton);
	}
	.tira {
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: start;
		gap: var(--esp-3);
		padding: var(--esp-1) var(--esp-2) var(--esp-1) var(--esp-4);
		border-top: 6px solid var(--color);
		background: var(--hoja);
		/* Los taladros de arrastre del rollo, a los dos lados. */
		mask:
			radial-gradient(circle 3px at 0 50%, transparent 92%, #000) 0 1px / 51% 13px repeat-y,
			radial-gradient(circle 3px at 100% 50%, transparent 92%, #000) 100% 1px / 51% 13px repeat-y;
	}
	.tira > :global(svg) {
		margin-top: 10px;
		color: var(--color);
	}
	.cuerpo {
		padding-block: var(--esp-2);
	}
	p {
		margin: 0;
		font-size: 1rem;
		line-height: 1.5;
	}
	.titulo {
		font-size: 1.0625rem;
		font-weight: 600;
	}
	.boton {
		margin: 0 0 -4px -6px;
		font-size: 1rem;
	}
	.cerrar {
		display: grid;
		place-items: center;
		width: var(--zona-pulsable);
		height: var(--zona-pulsable);
		padding: 0;
		border: 0;
		border-radius: var(--radio-boton);
		background: none;
		color: var(--texto-tenue);
		cursor: pointer;
	}
	.cerrar:hover {
		color: var(--texto);
	}
	:global(:root[data-contraste='alto']) .tira {
		border: 2px solid var(--texto);
		border-top: 6px solid var(--color);
		mask: none;
	}
</style>
