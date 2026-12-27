<script lang="ts">
	// La maqueta de Herrumbre, dibujada: el suelo, las casas y los 17 edificios, de atrás hacia delante. Es de adorno. Lo
	// que dice (qué parada es cada edificio, cómo va y adónde lleva) está en los enlaces que van encima.
	import type { ParadaDelPlano } from '#lib/plano/paradas.ts';
	import Levantado from './Levantado.svelte';
	import { alSur, ALTO, ANCHO, AVENIDAS, BARCOS, CIUDAD, MAR, MUELLE, PUENTES, RIO, rosa, SITIOS, VIA } from './suelo.ts';

	interface Props {
		paradas: readonly ParadaDelPlano[];
		/** Las paradas que tienen su obra pagada. */
		conObra: ReadonlySet<ParadaDelPlano['parada']>;
	}

	let { paradas, conObra }: Props = $props();

	const deAtras = $derived([...paradas].sort((a, b) => alSur(a.parada) - alSur(b.parada)));
	/** Las filas de casas y, entre ellas, los edificios que les tocan. */
	const filas = $derived(
		CIUDAD.capas.map((capa, i) => ({
			capa,
			suyos: deAtras.filter((p) => {
				const y = alSur(p.parada);
				return y >= (i === 0 ? -Infinity : capa.y) && y < (CIUDAD.capas[i + 1]?.y ?? Infinity);
			})
		}))
	);

	/** Las ventanas, por cuartos: las cajas abiertas y, con la parada terminada, que ninguna llave tenga óxido. */
	const nivel = (p: ParadaDelPlano): number => {
		if (!p.enServicio) return 0;
		if (p.estado === 'terminada') return p.repaso > 0 ? 3 : 4;
		return Math.max(1, Math.floor((p.abiertas / Math.max(p.cajas, 1)) * 4));
	};
	const VIENTOS = rosa(462, 962, 27);
</script>

