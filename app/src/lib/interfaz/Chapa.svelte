<script lang="ts">
	// La chapa de latón de las placas (ART-U01): cepillada, con las esquinas achaflanadas, su filete grabado y dos
	// tornillos. Es solo el fondo: va dentro de una caja con `position: relative` e `isolation: isolate`, y se
	// estira a su tamaño.
	let { pequena = false }: { pequena?: boolean } = $props();
</script>

<span class={['chapa', { pequena }]} aria-hidden="true">
	<!-- Nadie deja las dos ranuras igual al apretarlas. -->
	<span class="tornillo" style:--ranura="66deg"></span>
	<span class="tornillo" style:--ranura="152deg"></span>
</span>

<style>
	.chapa {
		--bisel: 6px;
		--tornillo: 13px;
		position: absolute;
		inset: 0;
		z-index: -1;
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding-inline: 11px;
		/* El grueso y la sombra van fuera del recorte: dentro, las esquinas se los comerían. */
		filter: drop-shadow(0 2px 0 var(--placa-canto)) drop-shadow(0 7px 7px var(--sombra-hueco));
	}
	.pequena {
		--bisel: 4px;
		--tornillo: 7px;
		padding-inline: 7px;
		filter: drop-shadow(0 1px 0 var(--placa-canto)) drop-shadow(0 3px 3px var(--sombra-hueco));
	}
	.chapa::before {
		content: '';
		position: absolute;
		inset: 0;
		background:
			var(--cepillado),
			linear-gradient(180deg, var(--placa-luz), var(--placa) 45%, var(--placa-sombra));
		clip-path: polygon(
			var(--bisel) 0,
			calc(100% - var(--bisel)) 0,
			100% var(--bisel),
			100% calc(100% - var(--bisel)),
			calc(100% - var(--bisel)) 100%,
			var(--bisel) 100%,
			0 calc(100% - var(--bisel)),
			0 var(--bisel)
		);
	}
	/* El canto que coge la luz, el que no, y el filete grabado: un marco de nueve zonas que sigue el chaflán. */
	.chapa:not(.pequena)::before {
		border-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='36' height='36' fill='none'%3E%3Cpath stroke='%23fff' stroke-opacity='.6' stroke-width='2' d='M0 30V6l6-6h24l6 6'/%3E%3Cpath stroke='%23000' stroke-opacity='.24' stroke-width='2' d='M36 6v24l-6 6H6l-6-6'/%3E%3Cpath stroke='%23fff' stroke-opacity='.4' d='M7 5.5h22l2.5 2.5v21L29 31.5H7L4.5 29V8z'/%3E%3Cpath stroke='%23000' stroke-opacity='.36' d='M7 4.5h22l2.5 2.5v21L29 30.5H7L4.5 28V7z'/%3E%3C/svg%3E")
			12 fill / 12px;
	}
	.tornillo {
		position: relative;
		width: var(--tornillo);
		height: var(--tornillo);
		border-radius: 50%;
		background:
			linear-gradient(var(--ranura), transparent 42%, var(--placa-canto) 42% 58%, transparent 58%),
			linear-gradient(145deg, var(--placa-luz) 20%, var(--placa-sombra) 85%);
		box-shadow:
			0 0 0 1px var(--placa-canto),
			0 1px 0 1px rgb(255 255 255 / 0.5);
	}
	:global(:root[data-contraste='alto']) .chapa::before {
		border-image: none;
	}
</style>
