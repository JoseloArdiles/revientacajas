<script lang="ts">
	// El álbum del golpe del día (plan 4.6.5): cuarenta sitios y un sello por cada golpe terminado, sin repetir.
	import { ICONOS, type NombreIcono } from '#lib/interfaz/iconos.ts';

	let { sellos }: { sellos: readonly number[] } = $props();

	const TOTAL = 40;
	/** Los dibujos, mientras llegan los suyos: un sello se reconoce por su número. */
	const DIBUJOS: NombreIcono[] = [
		'tranvia', 'llave', 'dial', 'manivela', 'reloj', 'campana', 'luna', 'plano', 'moneda', 'linterna',
		'libro', 'candado', 'estetoscopio', 'archivo', 'casa', 'llavero', 'lupa', 'ondas', 'sol', 'engranaje'
	];
	const TINTAS = ['granate', 'laton', 'azul', 'verde'];
	const sitios = $derived(
		Array.from({ length: TOTAL }, (_, i) => ({
			numero: i + 1,
			pegado: sellos.includes(i + 1),
			dibujo: DIBUJOS[i % DIBUJOS.length] ?? 'dial',
			tinta: TINTAS[(i * 7 + Math.floor(i / 20)) % TINTAS.length]
		}))
	);
</script>

{#if sellos.length === 0}
	<p>El álbum está vacío. Cada golpe del día terminado pega un sello, y ninguno se repite hasta tenerlos todos.</p>
{:else}
	<p><strong>{sellos.length} de {TOTAL} sellos.</strong> Se pega uno por cada golpe del día terminado.</p>
{/if}
<ol>
	{#each sitios as { numero, pegado, dibujo, tinta } (numero)}
		<li class={[pegado ? 'pegado' : 'vacio', tinta]}>
			<span class="solo-lector">Sello {numero}: {pegado ? 'pegado' : 'por conseguir'}</span>
			<span class="dentro" aria-hidden="true">
				{#if pegado}
					<!-- eslint-disable-next-line svelte/no-at-html-tags -->
					<svg viewBox="0 0 24 24" focusable="false">{@html ICONOS[dibujo]}</svg>
					<span class="correos">Herrumbre</span>
				{/if}
				<span class="numero">{numero}</span>
			</span>
		</li>
	{/each}
</ol>

<style>
	ol {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(5.5rem, 1fr));
		gap: var(--esp-3);
		max-width: 60rem;
		margin: var(--esp-4) 0 0;
		padding: var(--esp-4);
		border-radius: var(--radio-puerta);
		background: var(--papel);
		color: var(--texto);
		list-style: none;
	}
	li {
		aspect-ratio: 5 / 6;
		max-width: none;
	}
	.dentro {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		height: 100%;
		padding: 8px 2px;
		font-family: var(--fuente-titulos);
		line-height: 1.2;
	}
	.vacio .dentro {
		border: 2px dashed color-mix(in oklab, var(--borde), transparent 55%);
	}
	/* Los dientes del sello son agujeros alrededor de una hoja más clara. */
	.pegado {
		--fondo: #8a2f3b;
		padding: 6px;
		background:
			radial-gradient(circle, transparent 0 3px, #fffdf4 3.5px) -5px -5px / 10px 10px;
		filter: drop-shadow(0 1px 2px rgb(0 0 0 / 0.35));
	}
	.laton {
		--fondo: #7a5a12;
	}
	.azul {
		--fondo: #1f4e79;
	}
	.verde {
		--fondo: #1f5a46;
	}
	.pegado .dentro {
		background: var(--fondo);
		color: #fffdf4;
	}
	svg {
		width: 2.25rem;
		height: 2.25rem;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.6;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.correos {
		font-size: 0.75rem;
		hyphens: none;
		overflow-wrap: normal;
	}
	.numero {
		font-weight: 700;
	}
</style>
