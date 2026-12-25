<script lang="ts" module>
	import type { PasoGuion } from '#lib/nucleo/laminas.ts';

	type Forma =
		| 'ventanilla'
		| 'fotocopia'
		| 'salida'
		| 'caja-vacia'
		| 'selector'
		| 'apartado'
		| 'ficha'
		| 'no-encaja'
		| 'portero'
		| 'cajon'
		| 'apagada'
		| 'falta'
		| 'dueno'
		| 'visita'
		| 'obra'
		| 'movido'
		| 'vaciada'
		| 'halo';

	/** Las formas que salen en una lámina, en el orden en que se explican. */
	export function formasDe(pasos: readonly PasoGuion[]): Forma[] {
		const salen = new Set<Forma>();
		for (const { pieza, halo } of pasos.flatMap((p) => p.disposicion.nodos)) {
			if (halo) salen.add('halo');
			if (pieza.clase === 'pase') salen.add(pieza.tipo);
			else if (pieza.clase === 'campo' && pieza.movido) salen.add('movido');
			else if (pieza.clase === 'taquilla' && pieza.estado.estado === 'vaciada') salen.add('vaciada');
			else if (pieza.clase === 'puesto') {
				salen.add(pieza.entrada ? 'ventanilla' : 'salida');
				if (pieza.copia) salen.add('fotocopia');
				if (pieza.valor === '()') salen.add('caja-vacia');
			} else if (pieza.clase === 'selector') salen.add(pieza.apartado ? 'apartado' : 'selector');
			else if (pieza.clase === 'ficha') salen.add('ficha');
			else if (pieza.clase === 'rampa') {
				if (pieza.estado === 'mal') salen.add('no-encaja');
				if (pieza.estado === 'apagada' || pieza.estado === 'falta') salen.add(pieza.estado);
				if (pieza.portero) salen.add('portero');
				if (pieza.resto) salen.add('cajon');
			} else if (pieza.clase === 'casillero') {
				if (pieza.estado.estado === 'vivo') salen.add('dueno');
				if (pieza.estado.estado === 'movido') salen.add('movido');
			}
		}
		return FORMAS.filter(([forma]) => salen.has(forma)).map(([forma]) => forma);
	}

	const FORMAS: readonly [Forma, nombre: string, que: string][] = [
		[
			'ventanilla',
			'Ventanilla',
			'Un arco con su rótulo: por ahí entra lo que se le da a una función. Hay una por parámetro.'
		],
		[
			'fotocopia',
			'Fotocopia',
			'Dos hojas, una encima de otra: entra una copia del valor. El original se queda en su casillero, y una línea de puntos dice cuál es.'
		],
		[
			'salida',
			'Mostrador de salida',
			'Una mesa con el tipo que promete la función: ahí deja su resultado.'
		],
		[
			'caja-vacia',
			'Caja vacía, `()`',
			'Una caja abierta y sin nada: lo que queda cuando la última línea acaba en `;`.'
		],
		[
			'selector',
			'Selector, `enum`',
			'Un dial con sus posiciones: la aguja apunta siempre a una sola. Entre paréntesis o llaves, lo que lleva dentro cada una.'
		],
		[
			'apartado',
			'Apartado, `Option`',
			'Un buzón con un papel dentro si es `Some`, y vacío si es `None`. Cerrado, si todavía no se ha mirado.'
		],
		[
			'ficha',
			'Ficha',
			'El valor que se reparte. Baja por el tubo y entra por la primera rampa en la que encaja.'
		],
		[
			'no-encaja',
			'No encaja',
			'Una ✕ en la bandeja: la ficha ha probado esa rampa y ha seguido bajando.'
		],
		[
			'portero',
			'Portero, `if`',
			'Una barrera en la rampa: además de encajar, tiene que cumplirse la condición. Solo entonces se levanta.'
		],
		['cajon', 'Cajón de restos', 'Una caja en vez de una bandeja: recoge todo lo que llegue hasta ella.'],
		[
			'apagada',
			'Rampa sin fichas',
			'Un triángulo de aviso y el carril a puntos: las rampas de encima se las llevan todas.'
		],
		[
			'falta',
			'Rampa que falta',
			'Contorno rojo a trazos y un «?»: hay una posición sin rampa, y el Escribano no deja empezar.'
		],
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
				{:else if forma === 'ventanilla'}
					<path d="M22 36V24a10 10 0 0 1 20 0v12" />
				{:else if forma === 'fotocopia'}
					<use href="#{id}-fotocopia" x="20" y="10" width="24" height="24" />
				{:else if forma === 'salida'}
					<path d="M12 23h40M17 23v13M47 23v13" />
				{:else if forma === 'caja-vacia'}
					<path d="M18 19v14h28V19M18 19l-6 -6M46 19l6 -6" />
				{:else if forma === 'selector'}
					<circle cx="32" cy="22" r="13" />
					<path class="relleno" d="M32 12l3.5 8h-7z" />
				{:else if forma === 'apartado'}
					<path d="M20 12h24v20H20z" />
					<path class="relleno" d="M26 17h12v10H26z" />
				{:else if forma === 'ficha'}
					<circle cx="32" cy="22" r="12" />
					<circle class="canto" cx="32" cy="22" r="9" />
					<circle class="relleno" cx="32" cy="22" r="3.5" />
				{:else if forma === 'no-encaja'}
					<path class="bandeja" d="M20 24q1 11 12 11t12 -11" />
					<path class="mal" d="M27 12l10 10m0 -10l-10 10" />
				{:else if forma === 'portero'}
					<path d="M44 34V14M44 22H16" />
					<path class="mal rayas" d="M44 22H16" />
				{:else if forma === 'cajon'}
					<path d="M18 13v20h28V13M18 26h28" />
				{:else if forma === 'apagada'}
					<path d="M32 11l11 19H21zM32 18v5m0 3v.5" />
				{:else if forma === 'falta'}
					<path class="mal" d="M27 17q0 -5 5 -5t5 5q0 3 -5 5v3m0 5v.5" />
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
	:is(.ventanilla, .fotocopia, .salida, .caja-vacia) {
		--color: var(--laton);
	}
	:is(.selector, .apartado, .ficha, .no-encaja, .portero, .cajon) {
		--color: var(--texto-tenue);
	}
	:is(.ventanilla, .fotocopia, .salida, .caja-vacia, .selector, .apartado, .ficha, .no-encaja, .portero, .cajon)
		.caja {
		stroke: var(--borde);
		stroke-width: 1.5;
	}
	.apagada {
		--color: var(--aviso);
	}
	.apagada .caja {
		stroke: var(--borde);
		stroke-width: 1.5;
		stroke-dasharray: 2 4;
	}
	.falta .caja {
		stroke: var(--error);
		stroke-width: 2;
		stroke-dasharray: 5 4;
	}
	.relleno {
		fill: var(--laton);
		stroke: none;
	}
	.canto {
		stroke-width: 4;
		stroke-dasharray: 4 4;
		stroke-linecap: butt;
	}
	.mal {
		stroke: var(--error);
		stroke-width: 3;
	}
	.rayas {
		stroke-width: 5;
		stroke-dasharray: 4 4;
		stroke-linecap: butt;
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
