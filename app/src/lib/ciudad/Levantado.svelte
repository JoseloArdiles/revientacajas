<script lang="ts">
	// Un edificio de la maqueta, con su esquina en (0, 0). De adorno: lo que dice está escrito en su letrero.
	//
	// Encendido tiene su color, sus filetes de oro y sus farolas. Las ventanas se encienden por cuartos (`nivel`): una
	// parte por las cajas abiertas, y todas cuando ninguna llave tiene óxido. A oscuras es una silueta en la niebla.
	import '#lib/caja/materiales.css';
	import type { Parada } from '#lib/nucleo/motor.ts';
	import type { Pieza } from './axonometria.ts';
	import { edificioDe, ESCALA } from './edificios.ts';

	interface Props {
		parada: Parada;
		encendido?: boolean;
		/** Los cuartos de las ventanas que tienen luz: de 0 a 4. */
		nivel?: number;
		/** Su obra ya está pagada. */
		obra?: boolean;
		/** Alguna de sus llaves pide repaso. */
		oxido?: boolean;
	}

	let { parada, encendido = false, nivel = encendido ? 4 : 0, obra = false, oxido = false }: Props = $props();

	const edificio = $derived(edificioDe(parada));
	const piezas = $derived([...edificio.piezas, ...(obra ? edificio.con : edificio.sin)]);
	/** Las encendidas van salteadas: una de cada cuatro, dos de cada cuatro… */
	const TURNO = [0, 2, 1, 3];
	const cuales = (d: Pieza['d'], conLuz: boolean) =>
		typeof d === 'string' ? '' : d.filter((_, i) => TURNO[i % 4]! < nivel === conLuz).join('');
	const pasos = $derived([-5, edificio.ancho + 6]);
	const farola = (u: number) => [ESCALA * (u * 0.94 - 3), ESCALA * (u * 0.212 + 5.3)].map((n) => n.toFixed(1)).join(' ');
</script>

<g
	class={['edificio', { encendido }]}
	data-obra={obra ? parada : undefined}
	style:--foco={edificio.foco && edificio.foco.map((n) => `${n.toFixed(1)}px`).join(' ')}
