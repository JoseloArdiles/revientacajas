<script lang="ts" module>
	import type { VistaParada } from '#lib/nucleo/motor.ts';

	/** Los del núcleo, menos el de quien no tiene (el prólogo y el Banco Central). */
	export type EstadoDelPestillo = Exclude<VistaParada['pestillo'], 'ninguno'>;

	/** Lo que enseña cada parada de la Línea 1, de la 1 a la 15, en una palabra o dos (canon c.1). */
	export const GRABADOS = [
		'let y mut',
		'tipos',
		'funciones',
		'bucles',
		'mover',
		'préstamos',
		'struct',
		'enum',
		'módulos',
		'Vec',
		'Result',
		'traits',
		'lifetimes',
		'pruebas',
		'closures'
	];
</script>

<script lang="ts">
	// Un pestillo de la cámara del Banco Central (ART-U13): arriba, el cerradero abierto en el marco; debajo, el
	// pasador de hierro. Echado, el pasador llena el cerradero. Retirado, ha bajado y por el hueco sale luz de
	// sodio, y lleva atornillada una chapa de latón con el concepto. Dorado, la chapa es de pan de oro y acaba en
	// punta: todas las llaves de esa parada han estado pulidas.
	//
	// Ocupa el ancho que le den. Es solo el dibujo: quien lo usa escribe al lado lo que significa.
	import './materiales.css';

	interface Props {
		estado: EstadoDelPestillo;
		/** El concepto que lo abre. Sin él, el pasador va liso: en estrecho no cabría. */
		grabado?: string;
		/** Es el de la parada en la que se está. */
		enCurso?: boolean;
		/** Se acaba de retirar: se le ve bajar. Los demás están siempre quietos. */
		recien?: boolean;
	}

	let { estado, grabado, enCurso = false, recien = false }: Props = $props();
</script>

<span class={['pestillo', estado, { 'en-curso': enCurso, 'con-grabado': grabado, recien }]} aria-hidden="true">
	<span class="cerradero"></span>
	<span class="pasador">
		<span class="chapa" translate="no">{grabado}</span>
	</span>
</span>

<style>
	.pestillo {
		position: relative;
		display: block;
		overflow: hidden;
		height: var(--alto-pestillo, 3.5rem);
		border-radius: 4px;
		/* El marco, la junta por la que corta la puerta y la guía del pasador. */
		background:
			linear-gradient(
				180deg,
				var(--chapa) calc(27% - 3px),
				rgb(0 0 0 / 0.75) 0 27%,
				var(--chapa-luz) 0 calc(27% + 1px),
				var(--chapa-sombra) 0
			),
			var(--chapa);
		box-shadow:
			inset 0 1px 0 rgb(255 255 255 / 0.28),
			inset 0 -2px 0 rgb(0 0 0 / 0.3);
	}
	/* La guía por la que corre el pasador. */
	.pestillo::before {
		content: '';
		position: absolute;
		inset: 27% 9% 5%;
		border-radius: 2px;
		background: var(--hueco);
		box-shadow: inset 0 2px 3px rgb(0 0 0 / 0.6);
	}
	.cerradero {
		position: absolute;
		inset: 6% 12% auto;
		height: 17%;
		border-radius: 2px;
		background: var(--hueco);
		box-shadow:
			inset 0 2px 3px rgb(0 0 0 / 0.7),
			0 1px 0 rgb(255 255 255 / 0.16);
	}
	.pasador {
		position: absolute;
		inset: 8% 17% 27%;
		display: grid;
		place-items: center;
		border-radius: 3px 3px 2px 2px;
		background:
			linear-gradient(180deg, rgb(255 255 255 / 0.5), transparent 3px),
			linear-gradient(
				90deg,
				var(--hierro-sombra),
				var(--hierro-claro) 24%,
				var(--hierro-luz) 38%,
				var(--hierro) 68%,
				var(--hierro-sombra)
			);
		box-shadow: 0 2px 2px rgb(0 0 0 / 0.5);
	}
	/* Los porcentajes de `translate` son del propio pasador, que mide el 65 % del alto. */
	:is(.retirado, .dorado) .pasador {
		transform: translateY(33%);
	}
	:is(.retirado, .dorado) .cerradero {
		background: radial-gradient(
			ellipse 75% 95% at 50% 60%,
			var(--metal-luz),
			var(--luz-sodio) 55%,
			color-mix(in oklab, var(--luz-sodio), var(--hueco) 55%)
		);
		box-shadow:
			inset 0 1px 2px rgb(0 0 0 / 0.45),
			0 0 9px 1px color-mix(in srgb, var(--luz-sodio) 70%, transparent);
	}
	.chapa {
		display: grid;
		place-items: center;
		width: 74%;
		height: 34%;
		border-radius: 2px;
		writing-mode: vertical-rl;
		rotate: 180deg;
		font-family: var(--fuente-titulos);
		font-size: 0.8125rem;
		font-weight: 600;
		line-height: 1;
		white-space: nowrap;
		hyphens: none;
	}
	.con-grabado .chapa {
		height: 90%;
	}
	/* Echado, el nombre está grabado en el propio hierro y se ve menos: un canto oscuro y otro con luz. */
	.echado .chapa {
		color: rgb(0 0 0 / 0.8);
		text-shadow: 0 -1px 0 rgb(255 255 255 / 0.36);
	}
	:is(.retirado, .dorado) .chapa {
		background: linear-gradient(90deg, var(--metal-medio), var(--metal-claro) 40%, var(--metal));
		box-shadow:
			inset 0 0 0 1px var(--metal-sombra),
			0 1px 2px rgb(0 0 0 / 0.5);
		color: var(--tinta-esfera);
	}
	.dorado .chapa {
		background: linear-gradient(
			90deg,
			var(--pan-de-oro),
			color-mix(in oklab, var(--pan-de-oro), white 62%) 42%,
			var(--pan-de-oro)
		);
		box-shadow:
			inset 0 0 0 2px var(--metal-sombra),
			inset 0 0 0 3.5px color-mix(in oklab, var(--pan-de-oro), white 55%);
	}
	/* La chapa dorada es más larga y acaba en punta: si no, solo cambiaría el color. */
	.dorado .chapa {
		width: 80%;
		height: 78%;
		clip-path: polygon(50% 0, 100% 24%, 100% 76%, 50% 100%, 0 76%, 0 24%);
	}
	.dorado.con-grabado .chapa {
		width: 74%;
		height: 96%;
		clip-path: polygon(50% 0, 100% 9%, 100% 91%, 50% 100%, 0 91%, 0 9%);
	}
	.en-curso {
		outline: 2px solid var(--laton);
		outline-offset: 1px;
	}
	.recien .pasador {
		animation: bajar var(--dur-media) 80ms var(--curva-mecanica) both;
	}
	@keyframes bajar {
		from {
			transform: none;
		}
	}
	:global(:root[data-movimiento='reducido']) .pasador {
		animation: none;
	}
	:global(:root[data-contraste='alto']) .pestillo {
		background: var(--hueco);
		box-shadow: inset 0 0 0 1px var(--texto);
	}
</style>
