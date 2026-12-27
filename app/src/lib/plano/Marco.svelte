<script lang="ts">
	// La chapa del plano, con su título y el interruptor de las dos vistas. Lo que hay dentro cambia y ella no: al pasar de
	// una vista a otra, el foco sigue donde estaba.
	import type { Snippet } from 'svelte';
	import { teclaDe } from '#lib/cerradura/teclas.ts';

	interface Props {
		vista: 'plano' | 'ciudad';
		alCambiar: (vista: 'plano' | 'ciudad') => void;
		/** Lo que se dice junto al título: «Puedes elegir el orden». */
		nota?: string;
		children: Snippet;
	}

	let { vista, alCambiar, nota, children }: Props = $props();

	const VISTAS = { plano: 'Plano', ciudad: 'Ciudad' } as const;
</script>

<section class="linea" aria-labelledby="titulo-linea">
	<div class="chapa">
		<div class="cenefa">
			<h2 id="titulo-linea">Paradas de la Línea 1</h2>
			{#if nota}<p>{nota}</p>{/if}
			<fieldset class="teclas" aria-keyshortcuts={teclaDe('vista')}>
				<legend class="solo-lector">Vista</legend>
				{#each Object.entries(VISTAS) as [valor, rotulo] (valor)}
					<label>
						<input
							type="radio"
							name="vista"
							value={valor}
							checked={vista === valor}
							onchange={() => alCambiar(valor as keyof typeof VISTAS)}
						/>
						<span class="bola" aria-hidden="true"></span>{rotulo}
					</label>
				{/each}
			</fieldset>
		</div>
		{@render children()}
	</div>
</section>

<style>
	.linea {
		container: linea / inline-size;
		min-width: 0;
	}
	h2 {
		margin: 0;
		font-size: 1.375rem;
	}
	.cenefa {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--esp-2) var(--esp-5);
		margin-bottom: var(--esp-3);
	}
	.cenefa p {
		margin: 0;
	}
	.teclas {
		margin-left: auto;
	}

	/* En `rem`, para que cuente también el tamaño del texto: al 200 % hace falta el doble de pantalla. */
	@container (min-width: 43rem) {
		.chapa {
			overflow: hidden;
			position: relative;
			border-radius: var(--radio-puerta);
			background: var(--esmalte-alto);
			box-shadow: var(--puerta), var(--relieve-1);
		}
		/* El marco: un canto de esmalte oscuro y su filete de pan de oro. */
		.chapa::after {
			content: '';
			position: absolute;
			inset: 7px;
			border: 1.5px solid var(--pan-de-oro);
			border-radius: calc(var(--radio-puerta) - 7px);
			box-shadow: 0 0 0 9px var(--terciopelo);
			pointer-events: none;
		}
		/* La cenefa del título, de esmalte oscuro con cualquier luz, como la de los letreros de calle. */
		.cenefa {
			margin: 0;
			padding: calc(var(--esp-2) + 6px) var(--esp-6) var(--esp-2);
			border-bottom: 1.5px solid var(--pan-de-oro);
			background: var(--terciopelo);
			color: var(--marfil-esfera);
		}
	}
	:global(:root[data-contraste='alto']) .chapa::after {
		display: none;
	}
</style>