>
	{#if encendido && nivel > 0}
		{#each pasos as u (u)}<ellipse class="charco" rx="34" ry="21" transform="translate({farola(u)})" />{/each}
	{/if}
	{#each piezas as { clase, d }, i (i)}
		{#if clase === 'luz'}
			{@const apagadas = cuales(d, false)}
			{@const encendidas = cuales(d, true)}
			{#if apagadas}<path class="oscura" d={apagadas} />{/if}
			{#if encendidas}<path class="luz" d={encendidas} />{/if}
		{:else}
			<path class={clase} d={typeof d === 'string' ? d : d.join('')} />
		{/if}
	{/each}
	{#if oxido}
		<g transform="translate({edificio.oxido.map((n) => n.toFixed(1)).join(' ')})">
			<path
				class="oxido"
				d="M-15 1c-1-4 5-4 6-6 3-3 7-1 9-2 5-2 9 1 10 3 4 0 7 3 4 6-2 3-6 2-9 3-4 2-7 2-10 1-5 1-10-1-10-5zM17-5a2.4 1.6 0 1 1 .1 0zM-17 8a1.8 1.2 0 1 1 .1 0z"
			/>
		</g>
	{/if}
	{#each pasos as u (u)}
		<g class="farola" transform="translate({farola(u)})">
			<path class="poste" d="M0 0V-23" />
			{#if encendido && nivel > 0}<circle class="halo" cy="-26" r="10" />{/if}
			<circle class="globo" cy="-26" r="3.4" />
		</g>
	{/each}
</g>

<style>
	.edificio {
		/* A oscuras: el esmalte de la maqueta, con un poco de tinta. */
		--niebla: var(--texto-tenue);
		--papel-de-la-maqueta: color-mix(in oklab, var(--esmalte-alto), var(--esmalte) 30%);
		--muro: color-mix(in oklab, var(--papel-de-la-maqueta), var(--niebla) 24%);
		--piedra: color-mix(in oklab, var(--papel-de-la-maqueta), var(--niebla) 30%);
		--ladrillo: color-mix(in oklab, var(--papel-de-la-maqueta), var(--niebla) 20%);
		--claro: color-mix(in oklab, var(--papel-de-la-maqueta), var(--niebla) 34%);
		--marfilado: color-mix(in oklab, var(--papel-de-la-maqueta), var(--niebla) 38%);
		--tejado: color-mix(in oklab, var(--papel-de-la-maqueta), var(--niebla) 48%);
		--teja: color-mix(in oklab, var(--papel-de-la-maqueta), var(--niebla) 42%);
		--granate-pintado: var(--tejado);
		--cobalto-pintado: var(--tejado);
		--oro-viejo: var(--claro);
		--dentro: color-mix(in oklab, var(--papel-de-la-maqueta), black light-dark(22%, 40%));
		--filete: transparent;
		--fino: color-mix(in oklab, var(--papel-de-la-maqueta), var(--niebla) 52%);
		--verdor: color-mix(in oklab, var(--papel-de-la-maqueta), var(--cardenillo) 40%);
		--bombilla: var(--claro);
		--esfera: var(--claro);
	}
	.encendido {
		--muro: var(--chapa);
		--piedra: light-dark(#d9d0b4, #8f8d74);
		--ladrillo: light-dark(#a8674a, #7d4632);
		--claro: var(--chapa-luz);
		--marfilado: light-dark(#efe6cc, #bdb497);
		--tejado: light-dark(#2c4a41, #0f2a24);
		--teja: light-dark(#7d3a35, #4c2526);
		--granate-pintado: light-dark(#9c3340, #8f2a38);
		--cobalto-pintado: light-dark(#2f5fa0, #2c5188);
		--oro-viejo: var(--pan-de-oro);
		--dentro: light-dark(#1f3a33, #071512);
		--filete: var(--pan-de-oro);
		--fino: light-dark(#23423a, #0b201b);
		--verdor: light-dark(#4f8f74, #3f7a64);
		--bombilla: light-dark(#ffe9b0, #ffe6a8);
		--esfera: var(--marfil-esfera);
	}

	path {
		--c: var(--muro);
		fill: var(--c);
	}
	.piedra {
		--c: var(--piedra);
	}
	.ladrillo {
		--c: var(--ladrillo);
	}
	.claro {
		--c: var(--claro);
	}
	.marfilado {
		--c: var(--marfilado);
	}
	.tejado {
		--c: var(--tejado);
	}
	.teja {
		--c: var(--teja);
	}
	.muro {
		--c: var(--muro);
	}
	.granate {
		--c: var(--granate-pintado);
	}
	.cobalto {
		--c: var(--cobalto-pintado);
	}
	.oroviejo {
		--c: var(--oro-viejo);
	}
	.oxidado {
		--c: color-mix(in oklab, var(--ladrillo), var(--fino) 45%);
	}
	.madera {
		--c: color-mix(in oklab, var(--ladrillo), var(--fino) 30%);
	}
	.lona {
		--c: color-mix(in oklab, var(--piedra), var(--fino) 35%);
	}
	.esmaltado {
		--c: light-dark(#1f6b54, #1f6a54);
	}
	.acero {
		--c: color-mix(in oklab, var(--piedra), var(--fino) 55%);
	}
	.hueco {
		--c: var(--dentro);
	}
	.marfil,
	.encendida {
		--c: var(--esfera);
	}
	.linterna,
	.bombilla,
	.farol {
		--c: var(--bombilla);
	}
	/* La luz viene de la izquierda y de arriba: el costado del este queda en sombra. */
	.lado {
		fill: color-mix(in oklab, var(--c), black 30%);
	}
	.medio {
		fill: color-mix(in oklab, var(--c), black 14%);
	}
	.alto {
		fill: color-mix(in oklab, var(--c), white 13%);
	}
	path.claro:not(.frente) {
		fill: color-mix(in oklab, var(--c), white 7%);
	}
	.sombra {
		fill: rgb(0 0 0 / 0.2);
	}
	.luz {
		fill: light-dark(#ffd98a, var(--luz-sodio));
	}
	.oscura {
		fill: var(--dentro);
	}
	.encendido .oscura {
		fill: light-dark(#5f8577, #17332c);
	}
	.ascua {
		fill: var(--dentro);
	}
	.encendido .ascua {
		fill: #e8743b;
	}
	.planta {
		fill: var(--verdor);
	}
	.fruta {
		fill: #d98a3d;
	}
	.verdoso {
		fill: light-dark(#7fd1a6, #8ce8b4);
	}
	.vidrio {
		fill: light-dark(#e2a83c, #f2b94e);
	}
	.rubi {
		fill: light-dark(#b8394a, #d2495b);
	}
	.mar {
		fill: light-dark(#2f8f86, #46b3a6);
	}
	.vidrio.marfil {
		fill: var(--marfil-esfera);
	}
	.cristal {
		fill: color-mix(in oklab, light-dark(#d5efe6, #8fd0c0), transparent 68%);
	}
	.vidriera {
		fill: color-mix(in oklab, light-dark(#fff3cf, #ffe3a0), transparent 45%);
	}

	/* Lo que son líneas. */
	.hilo,
	.oro,
	.reja,
	.aguja,
	.viga,
	.columna,
	.carril,
	.pilote,
	.sobre,
	.hora,
	.fileteado,
	.neon,
	.tubo {
		fill: none;
		stroke: var(--fino);
		stroke-width: 1.2;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.oro {
		stroke: var(--filete);
		stroke-width: 1.5;
	}
	.viga {
		stroke-width: 2.6;
	}
	.columna {
		stroke-width: 2.2;
	}
	.pilote {
		stroke-width: 4;
	}
	.carril {
		stroke: var(--borde);
		stroke-width: 1.4;
	}
	.aguja {
		stroke: light-dark(#16332c, #16332c);
		stroke-width: 1.7;
	}
	.fileteado {
		stroke: var(--marfil-esfera);
		stroke-width: 1.6;
		stroke-dasharray: 5 2.5 3 2;
	}
	.tubo {
		stroke: var(--placa);
		stroke-width: 3.2;
	}
	.sombreado {
		stroke: var(--placa-canto);
		stroke-width: 5.4;
	}
	.neon {
		stroke: light-dark(#ff8b7a, #ffb3a4);
		stroke-width: 1.7;
	}
	.neon.halo {
		stroke: light-dark(rgb(255 110 90 / 0.35), rgb(255 90 70 / 0.5));
		stroke-width: 5;
	}
	.neon.dorado {
		stroke: var(--luz-sodio);
		stroke-width: 1.2;
	}

	/* La luz de las farolas: de noche hace un charco en el suelo; de día, casi nada. */
	.charco {
		fill: light-dark(rgb(255 236 180 / 0.34), rgb(246 198 107 / 0.16));
	}
	path.charco {
		fill: light-dark(rgb(255 236 180 / 0.45), rgb(246 198 107 / 0.26));
	}
	.verde {
		fill: light-dark(rgb(127 209 166 / 0.3), rgb(140 232 180 / 0.2));
	}
	.poste {
		fill: none;
		stroke: var(--fino);
		stroke-width: 1.8;
	}
	.globo {
		fill: var(--claro);
	}
	.encendido .globo {
		fill: light-dark(#fff4d2, #ffe6a8);
		stroke: light-dark(#b98a2c, transparent);
	}
	.halo {
		fill: light-dark(transparent, rgb(246 198 107 / 0.3));
	}
	/* Tumbada en el tejado, como un desconchón: no es una bandera. */
	.oxido {
		fill: var(--herrumbre);
		stroke: color-mix(in oklab, var(--herrumbre), var(--pan-de-oro) 40%);
		stroke-width: 1.2;
	}
	/* De noche humea; de día, con el horno apagado, se bajan las persianas. */
	.humo {
		fill: light-dark(transparent, rgb(236 240 232 / 0.62));
	}
	.persiana {
		fill: light-dark(#f4ecd4, transparent);
	}
	/* El faro alumbra de noche. Al llegar da una vuelta, y se queda señalando la bocana. */
	.haz {
		fill: light-dark(transparent, rgb(255 230 168 / 0.3));
		transform-box: view-box;
		transform-origin: var(--foco);
		animation: girar 4.5s ease-in-out 1;
	}
	@keyframes girar {
		0%,
		100% {
			transform: scaleX(1);
		}
		50% {
			transform: scaleX(-1) skewY(-8deg);
		}
	}
	:global(:root:not([data-movimiento='completo'])) .haz {
		animation: none;
	}
	:global(:root[data-contraste='alto']) .edificio :is(.charco, .halo, .haz, .sombra) {
		display: none;
	}
</style>
