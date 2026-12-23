<script lang="ts">
	// El dial de la caja (CMP-01): esfera de marfil, bisel de latón y una aguja que apunta a la opción
	// elegida. El control de verdad es el grupo de opciones; esto es su eco, así que el lector de pantalla y la
	// tecla Tab se lo saltan. Con el ratón, pulsar una marca elige su opción.
	import { angulos, caminoCorto, DE_CIFRAS, dientes, polar } from './dial.ts';
	import type { DialDelReto } from './tipos.ts';

	interface Props {
		dial: DialDelReto;
		/** Después de probar: si la elegida era buena. */
		resultado?: 'bien' | 'mal';
		alElegir?: (posicion: number) => void;
	}

	let { dial, resultado, alElegir }: Props = $props();

	const id = $props.id();
	const lugares = $derived(
		dial.cifras ? DE_CIFRAS : angulos(dial.posiciones, dial.deCompila)
	);
	const sectores = $derived(
		dial.deCompila === undefined
			? []
			: [
					{ texto: 'compila', desde: -88, hasta: -2 },
					{ texto: 'no compila', desde: 2, hasta: 88 }
				]
	);
	/** El borde del dibujo: los rótulos de los sectores van por fuera del bisel. */
	const borde = $derived(sectores.length > 0 ? 162 : 128);

	// En reposo, la aguja mira abajo: lejos de cualquier respuesta. Se guarda el ángulo sin recortar a 360
	// para girar siempre por el camino corto.
	let angulo = 180;
	const giro = $derived.by(() => {
		const antes = angulo;
		const cual = dial.elegida === undefined ? 180 : (lugares[dial.elegida] ?? 180);
		angulo = caminoCorto(antes, cual);
		const recorrido = Math.abs(angulo - antes);
		return { angulo, pasos: dientes(recorrido), saltos: Math.max(1, Math.round(recorrido / 45)) };
	});

	const arco = (radio: number, desde: number, hasta: number) => {
		const [x1, y1] = polar(radio, desde);
		const [x2, y2] = polar(radio, hasta);
		return `M${x1} ${y1}A${radio} ${radio} 0 0 1 ${x2} ${y2}`;
	};
	// Las 100 marcas de la esfera: largas cada 10 y medianas cada 5.
	const marca = (i: number) => {
		const largo = i % 10 === 0 ? 14 : i % 5 === 0 ? 10 : 6;
		return `M${polar(97, i * 3.6).join(' ')}L${polar(97 - largo, i * 3.6).join(' ')}`;
	};
	const MARCAS = Array.from({ length: 100 }, (_, i) => marca(i)).join('');
	const NUMEROS = Array.from({ length: 10 }, (_, i) => {
		const [x, y] = polar(70, i * 36);
		return { x, y, giro: `rotate(${i * 36} ${x} ${y})`, texto: i * 10 };
	});
</script>

<svg
	viewBox="{-borde} {-borde} {borde * 2} {borde * 2}"
	aria-hidden="true"
	focusable="false"
	data-testid="dial"
	data-elegida={dial.elegida}
>
	<defs>
		<linearGradient id="{id}-bisel" x1="0" y1="0" x2="1" y2="1">
			<stop offset="0" stop-color="#F6DE9C" /><stop offset=".28" stop-color="#E2BC5E" />
			<stop offset=".5" stop-color="#B98E35" /><stop offset=".72" stop-color="#E9C870" />
			<stop offset="1" stop-color="#9C7428" />
		</linearGradient>
	</defs>
	{#each sectores as { texto, desde, hasta } (texto)}
		<path id="{id}-{desde}" d={arco(141, desde, hasta)} fill="none" />
		<path class="raya" d={arco(128, desde + 4, hasta - 4)} />
		<text class="sector"><textPath href="#{id}-{desde}" startOffset="50%">{texto}</textPath></text>
	{/each}
	<circle r="124" fill="url(#{id}-bisel)" stroke="#6B4E14" stroke-width="1.5" />
	<circle r="99" fill="var(--marfil-esfera)" stroke="#6B4E14" stroke-width="2" />
	<g
		class="giro"
		style:transform="rotate({giro.angulo}deg)"
		style:--saltos={giro.saltos}
		style:transition-timing-function="steps({giro.pasos}, end)"
	>
		<path d={MARCAS} stroke="var(--tinta-esfera)" stroke-width="1.4" />
		{#each NUMEROS as n (n.texto)}
			<text class="numero" x={n.x} y={n.y} transform={n.giro}>{n.texto}</text>
		{/each}
		<path class="aguja" d="M0-94 13-26A28 28 0 1 1-13-26Z" />
		<circle r="7" fill="#7E5C1C" />
	</g>
	{#each lugares as lugar, i (i)}
		{@const [x, y] = polar(112, lugar)}
		{@const elegida = i === dial.elegida}
		<!-- El teclado y el lector de pantalla tienen las mismas opciones en el grupo de al lado. -->
		<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
		<g
			class={['marca', elegida && 'elegida', elegida && resultado]}
			class:pulsable={!!alElegir}
			onclick={() => alElegir?.(i)}
		>
			<circle cx={x} cy={y} r="13" />
			<text {x} y={y + 5.5}>{dial.cifras ? i : i + 1}</text>
		</g>
	{/each}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: auto;
		overflow: visible;
		filter: drop-shadow(0 6px 10px var(--sombra-puerta));
	}
	.giro {
		transition: transform calc(var(--dur-salto-dial) * var(--saltos));
	}
	text {
		text-anchor: middle;
	}
	.numero {
		fill: var(--tinta-esfera);
		font: 700 13px var(--fuente-titulos);
		dominant-baseline: central;
	}
	/* Bronce y no latón: una aguja de latón no se distinguiría bien sobre el marfil (1,48:1). */
	.aguja {
		fill: #7a5a10;
		stroke: #e2bc5e;
		stroke-width: 2;
		stroke-linejoin: round;
	}
	.marca circle {
		fill: #f4e3b0;
		stroke: #6b4e14;
		stroke-width: 1.5;
	}
	.marca text {
		fill: var(--tinta-esfera);
		font: 700 15px var(--fuente-texto);
	}
	.pulsable {
		cursor: pointer;
	}
	.elegida circle {
		fill: var(--tinta-esfera);
		stroke: var(--tinta-esfera);
	}
	.elegida text {
		fill: #f4db94;
	}
	.bien circle {
		stroke: var(--exito);
		stroke-width: 4;
	}
	.mal circle {
		stroke: var(--error);
		stroke-width: 4;
	}
	.sector {
		fill: var(--texto-tenue);
		font: 600 15px var(--fuente-texto);
	}
	.raya {
		fill: none;
		stroke: var(--borde);
		stroke-width: 2;
		stroke-linecap: round;
	}
	:global(:root[data-contraste='alto']) svg {
		filter: none;
	}
</style>