<svg viewBox="0 0 {ANCHO} {ALTO}" aria-hidden="true" focusable="false">
	<rect class="calles" width={ANCHO} height={ALTO} />
	<path class="manzana" d={CIUDAD.manzanas} />
	<path class="parque" d={CIUDAD.parques} />
	<path class="rio" d={RIO} /><path class="agua" d={RIO} />
	<path class="mar" d={MAR} /><path class="muelle" d={MUELLE} />
	<path class="onda" d="M1000 300q9-6 18 0t18 0M1030 460q9-6 18 0t18 0M960 720q8-5 16 0t16 0M60 930q9-6 18 0t18 0M230 966q9-6 18 0t18 0M560 962q9-6 18 0t18 0M820 984q9-6 18 0t18 0M1090 960q9-6 18 0t18 0M1240 936q9-6 18 0t18 0M1400 972q9-6 18 0t18 0" />
	<path class="barco" d={BARCOS} />
	{#each PUENTES as { tablero, pretil }, i (i)}<path class="tablero" d={tablero} /><path class="pretil" d={pretil} />{/each}
	<path class="carriles" d={AVENIDAS} /><path class="entre" d={AVENIDAS} />
	<path class="balasto" d={VIA} /><path class="traviesas" d={VIA} />
	<path class="carriles" d={VIA} /><path class="entre" d={VIA} />
	<g class="rosa">
		<path class="cerco" d={VIENTOS.cerco} /><path class="punta" d={VIENTOS.punta} /><path class="canto" d={VIENTOS.canto} />
		<text x={VIENTOS.norte[0]} y={VIENTOS.norte[1]}>N</text>
	</g>

	{#each filas as { capa, suyos }, i (i)}
		<g class="casas">
			<path class="copas" d={capa.copas} />
			<path class="lado" d={capa.lado} /><path class="tejaLado" d={capa.tejaLado} />
			<path class="frente" d={capa.frente} /><path class="alto" d={capa.alto} /><path class="teja" d={capa.teja} />
			<path class="ventanas" d={capa.ventanas} />
		</g>
		{#each suyos as p (p.parada)}
			{@const [x, y] = SITIOS[p.parada]!}
			<g transform="translate({x} {y})">
				<Levantado
					parada={p.parada}
					encendido={p.enServicio}
					nivel={nivel(p)}
					obra={conObra.has(p.parada)}
					oxido={p.repaso > 0}
				/>
			</g>
		{/each}
	{/each}
</svg>

<style>
	svg {
		--tierra: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 7%);
		--agua: light-dark(color-mix(in oklab, var(--esmalte), var(--cardenillo) 40%), color-mix(in oklab, var(--esmalte), #041f26 62%));
		--orilla: light-dark(color-mix(in oklab, var(--esmalte), var(--cardenillo) 78%), color-mix(in oklab, var(--esmalte), var(--cardenillo) 46%));
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
	}
	path {
		fill: none;
	}
	.calles {
		fill: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 17%);
	}
	.manzana {
		fill: var(--tierra);
	}
	.parque {
		fill: color-mix(in oklab, var(--tierra), var(--cardenillo) 34%);
	}
	.rio {
		stroke: var(--orilla);
		stroke-width: 64;
	}
	.agua {
		stroke: var(--agua);
		stroke-width: 56;
	}
	.mar {
		fill: var(--agua);
	}
	.muelle {
		fill: var(--orilla);
	}
	.onda {
		stroke: color-mix(in oklab, var(--agua), var(--orilla) 70%);
		stroke-width: 2;
		stroke-linecap: round;
	}
	.barco {
		fill: color-mix(in oklab, var(--orilla), var(--texto) 34%);
	}
	.tablero {
		fill: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 17%);
	}
	.pretil {
		fill: color-mix(in oklab, var(--tierra), var(--texto-tenue) 40%);
	}
	.balasto {
		stroke: color-mix(in oklab, var(--tierra), var(--texto-tenue) 26%);
		stroke-width: 22;
	}
	.traviesas {
		stroke: var(--borde);
		stroke-width: 13;
		stroke-dasharray: 2.5 7;
	}
	.carriles {
		stroke: var(--borde);
		stroke-width: 7;
	}
	.entre {
		stroke: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 17%);
		stroke-width: 4;
	}
	.cerco {
		stroke: var(--pan-de-oro);
		stroke-width: 1.5;
	}
	.punta {
		fill: var(--esmalte-alto);
		stroke: var(--pan-de-oro);
	}
	.canto {
		fill: var(--pan-de-oro);
	}
	.rosa text {
		fill: var(--texto);
		font-family: var(--fuente-titulos);
		font-size: 17px;
		font-weight: 700;
		text-anchor: middle;
		dominant-baseline: middle;
	}

	/* Las casas, de un solo color y bajito: lo que se mira son los edificios de la línea. */
	.casas {
		--casa: color-mix(in oklab, var(--esmalte-alto), var(--texto-tenue) 30%);
	}
	.frente {
		fill: var(--casa);
	}
	.lado {
		fill: color-mix(in oklab, var(--casa), black 20%);
	}
	.alto {
		fill: color-mix(in oklab, var(--casa), var(--esmalte-alto) 45%);
	}
	.teja {
		fill: color-mix(in oklab, var(--casa), var(--herrumbre) 24%);
	}
	.tejaLado {
		fill: color-mix(in oklab, color-mix(in oklab, var(--casa), var(--herrumbre) 24%), black 18%);
	}
	.copas {
		fill: color-mix(in oklab, var(--tierra), var(--cardenillo) 62%);
	}
	.ventanas {
		fill: light-dark(color-mix(in oklab, var(--casa), black 24%), color-mix(in oklab, var(--casa), var(--luz-sodio) 62%));
	}
	/* Con contraste alto, solo los edificios de la línea. */
	:global(:root[data-contraste='alto']) :is(.casas, .manzana, .parque, .rio, .agua, .onda, .barco, .rosa, .balasto, .tablero) {
		display: none;
	}
	:global(:root[data-contraste='alto']) :is(.mar, .calles) {
		fill: var(--esmalte);
	}
</style>
