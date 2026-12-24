<script lang="ts" module>
	import type { PasoGuion } from '#lib/nucleo/laminas.ts';

	type Forma = 'dueno' | 'visita' | 'obra' | 'movido' | 'vaciada' | 'halo';

	/** Las formas que salen en una lámina, en el orden en que se explican. */
	export function formasDe(pasos: readonly PasoGuion[]): Forma[] {
		const salen = new Set<Forma>();
		for (const { pieza, halo } of pasos.flatMap((p) => p.disposicion.nodos)) {
			if (halo) salen.add('halo');
			if (pieza.clase === 'pase') salen.add(pieza.tipo);
			else if (pieza.clase === 'campo' && pieza.movido) salen.add('movido');
			else if (pieza.clase === 'taquilla' && pieza.estado.estado === 'vaciada') salen.add('vaciada');
			else if (pieza.clase === 'casillero') {
				if (pieza.estado.estado === 'vivo') salen.add('dueno');
				if (pieza.estado.estado === 'movido') salen.add('movido');
			}
		}
		return FORMAS.filter(([forma]) => salen.has(forma)).map(([forma]) => forma);
	}

	const FORMAS: readonly [Forma, nombre: string, que: string][] = [
		[
			'dueno',
			'Dueño',
			'Contorno grueso: la variable tiene un valor y es suyo. Si el valor está en la consigna, lleva además la llave de su taquilla.'
		],
		[
			'visita',
			'Pase de visita, `&`',
			'Contorno discontinuo y un ojo: deja mirar el valor, pero no cambiarlo.'
		],
		[
			'obra',
			'Pase de obra, `&mut`',
			'Contorno doble y una llave inglesa: deja cambiar el valor. Mientras dura, nadie más lo toca.'
		],
		[
			'movido',
			'Movido',
			'Trama rayada, el sello «Movido» y un gancho vacío: ha entregado su llave y ya no se puede usar.'
		],
		[
			'vaciada',
			'Taquilla vaciada',
			'Contorno punteado: su dueño ha salido y lo que había se ha soltado.'
		],
		['halo', 'Lo que cambia', 'Un cerco de latón alrededor de lo que ha cambiado en este paso.']
	];
</script>

<script lang="ts">
	// «Qué significa cada forma» (plan 4.7.4): solo las que salen en esta lámina, dibujadas igual que en ella.
	import Texto from '#lib/texto/Texto.svelte';
	import Definiciones from './Definiciones.svelte';

	let { formas }: { formas: Forma[] } = $props();

	const id = $props.id();
</script>

<ul role="list">
	{#each FORMAS.filter(([forma]) => formas.includes(forma)) as [forma, nombre, que], i (forma)}
		<li>
			<svg class={forma} viewBox="0 0 64 44" aria-hidden="true" focusable="false">
				{#if i === 0}<Definiciones prefijo={id} />{/if}
				<rect class="caja" x="4" y="4" width="56" height="36" rx="5" fill="url(#{id}-rayado)" />
				{#if forma === 'dueno'}
					<use href="#{id}-llave" x="20" y="10" width="24" height="24" />
				{:else if forma === 'visita'}
					<use href="#{id}-ojo" x="20" y="10" width="24" height="24" />
				{:else if forma === 'obra'}
					<rect class="doble" x="8.5" y="8.5" width="47" height="27" rx="3" />
					<use href="#{id}-llave-inglesa" x="21" y="11" width="22" height="22" />
				{:else if forma === 'movido'}
					<use href="#{id}-gancho" x="20" y="10" width="24" height="24" />
				{:else if forma === 'halo'}
					<rect class="dentro" x="11" y="11" width="42" height="22" rx="3" />
				{/if}
			</svg>
			<span><strong><Texto texto={nombre} />.</strong> <Texto texto={que} /></span>
		</li>
	{/each}
</ul>

<style>
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr));
		gap: var(--esp-3) var(--esp-5);
		margin: 0;
		padding: var(--esp-2) 0 0;
		list-style: none;
	}
	li {
		display: flex;
		gap: var(--esp-3);
		align-items: flex-start;
		font-size: 1rem;
	}
	/* Los mismos colores y trazos que en `piel/herrumbre/Pieza.svelte`. */
	svg {
		--color: var(--mem-dueno);
		flex: none;
		width: 4rem;
		fill: none;
		stroke: var(--color);
		stroke-width: 2.2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.caja {
		stroke-width: 3;
	}
	svg:not(.movido) .caja {
		fill: var(--pizarra);
	}
	.visita {
		--color: var(--mem-compartido);
	}
	.visita .caja {
		stroke-dasharray: 5 3;
		stroke-linecap: butt;
	}
	.obra {
		--color: var(--mem-mutable);
	}
	.obra .caja {
		stroke-width: 2.5;
	}
	.doble {
		stroke-width: 1.5;
	}
	.movido,
	.vaciada {
		--color: var(--mem-movido);
	}
	.movido .caja {
		stroke-width: 1.5;
	}
	.vaciada .caja {
		stroke-width: 2;
		stroke-dasharray: 2 5;
	}
	.halo .caja {
		stroke: var(--laton);
		stroke-width: 4;
		opacity: 0.65;
	}
	.halo .dentro {
		stroke: var(--borde);
		stroke-width: 1.5;
	}
</style>
