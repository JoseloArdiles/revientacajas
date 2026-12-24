<script lang="ts">
	// Lo que ha contestado una caja clásica: cada intento con lo que dice de cada cifra.
	import type { Intento, Pista } from '#lib/nucleo/motor.ts';

	interface Props {
		intentos: readonly Intento[];
		/** Solo los signos, con lo que quiere decir cada uno debajo: donde hay cuatro o cinco cifras no caben las palabras. */
		conSignos?: boolean;
	}
	let { intentos, conSignos = false }: Props = $props();

	/** Lo que quiere decir cada marca. El signo es el de la terminal, y nunca va solo. */
	const MARCAS: Record<Pista, { signo: string; texto: string }> = {
		EnSuSitio: { signo: '#', texto: 'en su sitio' },
		EnOtroSitio: { signo: '~', texto: 'en otra rueda' },
		NoEsta: { signo: '·', texto: 'no está' }
	};
</script>

<ol class={{ conSignos }}>
	{#each intentos as intento, i (i)}
		<li style:--cifras={intento.cifras.length}>
			{#each intento.cifras as cifra, k (k)}
				{@const pista = intento.pistas[k] ?? 'NoEsta'}
				<span class="respuesta {pista}">
					<strong>{cifra}</strong>
					<span class="signo" aria-hidden="true">{MARCAS[pista].signo}</span>
					<span class={conSignos ? 'solo-lector' : 'que'}>{MARCAS[pista].texto}</span>
				</span>
			{/each}
		</li>
	{/each}
</ol>
{#if conSignos}
	<p aria-hidden="true">
		{#each Object.values(MARCAS) as { signo, texto } (signo)}
			<span><strong>{signo}</strong> {texto}</span>
		{/each}
	</p>
{/if}

<style>
	ol {
		display: grid;
		gap: var(--esp-2);
		margin: 0;
		padding: 0;
		list-style: none;
		counter-reset: intento;
	}
	li {
		display: grid;
		grid-template-columns: 1.5rem repeat(var(--cifras), minmax(0, 1fr));
		gap: var(--esp-2);
		align-items: center;
		max-width: none;
		counter-increment: intento;
	}
	li::before {
		content: counter(intento);
		color: var(--texto-tenue);
		text-align: right;
	}
	.respuesta {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0 var(--esp-2);
		min-height: var(--zona-pulsable);
		padding: var(--esp-2) var(--esp-3);
		border-radius: var(--radio-campo);
		background: var(--pizarra);
		box-shadow: inset 0 -3px 0 var(--color);
		line-height: 1.3;
		--color: var(--borde);
	}
	.respuesta strong,
	.signo {
		font-family: var(--fuente-codigo);
		font-size: 1.375rem;
	}
	.signo {
		color: var(--color);
		font-weight: 700;
	}
	.que {
		font-size: 1rem;
	}
	.EnSuSitio {
		--color: var(--exito);
	}
	.EnOtroSitio {
		--color: var(--laton);
	}
	.NoEsta {
		color: var(--texto-tenue);
	}
	.conSignos .respuesta {
		justify-content: center;
	}
	p {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-1) var(--esp-4);
		margin: 0;
		font-size: 1rem;
	}
	p strong {
		font-family: var(--fuente-codigo);
	}
</style>
