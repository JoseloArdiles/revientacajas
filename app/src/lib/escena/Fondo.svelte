<script lang="ts">
	// El sitio donde pasa una escena (F00 a F15 y los tres del Banco), dibujado como un decorado: el cielo, lo de lejos, lo de
	// en medio y lo de delante. De noche lo encienden las farolas; de día entra la luz por los cristales.
	//
	// Es un adorno: nada de lo que hay que saber está solo aquí.
	import '#lib/caja/materiales.css';
	import type { Parada } from '#lib/nucleo/motor.ts';

	interface Propiedades {
		parada: Parada;
		/**
		 * En el Archivo Municipal, la sala: con `p06b`, la de recortes; si no, la de las ventanillas. En el Banco Central, `camara` o
		 * `epilogo`; si no, el vestíbulo.
		 */
		sala?: string;
		/** En una franja se ve el centro del decorado; si no, se recorta por arriba y el suelo queda siempre a la vista. */
		franja?: boolean;
	}

	let { parada, sala, franja = false }: Propiedades = $props();

	const id = $props.id();
	const serie = (n: number) => Array.from({ length: n }, (_, i) => i);
	/** El hueco de un ventanal del Archivo, con el centro en `x`. */
	const ventanal = (x: number) => `M${x - 52} 346V74A52 52 0 0 1 ${x + 52} 74V346Z`;
	/** Las losas claras de un suelo ajedrezado, en perspectiva, desde y = 440. */
	const LOSAS = [440, 460, 486, 520]
		.slice(0, -1)
		.flatMap((y, f) => {
			const hasta = [460, 486, 520][f]!;
			const x = (n: number, alto: number) => (600 + ((n * 64 - 32) * (alto - 260)) / 180).toFixed(0);
			return serie(26)
				.map((i) => i - 12)
				.filter((i) => (i + f) % 2 === 0)
				.map((i) => `M${x(i, y)} ${y}H${x(i + 1, y)}L${x(i + 1, hasta)} ${hasta}H${x(i, hasta)}Z`);
		})
		.join('');
	/** Lo que deja pasar una persiana, de `x` a `x + ancho`: tiras de luz que se tuercen `cae` hacia un lado al bajar. */
	const tiras = (x: number, y: number, ancho: number, cuantas: number, paso: number, cae: number) =>
		serie(cuantas)
			.map((i) => `M${x + i * cae} ${y + i * paso}h${ancho}l${cae * 0.55} ${paso * 0.55}h${-ancho}Z`)
			.join('');
	/** Un ventanal del Casino, con el centro en x = 0, y la mitad de lo que mide de ancho a esa altura. */
	const ARCADA = 'M-56 352V100A56 56 0 0 1 56 100V352Z';
	const mitad = (y: number) => (y < 100 ? Math.sqrt(56 ** 2 - (100 - y) ** 2) : 56).toFixed(0);
	/** Los números rojos de la ruleta, y su sitio en el paño: tres filas, y el 1 abajo a la izquierda. */
	const ROJOS = [1, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36];
	const casilla = (n: number) => `M${Math.floor((n - 1) / 3) * 20 + 2} ${(2 - ((n - 1) % 3)) * 20 + 2}h16v16h-16z`;
	/** El dibujo del papel de la pared, a tresbolillo, menos donde lo tapan las cortinas de los dos ventanales. */
	const PAPEL = serie(6)
		.flatMap((f) => serie(25).map((c) => [c * 50 + (f % 2) * 25, 44 + f * 52] as const))
		.filter(([x]) => Math.abs(Math.abs(x - 600) - 195) > 86)
		.map(([x, y]) => `M${x} ${y}q9 11 0 24q-9-13 0-24z`)
		.join('');
	/** El dibujo de la alfombra: cuatro filas de rombos, más grandes cuanto más cerca. */
	const ROMBOS = [450, 465, 484, 508]
		.flatMap((y, f) => {
			const [ancho, alto] = [[52, 5], [66, 7], [84, 9], [108, 12]][f] as [number, number];
			return serie(27).map((i) => `M${600 + (i - 13 + (f % 2) / 2) * ancho} ${y - alto}l${ancho * 0.3} ${alto}-${ancho * 0.3} ${alto}-${ancho * 0.3}-${alto}z`);
		})
		.join('');
	/** Un balaústre de mármol, de 24 de alto. */
	const balaustre = (x: number, y: number) => `M${x - 2.5} ${y}c-5 6-5 12 0 17v7h5v-7c5-5 5-11 0-17z`;
	/** La escalera del Ayuntamiento: dónde empieza cada peldaño, más alto cuanto más cerca, y lo que mide desde el centro. */
	const PELDANOS = serie(10).map((i) => 326 + 10 * i + 0.55 * i * (i - 1));
	const tramo = (y: number, arriba = 118, crece = 0.54) => arriba + (y - 326) * crece;
	const deLadoALado = (y: number, alto: number, ancho: number) => `M${(600 - ancho).toFixed(1)} ${y.toFixed(1)}H${(600 + ancho).toFixed(1)}v${alto}H${(600 - ancho).toFixed(1)}Z`;
	/** El dibujo de la moqueta del hotel: cuatro filas de abanicos, que se montan como escamas, más grandes cuanto más cerca. */
	const ABANICOS = [460, 477, 498, 524]
		.flatMap((y, f) => {
			const [ancho, alto] = [[50, 9], [62, 12], [78, 16], [98, 20]][f] as [number, number];
			return serie(26).flatMap((i) => {
				const x = 600 + (i - 12.5 + (f % 2) / 2) * ancho;
				return [0.5, 0.31, 0.12].map((r) => `M${(x - ancho * r).toFixed(1)} ${y}a${(ancho * r).toFixed(1)} ${(alto * r * 2).toFixed(1)} 0 0 1 ${(ancho * r * 2).toFixed(1)} 0`);
			});
		})
		.join('');
	/** La esfera del ascensor: los pisos, de izquierda a derecha, y el ángulo de cada uno. */
	const PISOS = ['B', '1', '2', '3', '4', '5'].map((piso, i) => [piso, 168 - i * 31.2] as const);
	/** Dónde cae ese ángulo, a `radio` del centro. */
	const enArco = (grados: number, radio: number) =>
		[radio * Math.cos((grados * Math.PI) / 180), -radio * Math.sin((grados * Math.PI) / 180)].map((n) => Number(n.toFixed(1))) as [number, number];
	/** La reja del ascensor: varillas de arriba abajo y, entre una y otra, las tijeras que la pliegan. */
	const VARILLAS = serie(9).map((i) => `M${548 + i * 15.5} 240V438`).join('');
	const TIJERAS = serie(8)
		.flatMap((i) => serie(4).map((f) => [548 + i * 15.5, 240 + f * 49.5] as const))
		.map(([x, y]) => `M${x} ${y}l15.5 49.5M${x + 15.5} ${y}l-15.5 49.5`)
		.join('');
	/** Las casillas de las llaves, tres filas de ocho: en unas cuelga la llave, en otras espera una carta y el resto están vacías. */
	const CASILLAS = [' l lc l ', 'l cl  lc', 'lc  llcl'].flatMap((fila, f) => [...fila].map((hay, c) => [hay, 48 + c * 38, 214 + f * 36] as const));
	const conCosa = (cual: string, dibujo: (x: number, y: number) => string) =>
		CASILLAS.filter(([hay]) => hay === cual).map(([, x, y]) => dibujo(x, y)).join('');
	/** El clasificador de Correos, cinco filas de nueve: una carta, un fajo, un sobre de avión o nada. */
	const CLASIFICADOR = ['cf cafc c', 'fcc fa cf', 'c fcc fca', 'fa cf ccf', 'ccf caf c'].flatMap((fila, f) => [...fila].map((hay, c) => [hay, 28 + c * 35, 192 + f * 29] as const));
	const conCarta = (cuales: string, dibujo: (x: number, y: number) => string) =>
		CLASIFICADOR.filter(([hay]) => cuales.includes(hay)).map(([, x, y]) => dibujo(x, y)).join('');
	/** Por dónde van los cuatro tubos neumáticos: el primero, a la izquierda; los demás cruzan el techo, y uno baja a la mesa. */
	const TUBOS = [
		'M404 254V142A22 22 0 0 0 382 120H-20',
		'M437 254V96A22 22 0 0 1 459 74H1220',
		'M470 254V119A22 22 0 0 1 492 97H1220',
		'M503 254V142A22 22 0 0 1 525 120H842A22 22 0 0 1 864 142V306'
	].join('');
	/** Lo que lleva escrito la cinta del telégrafo, en morse: el nombre de la ciudad. */
	const HERRUMBRE = ['....', '.', '.-.', '.-.', '..-', '--', '-...', '.-.', '.']
		.map((letra) => [...letra].map((s, i) => `${s === '.' ? 1.6 : 6} ${i === letra.length - 1 ? 7 : 2.6}`).join(' '))
		.join(' ');
	/** Dónde cae, en la Torre del Reloj, lo que está a esos grados y a ese radio de un centro: 0 es la derecha y 90, abajo. */
	const alrededor = (grados: number, radio: number, alto = radio) =>
		`${(radio * Math.cos((grados * Math.PI) / 180)).toFixed(1)} ${(alto * Math.sin((grados * Math.PI) / 180)).toFixed(1)}`;
	/**
	 * Una rueda dentada, con el centro en (0, 0): el contorno y los huecos que dejan sus `brazos`. Las de la torre engranan, así
	 * que en todas el diente mide lo mismo, y a más dientes, más grande la rueda: a la mitad del diente mide `dientes * diente`.
	 * `fase` son los grados a los que mira el primero; donde una tiene un diente, la que engrana con ella tiene un hueco.
	 */
	const engranaje = (dientes: number, brazos: number, fase: number, diente = 4.5) => {
		const [radio, paso] = [dientes * diente, 360 / dientes];
		const [fondo, punta] = [radio - diente * 1.3, radio + diente * 1.1];
		const contorno = serie(dientes)
			.map((i) => fase + i * paso)
			.map((g) => `L${alrededor(g - paso * 0.29, fondo)} ${alrededor(g - paso * 0.16, punta)} ${alrededor(g + paso * 0.16, punta)} ${alrededor(g + paso * 0.29, fondo)}`)
			.join('')
			.replace('L', 'M');
		// Los brazos son igual de anchos de arriba abajo; la llanta y el cubo, los que toquen.
		const [cubo, llanta] = [radio * 0.24, fondo - Math.max(9, radio * 0.11)];
		const medio = (r: number) => (Math.asin(Math.max(4, radio * 0.055) / r) * 180) / Math.PI;
		const huecos = serie(brazos)
			.map((i) => [fase + (i * 360) / brazos, fase + ((i + 1) * 360) / brazos] as const)
			.map(([de, a]) => `M${alrededor(de + medio(cubo), cubo)}L${alrededor(de + medio(llanta), llanta)}A${llanta.toFixed(1)} ${llanta.toFixed(1)} 0 0 1 ${alrededor(a - medio(llanta), llanta)}L${alrededor(a - medio(cubo), cubo)}A${cubo.toFixed(1)} ${cubo.toFixed(1)} 0 0 0 ${alrededor(de + medio(cubo), cubo)}Z`);
		return `${contorno}Z${huecos.join('')}`;
	};
	/** La escalera de caracol, de abajo arriba: cada peldaño es una cuña que gira 30 grados y sube 19. Lo que queda detrás del poste se pinta antes. */
	const CARACOL = serie(25).map((i) => {
		const [gira, y] = [150 + i * 30, 446 - i * 19];
		const punta = (g: number, sube = 0) => {
			const [x, hondo] = alrededor(g, 60, 13).split(' ').map(Number) as [number, number];
			return `${(1146 + x).toFixed(1)} ${(y + hondo - sube).toFixed(1)}`;
		};
		return {
			detras: Math.sin(((gira + 15) * Math.PI) / 180) < 0,
			peldano: `M1146 ${y}L${punta(gira)} ${punta(gira + 30)}ZM${punta(gira)}L${punta(gira + 30)} ${punta(gira + 30, -6)} ${punta(gira, -6)}Z`,
			baranda: `M${punta(gira + 15)}L${punta(gira + 15, 46)}M${punta(gira, 36.5)}L${punta(gira + 30, 55.5)}`
		};
	});
	/** Las latas de La Conservera, de pie en `y`: una cada `paso`, y siempre el mismo dibujo. Así cada cinta son cuatro trazos. */
	const enCinta = (de: number, paso: number, cuantas: number, dibujo: (x: number) => string) =>
		serie(cuantas).map((i) => dibujo(de + i * paso)).join('');
	/** El costado de una lata de `r` de radio, desde `baja` hasta `sube` por encima de `y`. Con eso salen la lata y su etiqueta. */
	const costado = (x: number, y: number, r: number, baja: number, sube: number) => {
		const arco = `A${r} ${(r * 0.23).toFixed(1)} 0 0`;
		return `M${x - r} ${y - sube}${arco} 0 ${x + r} ${y - sube}V${y - baja}${arco} 1 ${x - r} ${y - baja}Z`;
	};
	const tapa = (x: number, y: number, r: number) => {
		const arco = `${r} ${(r * 0.23).toFixed(1)} 0 0 1`;
		return `M${x - r} ${y}A${arco} ${x + r} ${y}A${arco} ${x - r} ${y}Z`;
	};
	const pez = (x: number, y: number, largo: number) => {
		const [a, b] = [largo / 2, largo / 5];
		return `M${x - a} ${y}Q${x - a * 0.3} ${y - b * 1.7} ${x + a * 0.5} ${y - b * 0.2}L${x + a} ${y - b}V${y + b}L${x + a * 0.5} ${y + b * 0.2}Q${x - a * 0.3} ${y + b * 1.7} ${x - a} ${y}Z`;
	};
	/** Una junta de la pared de la cámara, que es redonda: lo que está a `alto` por encima de los ojos (y = 270) se comba al dar la vuelta. */
	const comba = (alto: number, delante = '', detras = '') =>
		`M${delante}0 ${(270 - alto * 1.35).toFixed(1)}Q600 ${(270 - alto * 0.65).toFixed(1)} 1200 ${(270 - alto * 1.35).toFixed(1)}${detras}`;
	/** Un candado, con la esquina de abajo a la izquierda en (x, y): el cuerpo y, aparte, el arco. */
	const candado = (x: number, y: number) => `M${x} ${y}v-26h34v26z`;
	const arcoDeCandado = (x: number, y: number) => `M${x + 8} ${y - 26}v-7a9 9 0 0 1 18 0v7`;
</script>

{#snippet farola(x: number, y: number, r: number)}
	<circle cx={x} cy={y} {r} fill="url(#{id}-halo)" />
{/snippet}

{#snippet tejados()}
	<path
		class="lejos"
		d="M0 520V300H50L80 270 110 300H170V250H220V230H250V250H290V310H340L380 262 420 310H470V280H520V340H700V290H760L790 256 820 290H860V240H880V200H890V160L896 140 902 160V200H912V240H980V310H1030V270H1080L1110 240 1140 270H1200V520Z"
	/>
{/snippet}

<!-- Un tranvía de frente, con las ruedas en y = 0. El que está en el taller va apagado. -->
{#snippet tranvia(cartel: string, encendido: boolean)}
	<path class="hierro" d="M-54-18H-38V0H-54ZM38-18H54V0H38ZM-50-159C-46-170-40-172-30-172H30C40-172 46-170 50-159Z" />
	<path class="marfil" d="M-63-72-59-147C-58-156-53-161-44-161H44C53-161 58-156 59-147L63-72Z" />
	<path class={encendido ? 'luna' : 'hueco'} d="M-52-133H-24V-87H-55ZM-18-133H18V-87H-18ZM24-133H52L55-87H24Z" />
	<path class="coche" d="M-64-78H64L62-24C62-16 57-12 49-12H-49C-57-12-62-16-62-24Z" />
	<path class="marfil" d="M-64-78H64V-71H-64ZM-63-64-5-22V-14L-62-54ZM63-64 5-22V-14L62-54Z" />
	<rect class="hierro" x="-38" y="-156" width="76" height="17" rx="3" />
	<text class={['chico', { apagado: !encendido }]} y="-143.5">{cartel}</text>
	<circle class="hierro" cy="-46" r="14" />
	<circle class={encendido ? 'bombilla' : 'puerta'} cy="-46" r="9.5" />
	<path class="hierro" d="M-50-14H50V-6H-50Z" />
{/snippet}

<!-- Un arco eléctrico: donde el trole toca el cable y donde están soldando. -->
{#snippet arco(x: number, y: number, r: number)}
	<circle cx={x} cy={y} {r} fill="url(#{id}-azul)" />
	<path
		class="arco"
		d="M0-26 4-7 17-19 8-4 27 0 9 5 16 18 3 8 0 25-4 8-18 17-8 4-27 0-8-5-15-18-4-7Z"
		transform="translate({x} {y}) scale({r / 120})"
	/>
{/snippet}

<!-- Una grúa de puerto, con las patas en y = 0 y la pluma hacia la izquierda. -->
{#snippet grua()}
	<path class="tirante grueso" d="M-66 0-44-136M66 0 44-136M-60-34 50-104M60-34-50-104" />
	<path class="hierro" d="M-78-8H-52V0H-78ZM52-8H78V0H52ZM-72-148H72V-134H-72ZM-22-172H22V-148H-22ZM-46-240H40L56-226V-172H-46ZM56-218H92V-182H56Z" />
	<path class="tirante doble" d="M-44-200-166-412-22-240M20-240 12-306-6-240M12-306-166-412M12-306 80-218" />
	<path class="tirante" d="M-22-240-59-225-57-281-88-276-91-323-117-327-126-364-144-374" />
	<path class="ventana" d="M-38-230H-10V-196H-38Z" />
{/snippet}

{#snippet niebla(bancos: number[][])}
	{#each bancos as [cx, cy, rx, ry] (cx)}
		<ellipse {cx} {cy} {rx} {ry} fill="url(#{id}-niebla)" />
	{/each}
{/snippet}

<!-- Una gaviota, de pie en y = 0. -->
{#snippet gaviota()}
	<path class="filete" d="M-2-8V0M4-8V0" />
	<path class="marfil" d="M-26-14C-14-16-8-24 2-25 4-34 14-36 18-29L19-26C16-14 8-7-4-8-12-9-18-13-26-14Z" />
	<path class="medio" d="M-28-15C-14-17-8-22 4-21 6-14-2-11-10-12Z" />
	<path class="oro" d="M18-30 27-27 18-25Z" />
{/snippet}

<!-- Una sala del Archivo Municipal: los ventanales sobre los tejados, el zócalo de madera y el suelo ajedrezado. -->
{#snippet archivo(ventanales: number[], luneta?: number)}
	{@render tejados()}
	<path class="luces" d="M318 316h7v10h-7zM334 322h7v10h-7zM392 318h7v10h-7zM954 256h7v10h-7zM968 256h7v10h-7zM954 284h7v10h-7zM1034 292h7v10h-7z" />
	<path
		class="medio"
		fill-rule="evenodd"
		d="M0 0H1200V440H0Z{ventanales.map(ventanal).join('')}{luneta ? `M${luneta - 124} 142A124 116 0 0 1 ${luneta + 124} 142Z` : ''}"
	/>
	<path class="cerca" d="M0 0H1200V10H0Z" />
	<path class="claro" d="M0 10H1200V15H0Z" />
	{#each ventanales as x (x)}
		<path class="cristal" d={ventanal(x)} />
		<path class="tirante" d="M{x - 18} 26V346M{x + 18} 26V346M{x - 52} 74H{x + 52}M{x - 52} 142H{x + 52}M{x - 52} 210H{x + 52}M{x - 52} 278H{x + 52}" />
		<path class="marco" d={ventanal(x)} />
		<path class="claro" d="M{x - 64} 344H{x + 64}V354H{x - 64}Z" />
	{/each}
	{#if luneta}
		<path class="cristal" d="M{luneta - 124} 142A124 116 0 0 1 {luneta + 124} 142Z" />
		<path class="tirante" d="M{luneta - 46} 142A46 43 0 0 1 {luneta + 46} 142M{luneta} 99V26M{luneta - 33} 112 {luneta - 88} 60M{luneta + 33} 112 {luneta + 88} 60" />
		<path class="marco" d="M{luneta - 124} 142A124 116 0 0 1 {luneta + 124} 142Z" />
	{/if}
	<path class="madera" d="M0 366H1200V440H0Z" />
	<path class="talla" d={serie(20).map((i) => `M${10 + i * 60} 380h40v48h-40z`).join('')} />
	<path class="madera clara" d="M0 360H1200V368H0ZM0 434H1200V440H0Z" />
	<path class="anden" d="M0 440H1200V520H0Z" />
	<path class="losas" d={LOSAS} />
	<path class="rayo" d={ventanales.map((x) => `M${x - 52} 74A52 52 0 0 1 ${x + 52} 74L${x + 190} 520H${x + 10}Z`).join('')} />
{/snippet}

<!-- Una lámpara de mesa con su pantalla verde, de pie en y = 0. -->
{#snippet lampara()}
	{@render farola(0, -26, 104)}
	<circle cy="-52" r="58" fill="url(#{id}-verde)" />
	<path class="oro" d="M-19 0C-19-8-8-9-3-10V-46H3V-10C8-9 19-8 19 0ZM-3-68H3V-62H-3Z" />
	<path class="bombilla" d="M-31-43H31L27-37H-27Z" />
	<path class="pantalla" d="M-37-42C-36-58-24-64 0-64S36-58 37-42Z" />
	<path class="brillo" d="M-28-48C-25-55-17-58-4-59" />
	<path class="filete" d="M22-42V-26" />
{/snippet}

<!-- Un recorte de prensa, o la hoja entera con el hueco del que ya le han cortado. -->
{#snippet recorte(ancho: number, alto: number, cortado = false)}
	<path class="rotulo" fill-rule="evenodd" d="M0 0H{ancho}V{alto}H0Z{cortado ? `M${ancho * 0.46} ${alto * 0.36}V${alto * 0.8}H${ancho * 0.9}V${alto * 0.36}Z` : ''}" />
	<path
		class="titular"
		d="M{ancho * 0.1} {alto * 0.16}H{ancho * 0.9}{cortado ? '' : `M${ancho * 0.5} ${alto * 0.44}H${ancho * 0.9}M${ancho * 0.5} ${alto * 0.6}H${ancho * 0.9}`}M{ancho * 0.1} {alto * 0.9}H{ancho * 0.9}"
	/>
	<path class="puerta" d="M{ancho * 0.1} {alto * 0.34}H{ancho * 0.4}V{alto * 0.72}H{ancho * 0.1}Z" />
{/snippet}

<!-- Un periódico colgado de su varilla. -->
{#snippet periodico(x: number, y: number, edicion: string, conFoto: boolean)}
	<g transform="translate({x} {y})">
		<path class="esfera" d="M5 0H107V116H5Z" />
		<path class="rotulo" d="M0 0H100V120H0Z" />
		<text class="tinta menor" x="50" y="25">{edicion}</text>
		<path class="tirante fino" d="M8 32H92M8 36H92" />
		{#if conFoto}
			<path class="puerta" d="M8 44H92V84H8Z" />
			<path class="rotulo" d="M18 84V68H34C34 56 44 54 49 53V48H51V53C56 54 66 56 66 68H82V84Z" />
			<path class="titular" d="M8 92H46M8 102H46M8 112H38M58 92H92M58 102H92M58 112H80" />
		{:else}
			<path class="puerta" d="M8 44H50V78H8Z" />
			<path class="titular" d="M58 47H92M58 57H92M58 67H92M58 77H84M8 88H46M8 98H46M8 108H38M58 88H92M58 98H92M58 108H80" />
		{/if}
		<path class="madera clara" d="M-6-7H110V2H-6Z" />
		<circle class="oro" cx="-7" cy="-2.500" r="6" />
	</g>
{/snippet}

<!-- Unas tijeras cerradas, con las puntas hacia abajo y los ojos en y = 0. -->
{#snippet tijeras()}
	<path class="filo" d="M-9 22-1 34 6 92 0 98-7 38ZM9 22 1 34-6 92 0 98 7 38Z" />
	<path class="tirante fino" d="M0 40V92" />
	<path class="ojos" d="M-12-10A11 14 0 1 1-12.1-10ZM12-10A11 14 0 1 1 11.900-10Z" />
	<circle class="oro" cy="34" r="4.500" />
{/snippet}

<!-- Una ventana de la Jefatura con su persiana de láminas: 190 de ancho, desde (0, 0), y la barra de abajo en `baja`. -->
{#snippet persiana(baja: number, tuerce: number)}
	<path class="cristal" d="M0 0H190V276H0Z" />
	<path class="tirante grueso" d="M95 0V276M0 138H190" />
	<path class="lamas" d={serie(Math.floor(baja / 13)).map((i) => `M4 ${18 + i * 13}L186 ${(18 + i * 13 + (tuerce * i * 13) / baja).toFixed(1)}`).join('')} />
	<path class="tirante fino" d="M34 8V{baja + 12}M156 8V{baja + 12 + tuerce}M176 8V196" />
	<path class="acero claro" d="M0 {baja + 10}L190 {baja + 10 + tuerce}V{baja + 18 + tuerce}L0 {baja + 18}ZM0 0H190V13H0Z" />
	<path class="oro" d="M172 194H180L182 208H170Z" />
	<path class="contorno" d="M0 0H190V276H0Z" />
	<path class="acero claro" d="M-14 276H204V287H-14Z" />
{/snippet}

<!-- Una máquina de escribir, de frente y con su hoja puesta, apoyada en y = 0. -->
{#snippet maquina()}
	<path class="rotulo" d="M-26-86H26V-44H-26Z" />
	<path class="titular" d="M-19-78H19M-19-70H19M-19-62H5" />
	<path class="baquelita" d="M-50-50H50V-38H-50Z" />
	<path class="acero claro" d="M-58-49H-49V-39H-58ZM49-49H58V-39H49Z" />
	<path class="filete grueso" d="M-57-51-70-60" />
	<path class="baquelita" d="M-42-40H42C49-40 51-34 52-26L56 0H-56L-52-26C-51-34-49-40-42-40Z" />
	<path class="hueco" d="M-26-40H26C22-30 12-26 0-26S-22-30-26-40Z" />
	<path class="filete" d="M-14-28C-9-26-5-25 0-25S9-26 14-28M-40-36H-32M32-36H40" />
	<path class="teclas" d="M-38-17.500H40M-43.500-9.500H46" />
	<path class="lustre" d="M-46-30C-45-34-43-36-40-36" />
{/snippet}

<!-- Un flexo, de pie en y = 0, que alumbra hacia la derecha. -->
{#snippet flexo()}
	{@render farola(44, -70, 120)}
	<path class="luz" d="M24-74 58-94 128 0H-14Z" />
	<path class="acero claro" d="M-20 0C-20-8-10-10 0-10S20-8 20 0Z" />
	<path class="brazo" d="M0-8-24-56 20-98" />
	<circle class="oro" cx="-24" cy="-56" r="6" />
	<path class="bombilla" d="M26-73 56-91 60-76 40-64Z" />
	<path class="esmaltada" d="M8-100C14-112 30-116 38-108L62-93 22-69 13-91C6-92 5-96 8-100Z" />
	<path class="brillo rojizo" d="M17-98C21-104 27-106 32-104" />
{/snippet}

<!-- Un teléfono de baquelita, apoyado en y = 0. -->
{#snippet telefono()}
	<path class="baquelita" d="M-26 0-18-26C-16-32-12-34-6-34H6C12-34 16-32 18-26L26 0Z" />
	<circle class="esfera" cy="-14" r="10" />
	<circle class="agujeros" cy="-14" r="6.500" />
	<path class="baquelita" d="M-34-38C-34-46-24-50 0-50S34-46 34-38L32-31H18L15-39H-15L-18-31H-32Z" />
	<path class="lustre" d="M-28-41C-24-45-14-46-4-46" />
{/snippet}

<!-- Una ficha policial con sus dos fotos, de frente y de perfil: 74 por 50. La de nadie todavía está en blanco. -->
{#snippet policial(tocado: 'sombrero' | 'gorra' | 'moño' | undefined)}
	<path class="rotulo" d="M0 0H74V50H0Z" />
	<path class="puerta" d="M4 4H35V38H4ZM39 4H70V38H39Z" />
	{#if tocado}
		<path class="cerca" d="M7 38C7 29 13 27 19.500 27S32 29 32 38ZM13 19A6.500 7.500 0 0 1 26 19 6.500 7.500 0 0 1 13 19ZM43 38C43 30 48 28 54 27S67 29 67 38ZM61 27H51L49 23.500 46.500 21.500 49 18.500C49 9 62 9 62 19Z" />
		{#if tocado === 'sombrero'}
			<path class="cerca" d="M7 16.500Q19.500 20 32 16.500L31 14H26C25 7 14 7 13 14H8ZM41 18.500 67 14 66 11.500 61 12C59 5.500 48 7 48.500 14L42 15.500Z" />
		{:else if tocado === 'gorra'}
			<path class="cerca" d="M10 17C10 8 29 8 29 17ZM42 18 49 16.500C49 9 64 8 64 17Z" />
		{:else}
			<path class="cerca" d="M15.500 9A4 4 0 1 1 23.500 9 4 4 0 0 1 15.500 9ZM60 13A4 4 0 1 1 68 13 4 4 0 0 1 60 13Z" />
		{/if}
	{:else}
		<path class="puntos" d="M13 34V30M13 21A6.500 7.500 0 0 1 26 21M19.500 28.500A6.500 7.500 0 0 0 26 21M48 34V30M49 20C49 11 62 11 62 20" />
	{/if}
	<path class="titular" d="M4 44.500H48M56 44.500H70" />
{/snippet}

<!-- Una lámpara de araña, con los brazos en y = 0: el oro, las cuentas de cristal y una bombilla por brazo. -->
{#snippet arana()}
	<path class="oro" d="M-2-240H2V-66H-2ZM-13-58C-13-68-6-72 0-72S13-68 13-58L9-52H-9Z" />
	<path class="cuentas" d="M-9-53C-20-34-54-30-86-10M9-53C20-34 54-30 86-10M-5-52C-8-32-26-24-50-3M5-52C8-32 26-24 50-3" />
	<path class="brazo dorado" d="M0 30C-30 46-84 38-86 2M0 30C30 46 84 38 86 2M0 26C-18 38-48 32-50 9M0 26C18 38 48 32 50 9" />
	<path class="oro" d="M-5-52H5L3-30 9-14 4 4 10 22 0 44-10 22-4 4-9-14-3-30Z" />
	<path class="cuentas" d="M-86 6Q-70 34-50 13 -28 42 0 34 28 42 50 13 70 34 86 6" />
	<path class="colgantes" d={[[-86, 12], [-68, 26], [-50, 20], [-26, 38], [0, 48], [26, 38], [50, 20], [68, 26], [86, 12]].map(([x, y]) => `M${x} ${y}l4 7-4 8-4-8z`).join('')} />
	{#each [[-86, 0], [86, 0], [-50, 7], [50, 7], [0, 10]] as const as [x, y] (x)}
		<g transform="translate({x} {y})">
			<path class="oro" d="M-11-6H11C9 2 5 4 0 4S-9 2-11-6Z" />
			<path class="esfera" d="M-4-22H4V-6H-4Z" />
			<path class="bombilla" d="M0-44C6-35 7-31 7-28A7 7 0 0 1-7-28C-7-31-6-35 0-44Z" />
		</g>
	{/each}
	{@render farola(0, -20, 175)}
{/snippet}

<!-- Un ventanal del Casino, con sus cortinas. De noche se ve la ciudad; de día está la persiana echada y no se ve nada. -->
{#snippet arcada()}
	<path class="cristal" d={ARCADA} />
	<path class="tirante" d="M0 44V352M-56 100H56M-56 184H56M-56 268H56" />
	<path class="echada" d={ARCADA} />
	<path class="rendijas" d={serie(22).map((i) => 56 + i * 13.5).map((y) => `M-${mitad(y)} ${y}H${mitad(y)}`).join('')} />
	<path class="marco dorado" d={ARCADA} />
	<path class="terciopelo" d="M-58 352C-50 316-56 288-66 262-44 214-22 150-16 62L-84 40V352ZM58 352C50 316 56 288 66 262 44 214 22 150 16 62L84 40V352Z" />
	<path class="pliegues" d="M-74 62C-70 140-76 210-74 250M-56 66C-52 130-62 200-70 250M-38 66C-40 120-54 190-66 250M-76 276V350M-67 280C-64 306-64 330-66 350M74 62C70 140 76 210 74 250M56 66C52 130 62 200 70 250M38 66C40 120 54 190 66 250M76 276V350M67 280C64 306 64 330 66 350" />
	<path class="oro" d="M-86 254-62 258-64 268-86 266ZM86 254 62 258 64 268 86 266ZM-70 266H-62L-60 290H-72ZM70 266H62L60 290H72Z" />
	<path class="terciopelo" d="M-92 26H92V56Q76 82 61 60 46 88 30 62 15 90 0 62-15 90-30 62-46 88-61 60-76 82-92 56Z" />
	<path class="filete grueso" d="M-92 57Q-76 83-61 61-46 89-30 63-15 91 0 63 15 91 30 63 46 89 61 61 76 83 92 57" />
	<path class="oro" d="M-98 18H98V28H-98Z" />
{/snippet}

<!-- Una tragaperras, de pie en y = 0, con lo que ha salido en sus tres rodillos. De día la tapa su sábana. -->
{#snippet tragaperras(salen: ('cereza' | 'campana' | 'siete')[])}
	<path class="brazo dorado" d="M44-84H56V-126" />
	<circle class="toldo" cx="56" cy="-132" r="9" />
	<path class="hueco" d="M-47-10H47V0H-47Z" />
	<path class="coche" d="M-44-8V-150C-44-182-26-194 0-194S44-182 44-150V-8Z" />
	<path class="oro" d="M-37-114V-148C-37-176-22-186 0-186S37-176 37-148V-114Z" />
	<path class="toldo" d="M-31-120V-147C-31-170-19-180 0-180S31-170 31-147V-120Z" />
	<path class="oro" d="M0-172 6-156 23-155 10-144 14-128 0-137-14-128-10-144-23-155-6-156Z" />
	<path class="oro" d="M-37-109H37V-65H-37Z" />
	<path class="rotulo" d="M-32-104H-12V-70H-32ZM-10-104H10V-70H-10ZM12-104H32V-70H12Z" />
	{#each salen as sale, i (i)}
		<g transform="translate({(i - 1) * 22} -87)">
			{#if sale === 'cereza'}
				<path class="tirante fino" d="M-4 4C-3-4 0-8 4-10 4-4 4 0 4 3" />
				<path class="toldo" d="M-4 1A5 5 0 1 1-4.100 1ZM4 0A5 5 0 1 1 3.900 0Z" />
			{:else if sale === 'campana'}
				<path class="oro" d="M0-10C6-10 7-4 7 1L9 6H-9L-7 1C-7-4-6-10 0-10ZM-3 7H3L0 11Z" />
			{:else}
				<path class="siete" d="M-6-8H6L-1 10" />
			{/if}
		</g>
	{/each}
	<path class="oro" d="M-37-58H37V-46H-37Z" />
	<path class="hueco" d="M14-55H30V-52H14ZM-30-36H30V-20H-30Z" />
	<path class="oro" d="M-34-22H34L30-13H-30Z" />
	<path class="brillo" d="M-39-40V-146C-39-160-35-170-28-177" />
	<path class="sabana" d="M-52-4C-50-60-52-120-50-150-48-186-28-202 0-202S46-190 54-158C68-150 68-120 66-90L68-6Q58 2 50-5 40 3 28-4 14 4 0-4-14 3-28-4-42 3-52-4Z" />
	<path class="dobleces" d="M-34-8C-32-60-36-110-30-150M-6-8C-8-50-2-80-6-120M24-8C22-60 30-110 40-160M52-10C50-40 54-80 54-120" />
{/snippet}

<!-- Un montón de fichas de juego, de pie en y = 0. -->
{#snippet monton(cuantas: number, color: string)}
	{@const alto = cuantas * 5}
	<path class={color} d="M-12 0V{-alto}A12 5.500 0 0 1 12 {-alto}V0A12 5.500 0 0 1-12 0Z" />
	<path class="cantos" d={serie(cuantas).map((i) => `M-12 ${-i * 5 - 2.5}A12 5.500 0 0 0 12 ${-i * 5 - 2.5}`).join('')} />
	<ellipse class="rotulo" cy={-alto} rx="7.500" ry="3.200" />
{/snippet}

<!-- La ruleta, echada: el cuenco de madera, los treinta y siete sitios, la cruz de latón y la bola, que ya ha caído en uno. -->
{#snippet ruleta()}
	<path class="madera oscura" d="M-122 0V14C-122 42-66 66 0 66S122 42 122 14V0Z" />
	<g transform="scale(1 .43)">
		<circle class="madera clara" r="122" />
		<circle class="madera oscura" r="110" />
		<circle class="madera" r="96" />
		<circle class="sitios" r="75" />
		<circle class="sitios rojos" r="75" pathLength="37" />
		<circle class="sitios cero" r="75" pathLength="37" />
		<circle class="aro" r="87" />
		<circle class="aro" r="63" />
		<circle class="madera clara" r="61" />
		<path class="madera" d="M0 0-43-43A61 61 0 0 1 43-43ZM0 0 43 43A61 61 0 0 1-43 43Z" />
	</g>
	<path class="brazo dorado" d="M-30 3 30-15M-30-15 30 3" />
	<path class="oro" d="M-36 3A6 6 0 1 1-24 3 6 6 0 0 1-36 3ZM24 3A6 6 0 1 1 36 3 6 6 0 0 1 24 3ZM-35-15A5 5 0 1 1-25-15 5 5 0 0 1-35-15ZM25-15A5 5 0 1 1 35-15 5 5 0 0 1 25-15ZM-12 0-5-14-7-26-3-34A6.500 6.500 0 1 1 3-34L7-26 5-14 12 0C8 5-8 5-12 0Z" />
	<path class="reflejos" d="M-104-20C-84-38-46-48-6-49" />
	<circle class="esfera" cx="-56" cy="21" r="5.500" />
{/snippet}

<!-- Un aplique de pared, con su tulipa de cristal blanco. -->
{#snippet aplique(x: number, y: number, tamanno = 1)}
	<g transform="translate({x} {y}) scale({tamanno})">
		<path class="oro" d="M-6 4H6V22L0 32-6 22ZM-10-5H10L6 5H-6Z" />
		<path class="bombilla" d="M-8-5C-17-14-13-25-17-34Q0-40 17-34C13-25 17-14 8-5Z" />
		<path class="filete" d="M-17-34C-13-25-17-14-8-5M17-34C13-25 17-14 8-5" />
	</g>
{/snippet}

<!-- Un ala del Ayuntamiento, la izquierda: los despachos cerrados de la galería, su barandilla y el mostrador de abajo. -->
{#snippet ala()}
	{#each [26, 118, 210] as x, i (x)}
		<path class="marmol pulido" d="M{x - 9} 200V68H{x - 14}V58H{x + 76}V68H{x + 71}V200Z" />
		<path class="madera oscura" d="M{x} 104H{x + 62}V200H{x}Z" />
		<path class={i === 1 ? 'ventana' : 'hueco'} d="M{x} 76H{x + 62}V98H{x}Z" />
		<path class="tirante fino" d="M{x + 31} 76V98M{x + 31} 104V200" />
		<path class="talla" d="M{x + 6} 140h19v50h-19zM{x + 37} 140h19v50h-19z" />
		<path class="rotulo" d="M{x + 5} 114H{x + 57}V130H{x + 5}Z" />
		<circle class="oro" cx={x + 37} cy="158" r="3.5" />
	{/each}
	<path class="marmol pulido" d={serie(17).map((i) => balaustre(10 + i * 20, 173)).join('')} />
	<path class="marmol pulido" d="M0 164H366V174H0ZM0 197H366V206H0Z" />
	<path class="marmol hondo" d="M0 206H366V213H0Z" />
	<path class="marmol" d="M0 366H318V440H0Z" />
	<path class="marmol hondo" d="M0 366H318V372H0ZM0 432H318V440H0ZM44 382h112v42h-112zM184 382h112v42h-112z" />
	<path class="marmol pulido" d="M16 352H324V366H16Z" />
	<path class="vetas" d="M0 262C16 270 18 292 36 300M58 392C82 396 96 410 130 414M200 420C224 402 250 408 280 390M306 236C296 252 316 270 306 296" />
{/snippet}

<!-- Una columna de mármol, del capitel a la basa. -->
{#snippet columna(x: number)}
	<path class="marmol pulido" d="M{x - 22} 60H{x + 22}V424H{x - 22}ZM{x - 32} 40H{x + 32}L{x + 24} 62H{x - 24}ZM{x - 30} 424H{x + 30}V446H{x - 30}Z" />
	<path class="estrias" d="M{x - 12} 66V418M{x} 66V418M{x + 12} 66V418M{x - 24} 62H{x + 24}M{x - 30} 432H{x + 30}" />
{/snippet}

<!-- Tres postes de latón con su cordón, para la cola: el de en medio, en `x`. -->
{#snippet postes(x: number, separados: number)}
	<path class="cordon" d="M{x - separados} 400Q{x - separados / 2} 452 {x} 400 {x + separados / 2} 452 {x + separados} 400" />
	{#each [x - separados, x, x + separados] as p (p)}
		<path class="oro" d="M{p - 3} 398H{p + 3}V462H{p - 3}ZM{p - 7} 396A7 7 0 1 1 {p + 7} 396ZM{p - 18} 468C{p - 18} 460 {p + 18} 460 {p + 18} 468Z" />
	{/each}
{/snippet}

<!-- Una ventanilla del Ayuntamiento, con lo que atiende puesto en su letrero: 112 de ancho, desde x = 0. -->
{#snippet taquilla(que: string, abierta: boolean)}
	<path class="marmol pulido" d="M-10 250H122V352H-10Z" />
	{#if abierta}
		<path class="ventana" d="M0 280H112V352H0Z" />
		<path class="estantes" d="M6 288H40V312H6ZM74 288H106V312H74ZM6 318H34V338H6Z" />
		<path class="tirante fino" d="M13 288V312M20 288V312M29 288V312M82 288V312M92 288V312M99 288V312M15 318V338M25 318V338" />
		<path class="filete" d="M38 280V352M76 280V352" />
		<path class="hueco" d="M44 340H70V352H44Z" />
		<circle class="ventanilla" cx="57" cy="312" r="9" />
	{:else}
		<path class="hueco" d="M0 280H112V352H0Z" />
		<path class="persiana" d={serie(9).map((n) => `M0 ${285 + n * 8}H112`).join('')} />
		<path class="rotulo" d="M14 299H98V335H14Z" />
		<path class="tirante fino" d="M32 299 56 284 80 299" />
		<text class="tinta letra" x="56" y="313.500">Vuelva</text>
		<text class="tinta letra" x="56" y="329">mañana</text>
	{/if}
	<path class="marco laton" d="M0 280H112V352H0Z" />
	<path class="cerca" d="M-6 254H118V277H-6Z" />
	<path class="filete" d="M-3 257H115V274H-3Z" />
	<text class="letra" x="56" y="271.500">{que}</text>
{/snippet}

<!-- El tramo de arriba de la escalera, el de la izquierda: del descansillo a la galería, con su barandilla. -->
{#snippet subida()}
	<path class="marmol hondo" d="M360 214H378L484 326V440H360Z" />
	<path class="marmol" d="M360 262 420 326V440H360Z" />
	<path class="marmol pulido" d="M484 318{serie(10).map(() => 'h-12.200v-11.400').join('')}V222L484 336Z" />
	<path class="marmol pulido" d={serie(6).map((i) => balaustre(377 + i * 17, 182 + i * 15.9)).join('')} />
	<path class="pasamanos" d="M360 166 480 278" />
{/snippet}

<!-- Una araña del hotel, con el aro en y = 0. No lleva brazos: es un saco de cuentas de cristal, con las bombillas dentro. -->
{#snippet saco()}
	{@render farola(0, 10, 185)}
	<path class="oro" d="M-1.500-220H1.500V-60H-1.500ZM-12-62H12L8-52H-8Z" />
	<path class="gasa" d="M-9-52C-14-28-34-12-58-3H58C34-12 14-28 9-52ZM-58 5H58C52 34 26 50 0 54-26 50-52 34-58 5Z" />
	<path class="cuentas" d="M-9-50C-14-28-34-12-57-4M9-50C14-28 34-12 57-4M-5-50C-8-28-18-14-31-5M5-50C8-28 18-14 31-5M0-50V-6" />
	<path class="cuentas" d="M-56 9C-50 34-26 48 0 52 26 48 50 34 56 9M-31 11C-28 32-15 46 0 52 15 46 28 32 31 11M0 11V50" />
	<path class="oro" d="M-62-5H62L58 6H-58Z" />
	<path class="colgantes" d={[-54, -36, -18, 0, 18, 36, 54].map((x) => `M${x} 6l4 8-4 9-4-9z`).join('') + 'M0 50l6 9-6 11-6-11z'} />
	{#each [-44, -22, 0, 22, 44] as x (x)}<circle class="bombilla" cx={x} cy="-12" r="6" />{/each}
{/snippet}

<!-- Lo que cuelga de una percha, desde la barra, en y = 0: un abrigo o una chaqueta. Lo de abajo lo tapa el mostrador. -->
{#snippet percha(prenda: string, largo: number)}
	<path class="filete" d="M0 0C5 2 5 7 0 9V14" />
	<path class={prenda} d="M0 13C-7 13-19 19-21 26L-24 {largo}H24L21 26C19 19 7 13 0 13Z" />
	<path class="solapas" d="M-6 14 0 46 6 14M0 46V{largo}M-15 32-16 {largo}M15 32 16 {largo}" />
{/snippet}

<!-- Una lámpara de taller, de chapa esmaltada, con el borde en y = 0. -->
{#snippet industrial(x: number)}
	<g transform="translate({x} 170)">
		<path class="luz" d="M-32 0H32L132 270H-132Z" />
		<path class="hierro" d="M-2-112H2V-34H-2ZM-8-38H8V-26H-8Z" />
		<path class="bombilla" d="M-13-3H13C13 9 7 13 0 13S-13 9-13-3Z" />
		<path class="telegrafo" d="M-40 0C-40-17-24-25-11-30H11C24-25 40-17 40 0Z" />
		<path class="lustre" d="M-31-7C-28-14-21-19-13-22" />
		<path class="esfera" d="M-41-2H41V3H-41Z" />
		{@render farola(0, 6, 170)}
	</g>
{/snippet}

<!-- Un cartucho de los que viajan por el tubo, echado y con el centro en (0, 0): el cuero, con las letras dentro, y sus dos topes de fieltro. -->
{#snippet cartucho()}
	<path class="toldo" d="M-15-5.500H15V5.500H-15Z" />
	<path class="oro" d="M-7-5.500H-4V5.500H-7ZM4-5.500H7V5.500H4Z" />
	<path class="baquelita" d="M-20-6.500H-14V6.500H-20ZM14-6.500H20V6.500H14Z" />
{/snippet}

<!-- Una saca colgada de su bastidor por la boca, con el sitio al que va: 78 de ancho, desde x = 0. -->
{#snippet saca(destino: string)}
	<path class="lona" d="M2 4H76C74 50 82 104 74 140 66 156 12 156 4 140-4 104 4 50 2 4Z" />
	<path class="solapas" d="M18 12C16 60 14 100 20 144M40 14C42 70 36 110 40 148M61 12C64 60 62 104 58 144" />
	<path class="hueco" d="M2 4A37 8 0 0 1 76 4 37 8 0 0 1 2 4Z" />
	<path class="ventanilla" d="M2 4A37 8 0 0 0 76 4" />
	<path class="rotulo" d="M6 23H72V46H6Z" />
	<path class="casillas" d="M9 26H69V43H9Z" />
	<text class="tinta destino" x="39" y="40">{destino}</text>
{/snippet}

<!-- La puerta de una casa gremial, con el centro en x = 0: el arco de ladrillo, las tablas, los herrajes y el llamador. -->
{#snippet portal()}
	<path class="ladrillo" d="M-60 440V312A60 46 0 0 1 60 312V440Z" />
	<path class="llagas" d="M-60 340H-46M-60 374H-46M-60 408H-46M46 340H60M46 374H60M46 408H60M-54 291-42 298M54 291 42 298" />
	<path class="madera oscura" d="M-46 440V314A46 34 0 0 1 46 314V440Z" />
	<path class="madera" d="M-41 436V316A41 30 0 0 1 41 316V436Z" />
	<path class="solapas" d="M-20 291V436M0 286V436M20 291V436" />
	<path class="hierro" d="M-41 322H16L22 326 16 330H-41ZM-41 408H16L22 412 16 416H-41Z" />
	<circle class="aro" cx="28" cy="370" r="6.500" />
	<path class="sillar" d="M-70 436H70V446H-70Z" />
{/snippet}

<!-- Una insignia de gremio, sin su dibujo: el escudo de latón y, dentro, el esmalte. -->
{#snippet insignia(esmalte: 'azul' | 'verde' | 'granate')}
	<path class="oro" d="M-40 166H40V212C40 238 18 252 0 260-18 252-40 238-40 212Z" />
	<path class={{ azul: 'telegrafo', verde: 'coche', granate: 'terciopelo' }[esmalte]} d="M-34 172H34V211C34 233 15 246 0 253-15 246-34 233-34 211Z" />
{/snippet}

<!-- Una rueda de la torre, con el centro en (0, 0). Avanza medio diente a cada golpe del reloj; `atras`, si gira al revés. -->
{#snippet rueda(dientes: number, brazos: number, fase: number, clase: string, atras = false)}
	<g class={['engrana', { atras }]} style:--saltos={2 * dientes}>
		<path class={clase} fill-rule="evenodd" d={engranaje(dientes, brazos, fase)} />
		<circle class="llanta" r={dientes * 4.5 * 0.94 - 8} />
		<circle class="llanta" r={dientes * 4.5 * 0.2} />
		<path class="tornillos" d={serie(brazos).map((i) => `M${alrededor(fase + (i * 360) / brazos, dientes * 4.5 * 0.86 - 4)}h0`).join('')} />
	</g>
	<circle class="hierro" r={dientes * 0.42 + 2} />
	<circle class="oro" r={dientes * 0.16 + 1.5} />
{/snippet}

<!-- Un guardia de plomo, de los de caja de soldaditos, con la peana en y = 0. -->
{#snippet guardia()}
	<path class="plomo-fundido" d="M-8-3H8V0H-8Z" />
	<path class="capote" d="M-4.500-3-6-20C-6-23-3-24 0-24S6-23 6-20L4.500-3Z" />
	<path class="correaje" d="M-5-20 5-10M-5.500-10H5.500" />
	<circle class="cara" cy="-27.500" r="3.800" />
	<path class="capote" d="M-4.500-28.500-4-34H4L4.500-28.500 7-27.500H-4.500Z" />
	<path class="correaje" d="M8.500-3V-22" />
{/snippet}

<!-- Un cajón de embalaje de tablas, con la esquina de abajo a la izquierda en (0, 0). -->
{#snippet cajon(ancho: number, alto: number, aspa: boolean)}
	<path class="tabla" d="M0 0V-{alto}H{ancho}V0Z" />
	<path class="rendija" d={serie(3).map((i) => `M0 ${(-(alto * (i + 1)) / 4).toFixed(1)}H${ancho}`).join('')} />
	{#if aspa}<path class="tabla clara" d="M9 0 0-9 {ancho - 9}-{alto} {ancho}-{alto - 9}Z" />{/if}
	<path class="tabla clara" fill-rule="evenodd" d="M0 0V-{alto}H{ancho}V0ZM10-10H{ancho - 10}V-{alto - 10}H10Z" />
	<path class="clavos" d="M5-5h0M{ancho - 5}-5h0M5-{alto - 5}h0M{ancho - 5}-{alto - 5}h0" />
{/snippet}

<!-- Dos ventanillas del Banco, las de la izquierda, detrás de su reja de latón, y el mostrador de mármol. -->
{#snippet cajeros(rotulos: string[])}
	<path class="marmol" d="M0 366H336V440H0Z" />
	<path class="marmol hondo" d="M0 366H336V372H0ZM0 432H336V440H0ZM30 382h136v42h-136zM188 382h136v42h-136z" />
	<path class="vetas" d="M52 412C74 396 92 408 118 390M206 394C232 400 252 414 296 402M4 190C16 206 10 226 24 244M330 150C318 176 334 190 326 220" />
	{#each [42, 200] as x, i (x)}
		{@const arco = `M${x} 352V256A56 42 0 0 1 ${x + 112} 256V352Z`}
		<path class="marmol pulido" d="M{x - 14} 352V256A70 56 0 0 1 {x + 126} 256V352Z" />
		<path class="tras-la-reja" d={arco} />
		<path class="estantes" d="M{x} 294h112v7h-112zM{x + 10} 268h9v26h-9zM{x + 21} 272h11v22h-11zM{x + 34} 266h8v28h-8zM{x + 72} 270h10v24h-10zM{x + 84} 265h12v29h-12z" />
		<path
			class="filete reja"
			d={serie(7).map((n) => `M${x + 14 + n * 14} ${(256 - 42 * Math.sqrt(1 - ((n - 3) / 4) ** 2)).toFixed(0)}V${[2, 3, 4].includes(n) ? 318 : 352}`).join('')}
		/>
		<path class="hueco" d="M{x + 30} 352V330A26 14 0 0 1 {x + 82} 330V352Z" />
		<path class="ventanilla" d="M{x + 30} 352V330A26 14 0 0 1 {x + 82} 330V352M{x} 256H{x + 112}" />
		<path class="marco laton" d={arco} />
		<path class="cerca" d="M{x - 6} 170H{x + 118}V195H{x - 6}Z" />
		<path class="filete" d="M{x - 3} 173H{x + 115}V192H{x - 3}Z" />
		<text class="letra" x={x + 56} y="188.500">{rotulos[i]}</text>
	{/each}
	<path class="marmol pulido" d="M0 352H346V366H0Z" />
{/snippet}

<!-- Una luz de emergencia, en su jaula: solo alumbra de noche. -->
{#snippet emergencia(x: number, y: number)}
	<g transform="translate({x} {y})">
		<circle class="de-emergencia" r="170" fill="url(#{id}-roja)" />
		<path class="hierro" d="M-15-24H15V-15H-15Z" />
		<path class="lampara-roja" d="M-11-15H11V6A11 11 0 0 1-11 6Z" />
		<path class="tirante fino" d="M-13-15V8A13 13 0 0 0 13 8V-15M-13-5H13M-13 6H13M0-15V21" />
	</g>
{/snippet}

<!--
	La puerta redonda de la cámara, la misma de la portada (`PuertaCamara.svelte`), más sencilla: con el centro en (0, 0) y 292 de radio.
	Aquí ya se llega con los 15 pestillos retirados, y por los huecos sale la luz de dentro. `nueva` es otra, con los suyos echados.
-->
{#snippet puertaRedonda(nueva = false)}
	<g class={['redonda', { nueva }]}>
		<linearGradient id="{id}-chapa" x1=".15" y1="0" x2=".85" y2="1">
			<stop offset="0" stop-color="var(--chapa-luz)" /><stop offset=".3" stop-color="var(--chapa)" /><stop offset="1" stop-color="var(--chapa-sombra)" />
		</linearGradient>
		<linearGradient id="{id}-laton" x1=".15" y1="0" x2=".85" y2="1">
			<stop offset="0" stop-color="var(--metal-luz)" /><stop offset=".3" stop-color="var(--metal)" />
			<stop offset=".62" stop-color="var(--metal-medio)" /><stop offset=".8" stop-color="var(--metal-claro)" /><stop offset="1" stop-color="var(--metal-medio)" />
		</linearGradient>
		<circle class="caida" cy="9" r="296" />
		<circle r="292" fill="url(#{id}-chapa)" />
		<circle class="remaches-de-puerta" r="276" pathLength="60" />
		<circle class="ranura" r="236" />
		<circle r="230" fill="url(#{id}-chapa)" />
		{#each serie(15) as i (i)}
			<g transform="rotate({(i + 0.5) * 24})">
				<path class="cajetin" d="M-19-274H19V-204H-19Z" />
				<path class={['cerradero', { retirado: !nueva }]} d="M-14-269H14V-209H-14Z" />
				<path class="canto-de-laton" d={nueva ? 'M-12-265H12V-206H-12Z' : 'M-12-236H12V-206H-12Z'} fill="url(#{id}-laton)" />
				<path class="canto-de-laton" d="M-21-203H21V-181H-21Z" fill="url(#{id}-laton)" />
			</g>
		{/each}
		<path class="pan-de-oro" d="M0-172A172 172 0 1 1-.1-172ZM0-165A165 165 0 1 0 .1-165ZM0-182L9-172 0-162-9-172ZM0 162L9 172 0 182-9 172ZM-172-9-163 0-172 9-181 0ZM172-9 181 0 172 9 163 0Z" />
		<circle class="caida" cx="4" cy="12" r="106" />
		<circle class="canto-de-laton" cy="2" r="106" fill="url(#{id}-laton)" />
		<circle class="anillo-de-esmalte" cy="2" r="95" />
		<circle class="marfil-de-esfera" cy="2" r="87" />
		<circle class="marcas" cy="2" r="77" pathLength="100" />
		<g transform="translate(0 2) rotate({nueva ? 0 : -66})">
			<path class="canto-de-laton" d="M0-76 17-16A26 26 0 1 1-17-16Z" fill="url(#{id}-laton)" />
			<circle class="ranura" r="7" />
		</g>
		{#if nueva}
			<!-- La cerradura recién puesta: cuatro cifras, y todavía con su etiqueta. -->
			<path class="canto-de-laton" d="M-98 116H98L106 124V176L98 184H-98L-106 176V124Z" fill="url(#{id}-laton)" />
			<path class="ranura" d="M-88 126H88V174H-88Z" />
			{#each ['3', '1', '4', '2'] as cifra, i (i)}
				<path class="marfil-de-esfera" d="M{i * 43 - 83} 130h37v40h-37z" />
				<text class="cifra-de-puerta" x={i * 43 - 64.5} y="163">{cifra}</text>
			{/each}
			<path class="cordel" d="M98 178C112 186 118 192 122 204" />
			<path class="rotulo" d="M110 214 122 198 136 210 150 266 124 273Z" />
		{:else}
			<path class="canto-de-laton" d="M-86-153H86L94-145V-127L86-119H-86L-94-127V-145Z" fill="url(#{id}-laton)" />
			<path class="canto-de-laton" d="M-16 118H16L20 122V152L16 156H-16L-20 152V122Z" fill="url(#{id}-laton)" />
			<path class="ranura" d="M-4.500 138A7 7 0 1 1 4.500 138L7 149H-7Z" />
		{/if}
	</g>
{/snippet}

<svg
	class={parada === 'banco' ? ['banco', sala] : undefined}
	viewBox="0 0 1200 520"
	preserveAspectRatio={franja ? 'xMidYMid slice' : 'xMidYMax slice'}
	aria-hidden="true"
	focusable="false"
>
	<defs>
		<linearGradient id="{id}-cielo" x1="0" y1="0" x2="0" y2="1">
			<stop class="cielo-alto" offset="0" />
			<stop class="cielo-bajo" offset="1" />
		</linearGradient>
		<radialGradient id="{id}-halo">
			<stop class={['halo', { escaparate: parada === 'banco' || [3, 4, 5, 6, 7, 8, 9, 10, 11, 15].includes(Number(parada)) }]} offset="0" />
			<stop class="halo-fin" offset="1" />
		</radialGradient>
		{#if parada === 4}
			<radialGradient id="{id}-azul">
				<stop class="azul" offset="0" /><stop class="azul medio-azul" offset=".3" /><stop class="azul fin-azul" offset="1" />
			</radialGradient>
		{:else if parada === 5}
			<radialGradient id="{id}-niebla">
				<stop class="niebla" offset="0" /><stop class="niebla media-niebla" offset=".55" /><stop class="niebla fin-niebla" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-haz" gradientUnits="userSpaceOnUse" cx="745" cy="196" r="640">
				<stop class="halo escaparate" offset="0" /><stop class="halo-fin" offset="1" />
			</radialGradient>
		{:else if parada === 6}
			<radialGradient id="{id}-verde">
				<stop class="verde" offset="0" /><stop class="verde fin-verde" offset="1" />
			</radialGradient>
		{:else if parada === 11}
			<pattern id="{id}-azulejos" width="44" height="36" patternUnits="userSpaceOnUse" y="10">
				<path class="azulejo" d="M0 0H44V36H0Z" />
				<path class="juntas-de-azulejo" d="M0 0H44M0 18H44M11 0V18M33 18V36" />
			</pattern>
		{:else if parada === 12}
			<radialGradient id="{id}-ladrillo" gradientUnits="userSpaceOnUse" cx="600" cy="320" r="640">
				<stop class="ladrillo-cerca" offset="0" /><stop class="ladrillo-lejos" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-cal" gradientUnits="userSpaceOnUse" cx="600" cy="320" r="640">
				<stop class="cal-cerca" offset="0" /><stop class="cal-lejos" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-charco">
				<stop class="lumbre" offset="0" /><stop class="lumbre fin-lumbre" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-lumbre" gradientUnits="userSpaceOnUse" cx="600" cy="320" r="560">
				<stop class="lumbre" offset="0" /><stop class="lumbre media-lumbre" offset=".34" /><stop class="lumbre fin-lumbre" offset="1" />
			</radialGradient>
			<pattern id="{id}-hiladas" width="44" height="24" patternUnits="userSpaceOnUse" y="8">
				<path class="llagas" d="M0 0H44M0 12H44M11 0V12M33 12V24" />
			</pattern>
		{:else if parada === 13}
			<radialGradient id="{id}-piedra" gradientUnits="userSpaceOnUse" cx="600" cy="250" r="640">
				<stop class="piedra-cerca" offset=".2" /><stop class="piedra-media" offset=".5" /><stop class="piedra-lejos" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-opal" gradientUnits="userSpaceOnUse" cx="600" cy="250" r="164">
				<stop class="opal" offset=".1" /><stop class="opal fin-opal" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-claridad" gradientUnits="userSpaceOnUse" cx="600" cy="250" r="470">
				<stop class="claridad" offset=".34" /><stop class="claridad media-claridad" offset=".6" /><stop class="claridad fin-claridad" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-charco">
				<stop class="claridad" offset="0" /><stop class="claridad fin-claridad" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-penumbra" gradientUnits="userSpaceOnUse" cx="600" cy="250" r="700">
				<stop class="penumbra fin-penumbra" offset=".36" /><stop class="penumbra" offset="1" />
			</radialGradient>
			<pattern id="{id}-sillares" width="104" height="60" patternUnits="userSpaceOnUse" y="20">
				<path class="juntas-de-torre" d="M0 0H104M0 30H104M26 0V30M78 30V60" />
			</pattern>
		{:else if parada === 14}
			<radialGradient id="{id}-ceniza" gradientUnits="userSpaceOnUse" cx="560" cy="280" r="640">
				<stop class="ceniza-cerca" offset=".1" /><stop class="ceniza-media" offset=".5" /><stop class="ceniza-lejos" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-foco">
				<stop class="foco" offset="0" /><stop class="foco medio-foco" offset=".45" /><stop class="foco fin-foco" offset="1" />
			</radialGradient>
			<linearGradient id="{id}-cono" gradientUnits="userSpaceOnUse" x1="770" y1="168" x2="430" y2="400">
				<stop class="cono" offset="0" /><stop class="cono fin-cono" offset="1" />
			</linearGradient>
			<linearGradient id="{id}-claraboya" gradientUnits="userSpaceOnUse" x1="0" y1="98" x2="0" y2="500">
				<stop class="cenital" offset="0" /><stop class="cenital fin-cenital" offset="1" />
			</linearGradient>
			<radialGradient id="{id}-rincones" gradientUnits="userSpaceOnUse" cx="600" cy="290" r="700">
				<stop class="rincon fin-rincon" offset=".42" /><stop class="rincon" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-charco">
				<stop class="claridad" offset="0" /><stop class="claridad fin-claridad" offset="1" />
			</radialGradient>
			<pattern id="{id}-ondas" width="18" height="108" patternUnits="userSpaceOnUse" y="118">
				<path class="onda" d="M4.500 0V108" /><path class="onda clara" d="M13 0V108" /><path class="onda" d="M0 1H18" />
			</pattern>
		{:else if parada === 15}
			<radialGradient id="{id}-nave" gradientUnits="userSpaceOnUse" cx="600" cy="170" r="680">
				<stop class="nave-cerca" offset=".08" /><stop class="nave-media" offset=".55" /><stop class="nave-lejos" offset="1" />
			</radialGradient>
			<radialGradient id="{id}-verdor">
				<stop class="verdor" offset="0" /><stop class="verdor medio-verdor" offset=".4" /><stop class="verdor fin-verdor" offset="1" />
			</radialGradient>
			<linearGradient id="{id}-caida" gradientUnits="userSpaceOnUse" x1="0" y1="124" x2="0" y2="450">
				<stop class="verdor" offset="0" /><stop class="verdor fin-verdor" offset="1" />
			</linearGradient>
			<radialGradient id="{id}-rincones" gradientUnits="userSpaceOnUse" cx="600" cy="270" r="700">
				<stop class="esquina fin-esquina" offset=".5" /><stop class="esquina" offset="1" />
			</radialGradient>
			<pattern id="{id}-alicatado" width="26" height="26" patternUnits="userSpaceOnUse" y="312">
				<path class="juntas-de-alicatado" d="M0 0H26M0 0V26" />
			</pattern>
			<clipPath id="{id}-sin-vestir"><path d="M200 240H344V340H200Z" /></clipPath>
			<clipPath id="{id}-vestidas"><path d="M344 240H872V340H344Z" /></clipPath>
		{:else if parada === 'banco'}
			<radialGradient id="{id}-muro" gradientUnits="userSpaceOnUse" cx="600" cy="276" r="680">
				<stop offset=".12" stop-color="var(--muro-cerca)" /><stop offset=".5" stop-color="var(--muro-medio)" /><stop offset="1" stop-color="var(--muro-lejos)" />
			</radialGradient>
			<radialGradient id="{id}-lumbre">
				<stop offset="0" stop-color="var(--lumbre)" /><stop offset=".45" stop-color="var(--lumbre)" stop-opacity=".34" /><stop offset="1" stop-color="var(--lumbre)" stop-opacity="0" />
			</radialGradient>
			<radialGradient id="{id}-roja">
				<stop class="roja" offset="0" /><stop class="roja media-roja" offset=".45" /><stop class="roja fin-roja" offset="1" />
			</radialGradient>
			<linearGradient id="{id}-entra" gradientUnits="userSpaceOnUse" x1="1060" y1="0" x2="600" y2="60">
				<stop class="entra" offset="0" /><stop class="entra fin-entra" offset="1" />
			</linearGradient>
			<clipPath id="{id}-boca"><ellipse cx="1052" cy="262" rx="88" ry="172" /></clipPath>
			<linearGradient id="{id}-alba" x1="0" y1="0" x2="0" y2="1">
				<stop class="alba-alta" offset="0" /><stop class="alba-media" offset=".42" /><stop class="alba-baja" offset=".68" />
			</linearGradient>
			<radialGradient id="{id}-rincones" gradientUnits="userSpaceOnUse" cx="600" cy="270" r="700">
				<stop class="esquina fin-esquina" offset=".45" /><stop class="esquina" offset="1" />
			</radialGradient>
		{/if}
	</defs>
	<rect width="1200" height="520" fill="url(#{id}-cielo)" />

	{#if parada === 0}
		<!-- Estación del Norte: la marquesina, el tren, el reloj y la consigna. -->
		{@render tejados()}
		<path class="cristal" d="M0 0H1200V96H0Z" />
		<path class="hierro" d="M0 84H1200V104H0ZM0 20H1200V28H0Z" />
		<path class="tirante" d={serie(20).map((i) => `M${i * 60} 28L${i * 60 + 30} 84L${i * 60 + 60} 28`).join('')} />
		{#each [130, 470, 930] as x (x)}
			<path class="hierro" d="M{x} 104H{x + 18}V440H{x}ZM{x - 6} 420H{x + 24}V440H{x - 6}Z" />
			<path class="tirante grueso" d="M{x + 9} 190C{x + 9} 140 {x - 40} 110 {x - 80} 106M{x + 9} 190C{x + 9} 140 {x + 58} 110 {x + 98} 106" />
		{/each}
		<path class="medio" d="M620 250C620 226 640 216 670 216H1200V430H620Z" />
		<path class="claro" d="M620 352H1200V362H620ZM620 380H1200V384H620Z" />
		{#each serie(6) as i (i)}
			<rect class="ventana" x={650 + i * 98} y="256" width="74" height="70" rx="6" />
			<path class="medio" d="M{685 + i * 98} 256H{689 + i * 98}V326H{685 + i * 98}Z" />
		{/each}
		<path class="cerca" d="M640 430A26 26 0 0 1 692 430ZM720 430A26 26 0 0 1 772 430ZM960 430A26 26 0 0 1 1012 430ZM1040 430A26 26 0 0 1 1092 430Z" />
		<!-- La consigna, con un casillero abierto. -->
		<rect class="medio" x="-10" y="226" width="380" height="214" />
		{#each serie(3) as f (f)}
			{#each serie(6) as c (c)}
				<rect class="puerta" x={4 + c * 60} y={238 + f * 66} width="52" height="58" rx="3" />
				<circle class="oro" cx={46 + c * 60} cy={268 + f * 66} r="3" />
			{/each}
		{/each}
		<rect class="hueco" x="244" y="304" width="52" height="58" rx="3" />
		<path class="puerta" d="M296 304 326 296V370L296 362Z" />
		<!-- El reloj del andén. -->
		<path class="hierro" d="M716 104H724V140H716Z" />
		<circle class="hierro" cx="720" cy="172" r="38" />
		<circle class="esfera" cx="720" cy="172" r="30" />
		<path class="tirante grueso" d="M720 172V150M720 172 734 180" />
		<path class="anden" d="M0 440H1200V520H0Z" />
		<path class="claro" d="M0 440H1200V447H0Z" />
		<ellipse class="vapor" cx="650" cy="426" rx="90" ry="20" />
		<ellipse class="vapor" cx="560" cy="440" rx="70" ry="14" />
		{#each [139, 479, 939] as x (x)}
			{#each [x - 58, x + 58] as g (g)}
				<path class="hierro" d="M{g - 2} 108H{g + 2}V142H{g - 2}ZM{g - 12} 142H{g + 12}V148H{g - 12}Z" />
				{@render farola(g, 158, 120)}
				<circle class="bombilla" cx={g} cy="158" r="11" />
			{/each}
		{/each}
	{:else if parada === 1}
		<!-- La oficina de apartados: una pared de casilleros con etiqueta, el mostrador y la ventana. -->
		<rect class="medio" width="1200" height="520" />
		<path class="hierro" d="M0 0H1200V34H0Z" />
		{#each serie(4) as f (f)}
			{#each serie(12) as c (c)}
				{@const x = 16 + c * 78}
				{@const y = 48 + f * 88}
				<rect class={(c * 5 + f * 3) % 11 === 0 ? 'hueco' : 'puerta'} {x} {y} width="70" height="80" rx="4" />
				<rect class="rotulo" x={x + 12} y={y + 12} width="46" height="16" rx="2" />
				{#if (c * 5 + f * 3) % 11 !== 0}<circle class="oro" cx={x + 58} cy={y + 52} r="4" />{/if}
			{/each}
		{/each}
		<rect class="hierro" x="972" y="60" width="200" height="270" rx="4" />
		<rect class="ventana" x="984" y="72" width="176" height="246" />
		<path class="persiana" d={serie(9).map((i) => `M984 ${84 + i * 14}H1160`).join('')} />
		<path class="hierro" d="M1068 72H1076V318H1068ZM984 226H1160V232H984Z" />
		<!-- Las lámparas del mostrador. -->
		{#each [330, 720] as x (x)}
			<path class="hierro" d="M{x - 2} 34H{x + 2}V150H{x - 2}Z" />
			<path class="cerca" d="M{x - 46} 178C{x - 40} 152 {x + 40} 152 {x + 46} 178Z" />
			<ellipse class="ventana" cx={x} cy="180" rx="30" ry="6" />
			{@render farola(x, 200, 190)}
		{/each}
		<path class="cerca" d="M0 424H1200V520H0Z" />
		<path class="claro" d="M0 416H1200V428H0Z" />
		<path class="tirante" d={serie(9).map((i) => `M${40 + i * 140} 446h100v60h-100z`).join('')} />
		<!-- El timbre y el libro de registro. -->
		<path class="oro" d="M836 416C836 394 876 394 876 416ZM853 392H859V398H853Z" />
		<path class="rotulo" d="M190 416 200 402H286L296 416Z" />
	{:else if parada === 2}
		<!-- El mercado, cerrado: la nave de hierro, los toldos, las básculas y las bombillas de feria. -->
		{@render tejados()}
		<path class="cristal" d="M0 170 600 10 1200 170V0H0Z" />
		<path class="hierro" d="M0 178 600 18 1200 178V160L600 0 0 160Z" />
		<path class="tirante" d={serie(15).map((i) => `M${40 + i * 80} ${10}V${170 - (160 * (600 - Math.abs(i * 80 - 560))) / 600 + 8}`).join('')} />
		{#each [60, 420, 760, 1120] as x (x)}
			<path class="hierro" d="M{x} 120H{x + 14}V440H{x}Z" />
		{/each}
		{#each [100, 480, 820] as x, i (x)}
			<rect class="medio" x={x + 10} y="280" width="270" height="160" />
			<path class="persiana" d={serie(7).map((j) => `M${x + 20} ${316 + j * 13}H${x + 270}`).join('')} />
			{#each serie(8) as j (j)}
				<path
					class={j % 2 === i % 2 ? 'toldo' : 'rotulo'}
					d="M{x + 14 + j * 32.75} 236H{x + 46.75 + j * 32.75}L{x + 50 + j * 36.25} 292A18 12 0 0 1 {x + 13.75 + j * 36.25} 292Z"
				/>
			{/each}
			<path class="cerca" d="M{x} 404H{x + 290}V440H{x}Z" />
		{/each}
		<!-- La báscula grande, con su esfera. -->
		<path class="hierro" d="M656 300H664V404H656ZM620 404H700V416H620Z" />
		<path class="oro" d="M612 300H708L694 314H626Z" />
		<circle class="hierro" cx="660" cy="262" r="40" />
		<circle class="esfera" cx="660" cy="262" r="32" />
		<path class="tirante grueso" d="M660 262 678 242M634 262h6M680 262h6M660 236v6" />
		<path class="cable" d="M0 150Q105 206 210 170T420 170 630 170 840 170 1050 170 1200 150" />
		{#each serie(14) as i (i)}
			{@const y = 176 + (i % 2) * 14}
			{@render farola(20 + i * 88, y, 34)}
			<circle class="bombilla" cx={20 + i * 88} cy={y} r="6" />
		{/each}
		<path class="anden" d="M0 440H1200V520H0Z" />
		<path class="cerca" d="M40 440 52 400H132L144 440ZM1010 440V396H1090V440ZM1050 396V366H1120V440H1090V396Z" />
	{:else if parada === 3}
		<!-- La calle de los talleres: la sastrería, la Relojería La Puntual, cerrada, y la cerrajería. -->
		<g transform="translate(34 -112)">{@render tejados()}</g>
		<!-- La sastrería: un traje y un maniquí con el metro al cuello, debajo del toldo. -->
		<path class="medio" d="M0 30H396V440H0Z" />
		<path class="claro" d="M0 24H402V34H0ZM0 160H396V166H0Z" />
		<path class="hueco" d="M34 66H86V146H34ZM218 66H270V146H218ZM310 66H362V146H310Z" />
		<path class="ventana" d="M126 66H178V146H126Z" />
		<path class="tirante" d="M60 66V146M152 66V146M244 66V146M336 66V146M34 98H86M126 98H178M218 98H270M310 98H362" />
		<path class="cerca" d="M14 176H390V440H14Z" />
		<path class="ventana" d="M34 196H94V226H34ZM34 246H94V372H34ZM122 256H378V394H122Z" />
		<path class="hierro" d="M61 246H67V372H61ZM34 304H94V310H34Z" />
		<circle class="oro" cx="102" cy="330" r="5" />
		{@render farola(250, 330, 190)}
		<rect class="rotulo" x="116" y="182" width="268" height="44" rx="3" />
		<rect class="filete" x="122" y="187" width="256" height="34" rx="2" />
		<text class="tinta" x="250" y="215">Sastrería</text>
		<g transform="translate(192 280)">
			<path class="hierro" d="M-9 0H9L14 7C28 9 36 16 38 30L42 72H30L25 42 26 98H-26L-25 42-30 72H-42L-38 30C-36 16-28 9-14 7ZM-2 98H2V114H-2Z" />
			<path class="rotulo" d="M-8 1H8L10 8 0 46-10 8Z" />
			<path class="toldo" d="M-3 5H3L5 30 0 38-5 30Z" />
		</g>
		<g transform="translate(296 288)">
			<path class="puerta" d="M-7-4H7V6C22 8 29 16 28 30 26 42 19 48 20 62L25 88H-25L-20 62C-19 48-26 42-28 30-29 16-22 8-7 6Z" />
			<path class="hierro" d="M-9-10H9V-3H-9ZM-2 88H2V106H-2Z" />
			<path class="filete grueso" d="M-10 6C-14 24-8 34-12 50M10 6C15 28 9 40 13 66" />
		</g>
		<path class="toldo" d="M340 330H352V394H340Z" />
		<path class="medio" d="M354 318H367V394H354Z" />
		<path class="mediodia" d="M0 166H396V174H0ZM122 256H378V288H122Z" />
		<path class="toldo" d={`M122 228H378L392 262${'a11.75 10 0 0 1 -23.5 0'.repeat(12)}Z`} />
		<path class="rotulo" d="M112.5 255H389.5L391 259H111Z" />
		<!-- La Puntual: el cierre a medio bajar, los relojes del escaparate cada uno con su hora y luz por debajo de la puerta. -->
		<path class="puerta" d="M396 92H500C530 52 670 52 700 92H808V440H396Z" />
		<path class="claro" d="M390 88H500C530 48 670 48 700 88H814V98H698C668 60 532 60 502 98H390ZM396 160H808V166H396Z" />
		<path class="hueco" d="M436 112H484V152H436ZM576 112H624V152H576ZM716 112H764V152H716ZM600 74A9 9 0 1 1 600 92 9 9 0 0 1 600 74Z" />
		<path class="tirante" d="M460 112V152M600 112V152M740 112V152" />
		<path class="hierro" d="M404 176H800V228H404ZM404 228H734V440H404Z" />
		{@render farola(764, 290, 96)}
		<rect class="filete" x="411" y="182" width="382" height="40" rx="3" />
		<text x="602" y="213">Relojería La Puntual</text>
		<path class="medio" d="M424 240H634V380H424Z" />
		<path class="cristal" d="M424 272H634V380H424Z" />
		<path class="persiana" d={serie(4).map((i) => `M424 ${244 + i * 8}H634`).join('')} />
		<path class="hierro" d="M424 268H634V274H424ZM424 376H634V394H424ZM466 376 470 368H490L494 376ZM526 376 530 368H546L550 376Z" />
		{#each [[454, 312, 21, 'l-7 -13m7 13l13 7'], [508, 309, 16, 'l8 -7m-8 7v-11'], [559, 314, 21, 'l-10 6m10 -6l4 -15'], [480, 361, 12, 'v-8m0 8h6'], [538, 362, 11, 'l-5 4m5 -4l3 -6']] as const as [x, y, r, agujas] (x)}
			<circle class="oro" cx={x} cy={y} {r} />
			<circle class="esfera" cx={x} cy={y} r={r - 4} />
			<path class="tirante" d="M{x} {y}{agujas}" />
		{/each}
		<path class="oro" d="M592 292 609 281 626 292V376H592Z" />
		<circle class="esfera" cx="609" cy="307" r="12" />
		<path class="hierro" d="M599 326H619V370H599Z" />
		<path class="tirante" d="M609 307V299M609 307H615" />
		<path class="filete" d="M609 326V350" />
		<circle class="oro" cx="609" cy="354" r="6" />
		<path class="cerca" d="M648 240H724V440H648Z" />
		<path class="medio" d="M658 252H714V372H658ZM658 384H714V428H658Z" />
		<path class="tirante" d="M672 292 686 268 700 292" />
		<rect class="rotulo" x="654" y="289" width="64" height="24" rx="2" />
		<text class="tinta chico" x="686" y="305">Cerrado</text>
		<path class="ventana" d="M650 434H722V440H650Z" />
		<path class="mediodia" d="M396 98H502V104H396ZM698 98H808V104H698ZM396 166H808V174H396ZM404 228H800V240H404Z" />
		<path class="tirante grueso" d="M736 238H764V252M738 262C738 250 746 242 758 240" />
		<circle class="hierro" cx="764" cy="290" r="40" />
		<circle class="esfera" cx="764" cy="290" r="33" />
		<circle class="horas" cx="764" cy="290" r="28" />
		<path class="tirante grueso" d="M764 290 744 279M764 290 762.5 274" />
		<!-- La cerrajería: un taller bajo, con sus llaves colgadas y la grande en la puerta. -->
		<path class="cerca" d="M1118 104H1146V160H1118Z" />
		<path class="medio" d="M808 146H1200V440H808Z" />
		<path class="claro" d="M808 142H1200V152H808Z" />
		<path class="cerca" d="M816 176H1084V228H816ZM816 228H1000V440H816ZM1092 440V270A42 42 0 0 1 1176 270V440Z" />
		<rect class="filete" x="823" y="182" width="254" height="40" rx="3" />
		<text x="950" y="214">Cerrajería</text>
		<path class="ventana" d="M830 242H986V362H830ZM1104 270A30 30 0 0 1 1164 270Z" />
		{@render farola(908, 316, 150)}
		<path class="hierro" d="M830 349H986V363H830ZM844 300H902V349H844Z" />
		<path class="tirante" d={`M830 248H986${[16, 24, 20, 27, 22].map((l, i) => `M${850 + i * 29} 248a8 8 0 1 0 .1 0m0 16v${l}m0 -4h8m-8 -9h6`).join('')}`} />
		<path class="oro" d="M873 313A12 12 0 1 1 873 337 12 12 0 0 1 873 313ZM1104 340A5 5 0 1 1 1104 350 5 5 0 0 1 1104 340Z" />
		<path class="tirante" d="M873 325V316" />
		<path class="tirante grueso" d="M932 321V318A12 12 0 0 1 956 318V321" />
		<path class="oro" d="M924 319H964V349H924Z" />
		<path class="mediodia" d="M808 152H1200V160H808ZM816 228H1084V240H816Z" />
		<path class="tirante grueso" d="M1002 238H1040V246M1004 262C1004 250 1012 242 1026 240" />
		<circle class="filete llave" cx="1040" cy="263" r="15" />
		<path class="oro" d="M1036 278H1044V346H1036ZM1031 284H1049V290H1031ZM1044 318H1060V326H1044ZM1044 334H1056V344H1044Z" />
		<path class="anden" d="M0 440H1200V520H0Z" />
		<path class="luz" d="M34 447H94L80 500H6ZM122 447H378L420 512H92ZM650 447H722L736 474H640ZM830 447H986L1030 512H800Z" />
		<path class="mediodia" d="M0 447H1200V460H0Z" />
		<path class="claro" d="M0 440H1200V447H0Z" />
	{:else if parada === 4}
		<!-- Las cocheras: el lucernario, los tranvías y, en el suelo, las agujas que dan a la vía circular. -->
		<path class="cristal" d="M0 0H1200V140H0Z" />
		<path
			class="tirante"
			d={serie(17)
				.map((i) => `M${40 + i * 70} 134V${(132 - 120 * Math.sqrt(1 - ((i - 8) / 8.3) ** 2)).toFixed(0)}`)
				.join('')}
		/>
		<path class="tirante" d="M20 134A580 66 0 0 1 1180 134" />
		<path class="medio" fill-rule="evenodd" d="M0 0H1200V400H0ZM20 128A580 118 0 0 1 1180 128Z" />
		<path class="claro" fill-rule="evenodd" d="M8 128A592 128 0 0 1 1192 128V136H8ZM20 128A580 118 0 0 1 1180 128Z" />
		<path class="anden" d="M0 400H1200V520H0Z" />
		<path class="luz" d="M488 406H712L780 520H420Z" />
		<path class="luz azulada" d="M900 406H1062L1190 520H930Z" />
		<path class="rayo" d="M150 136H330L230 520H-30ZM480 136H720L660 520H350ZM860 136H1050L1130 520H850Z" />
		<path class="claro" d="M0 400H1200V406H0Z" />
		<!-- El portón del medio y el del taller. -->
		<path class="puerta" d="M474 400V306A126 98 0 0 1 726 306V400ZM824 400V306A126 98 0 0 1 1076 306V400Z" />
		<path class="hueco" d="M488 400V308A112 86 0 0 1 712 308V400ZM838 400V308A112 86 0 0 1 1062 308V400Z" />
		<path class="cerca" d="M486 164H714V212H486ZM870 164H1030V212H870Z" />
		<path class="filete" d="M493 170H707V206H493ZM877 170H1023V206H877Z" />
		<text x="600" y="199">Cocheras</text>
		<text x="950" y="199">Taller</text>
		{@render farola(600, 330, 170)}
		<g transform="translate(600 400)">{@render tranvia('Circular', true)}</g>
		{@render farola(600, 354, 50)}
		<g transform="translate(934 400)">{@render tranvia('Fuera', false)}</g>
		{@render arco(1034, 344, 150)}
		<path class="pavesas" d="M1034 344Q1066 350 1080 398M1034 344Q1050 366 1056 398M1034 344Q1012 364 1008 398" />
		<!-- La Línea 1, de lado, con el trole en el cable. -->
		<path class="cable" d="M0 146Q300 160 600 148T1200 146M110 134V151M1140 134V144" />
		<path class="tirante grueso" d="M130 196 262 156" />
		<path class="cerca" d="M-10 208H336C366 208 378 218 382 234H-10ZM-10 194H296C306 194 312 200 314 210H-10Z" />
		<path class="marfil" d="M-10 232H384V312H-10Z" />
		<path class="luna" d={serie(5).map((i) => `M${-22 + i * 62} 244h50v54h-50z`).join('')} />
		<path class="hueco" d="M292 240H366V368H292Z" />
		<path class="coche" d="M-10 312H292V372H-10ZM328 312H386V356C386 366 380 372 370 372H328Z" />
		<path class="marfil" d="M-10 312H292V319H-10ZM328 312H386V319H328Z" />
		<path class="filete" d="M-10 364H292M328 364H384M310 242V366M348 242V312" />
		<text x="140" y="352">Línea 1</text>
		<path class="hierro" d="M20 372H386V382H20ZM54 400A20 20 0 0 1 94 400ZM254 400A20 20 0 0 1 294 400Z" />
		<circle class="bombilla" cx="382" cy="338" r="8" />
		{@render arco(262, 156, 110)}
		<!-- Las lámparas de sodio. -->
		{#each [432, 778] as x (x)}
			<path class="hierro" d="M{x - 2} 134H{x + 2}V196H{x - 2}ZM{x - 26} 214C{x - 22} 192 {x + 22} 192 {x + 26} 214Z" />
			{@render farola(x, 222, 120)}
			<ellipse class="bombilla" cx={x} cy="215" rx="17" ry="5" />
		{/each}
		<!-- El cuadro de palancas del guardagujas. -->
		<path class="cerca" d="M1108 330H1200V400H1108Z" />
		<path class="claro" d="M1102 326H1200V334H1102Z" />
		<path class="tirante grueso" d="M1126 334 1118 284M1150 334 1142 284M1174 334 1188 288" />
		<path class="oro" d="M1118 272A8 8 0 1 1 1118 288 8 8 0 0 1 1118 272ZM1142 272A8 8 0 1 1 1142 288 8 8 0 0 1 1142 272ZM1189 276A8 8 0 1 1 1189 292 8 8 0 0 1 1189 276Z" />
		<!-- La vía circular, vista casi a ras del suelo, y la aguja de cada portón: los raíles van embutidos en el pavimento. -->
		<path
			class="carril"
			d="M100 474A500 42 0 0 1 1100 474 500 42 0 0 1 100 474ZM196 474A404 29 0 0 1 1004 474 404 29 0 0 1 196 474ZM554 406C552 422 520 433 430 434.5M646 406C643 434 590 446 460 446.8M646 406C648 422 680 433 770 434.5M554 406C557 434 610 446 740 446.8M888 406C886 424 850 433 760 434.2M980 406C977 436 920 447 800 448.8"
		/>
		<!-- La palanca de una aguja, con su señal. -->
		<path class="hierro" d="M781 330H789V470H781ZM768 464H822V474H768Z" />
		<path class="tirante grueso" d="M798 466 820 414" />
		<circle class="oro" cx="821" cy="410" r="8" />
		<path class="hierro" d="M785 292 821 328 785 364 749 328Z" />
		<path class="esfera" d="M785 301 812 328 785 355 758 328Z" />
		<path class="tirante flecha" d="M780 344V312M774 319 780 312 786 319M780 340Q780 330 797 329M791 323 798 329 791 335" />
	{:else if parada === 5}
		<!-- El muelle: el faro y las grúas en la niebla, un vapor que descarga y, a la izquierda, las taquillas de la consigna. -->
		<path fill="url(#{id}-haz)" d="M745 196-60-94V84ZM745 196 1260 268V382Z" />
		{@render niebla([[900, 170, 520, 190], [420, 230, 420, 130]])}
		<g class="bruma" transform="translate(604 344) scale(-.54 .54)">{@render grua()}</g>
		<g class="bruma" transform="translate(500 344) scale(.4)">{@render grua()}</g>
		<path class="lejos" d="M440 350 520 334H880L960 350Z" />
		{@render niebla([[560, 330, 260, 60], [900, 320, 260, 56]])}
		{@render farola(745, 196, 110)}
		<path class="marfil" d="M730 214H760L772 336H718Z" />
		<path class="toldo" d="M727.3 241H762.7L765 265H725ZM722.500 290H767.500L770 314H720Z" />
		<path class="hierro" d="M724 206H766V214H724ZM730 184C732 168 758 168 760 184ZM743 158H747V172H743ZM741 326V336H749V326A4 4 0 0 0 741 326Z" />
		<path class="bombilla" d="M733 184H757V206H733Z" />
		<path class="tirante fino" d="M741 184V206M749 184V206" />
		<path class="mar" d="M0 344H1200V436H0Z" />
		<path class="ola" d="M470 366H560M600 358H680M640 384H740M500 402H600M800 368H860M700 412H820M790 396H850M452 384H484" />
		<path class="reflejo" d="M722 354H768M730 366H762M716 378H776M734 391H758M726 405H766" />
		{@render niebla([[660, 346, 300, 30]])}
		<!-- El vapor, amarrado. -->
		<path class="hierro" d="M1116 168H1154V250H1116Z" />
		<path class="toldo" d="M1116 182H1154V204H1116Z" />
		<path class="marfil" d="M1090 276H1210V332H1090ZM1112 240H1210V276H1112Z" />
		<path class="luna" d="M1124 250H1142V268H1124ZM1152 250H1170V268H1152ZM1180 250H1198V268H1180ZM1104 290H1126V312H1104ZM1138 290H1160V312H1138ZM1172 290H1194V312H1172Z" />
		<path class="puerta" d="M850 300C920 322 1000 328 1210 328V436H900C886 400 866 350 850 300Z" />
		<path class="toldo" d="M889 408H1210V436H900Z" />
		<path class="filete marino" d="M850 301C920 323 1000 329 1210 329" />
		<path class="hierro" d={serie(7).map((i) => `M${922 + i * 42} 354a8 8 0 1 0 .1 0Z`).join('')} />
		<path class="luna" d={serie(7).map((i) => `M${922 + i * 42} 357a5 5 0 1 0 .1 0Z`).join('')} />
		{@render niebla([[1010, 424, 280, 40]])}
		<!-- El suelo del muelle, con los raíles de la grúa. -->
		<path class="anden" d="M0 432H1200V520H0Z" />
		<path class="claro" d="M0 430H1200V438H0Z" />
		<path class="carril" d="M430 466H1200M430 476H1200" />
		<path class="luz" d="M50 438H530L590 520H10ZM1146 438H1206L1266 520H1086Z" />
		<!-- La grúa grande, con un cajón colgado de su cadena. -->
		<g transform="translate(1030 470)">{@render grua()}</g>
		<path class="cadena" d="M864 60V166" />
		<path class="tirante" d="M864 176 826 204M864 176 902 204M858 168H870V180H858Z" />
		<path class="rotulo" d="M820 202H908V264H820Z" />
		<path class="tirante" d="M820 202H908V264H820ZM820 217H908M820 249H908M838 217 890 249M890 217 838 249" />
		{@render farola(500, 246, 138)}
		{@render farola(1176, 246, 138)}
		<!-- La consigna: cada taquilla con su número y su cerradura. La 08 está abierta y tiene puesta la llave. -->
		<g transform="translate(30)">
			<path class="cerca" d="M-40 84H418L448 122H-40Z" />
			<path class="tirante" d={serie(12).map((i) => `M${i * 38 - 20} 86l${1 + i * 2.4} 34`).join('')} />
			<path class="medio" d="M-40 122H432V436H-40Z" />
			<path class="claro" d="M-40 120H448V130H-40Z" />
			<path class="cerca" d="M112 170H324V218H112Z" />
			<path class="filete" d="M118 176H318V212H118Z" />
			<text x="218" y="204">Consigna</text>
			<path class="hierro" d="M6 226H426V436H6Z" />
			{#each serie(14) as i (i)}
				{@const x = 13 + (i % 7) * 58}
				{@const y = 233 + Math.floor(i / 7) * 100}
				<rect class={i === 2 ? 'hueco' : 'puerta'} {x} {y} width="52" height="93" rx="3" />
				{#if i !== 2}
					<rect class="rotulo" x={x + 10} y={y + 9} width="32" height="19" rx="2" />
					<text class="tinta numero" x={x + 26} y={y + 23.5}>{`${i + 6}`.padStart(2, '0')}</text>
					<path class="tirante rejilla" d="M{x + 12} {y + 40}h28m-28 9h28m-28 9h28" />
					<circle class="oro" cx={x + 42} cy={y + 73} r="4" />
				{/if}
			{/each}
			<path class="toldo" d="M136 290H174V322H136Z" />
			<path class="filete" d="M148 290V284H162V290M136 300H174M144 296V305M166 296V305" />
			<path class="claro" d="M129 233 100 223V338L129 326Z" />
			<path class="tirante rejilla" d="M106 264 123 268M106 274 123 277M106 284 123 286" />
			<path class="filete llavin" d="M110 300A6 6 0 1 1 109.900 300M110 312V332M110 326H117M110 332H116" />
			{#each [66, 370] as x (x)}
				<path class="tirante grueso" d="M{x} 132V194" />
				<path class="cerca" d="M{x - 24} 206C{x - 18} 184 {x + 18} 184 {x + 24} 206Z" />
				{@render farola(x, 218, 108)}
				<ellipse class="bombilla" cx={x} cy="207" rx="17" ry="5" />
			{/each}
			<g transform="translate(404 84)">{@render gaviota()}</g>
		</g>
		<!-- Los norays y el cabo del vapor. -->
		<path class="cabo" d="M888 354C884 410 872 436 852 441" />
		<circle class="hierro" cx="889" cy="352" r="7" />
		{#each [600, 764, 846] as x (x)}
			<path class="hierro" d="M{x - 20} 452H{x + 20}V460H{x - 20}ZM{x - 12} 432H{x + 12}V452H{x - 12}ZM{x - 18} 420H{x + 18}Q{x + 20} 432 {x + 12} 434H{x - 12}Q{x - 20} 432 {x - 18} 420Z" />
		{/each}
		<path class="cabo" d="M833 440H859M833 446H859" />
		<g transform="translate(764 420)">{@render gaviota()}</g>
		<!-- Las farolas. -->
		{#each [500, 1176] as x (x)}
			<path class="hierro" d="M{x - 4} 262H{x + 4}V444H{x - 4}ZM{x - 13} 430H{x + 13}V446H{x - 13}ZM{x - 18} 230 {x} 216 {x + 18} 230ZM{x - 15} 230H{x + 15}L{x + 9} 264H{x - 9}Z" />
			<path class="bombilla" d="M{x - 11} 234H{x + 11}L{x + 6} 259H{x - 6}Z" />
		{/each}
		<g class="rasa">{@render niebla([[660, 486, 460, 36], [1090, 508, 300, 26], [150, 508, 300, 22]])}</g>
	{:else if parada === 6 && sala !== 'p06b'}
		<!-- Las ventanillas de consulta: los ficheros, las tres rejas de latón y la mesa donde se lee sin llevarse nada. -->
		{@render archivo([140, 362, 994], 678)}
		<!-- El fichero, con un cajón fuera. -->
		<path class="madera oscura" d="M0 196H288V440H0Z" />
		<path class="madera clara" d="M0 188H296V198H0ZM0 432H294V440H0Z" />
		{#each serie(30) as i (i)}
			{@const x = 6 + (i % 5) * 56}
			{@const y = 204 + Math.floor(i / 5) * 38}
			<rect class={i === 13 ? 'hueco' : 'madera'} {x} {y} width="52" height="34" rx="2" />
			{#if i !== 13}
				<rect class="rotulo" x={x + 14} y={y + 5} width="24" height="13" rx="1" />
				<text class="tinta chico" x={x + 26} y={y + 15.5}>{'ABCDEFGHIJKLMNÑOPQRSTUVWXYZ&*?'[i]}</text>
				<path class="oro" d="M{x + 20} {y + 22}H{x + 32}C{x + 32} {y + 31} {x + 20} {y + 31} {x + 20} {y + 22}Z" />
			{/if}
		{/each}
		<path class="madera oscura" d="M176 286H222V320L230 334H168L176 320Z" />
		<path class="marfil" d="M180 288H218V322H180Z" />
		<path class="tirante fino" d="M181 294H217M181 300H217M180 306H218M179 312H219" />
		<path class="toldo" d="M190 283H202V289H190Z" />
		<path class="madera clara" d="M165 316H233V354H165Z" />
		<rect class="rotulo" x="185" y="321" width="28" height="14" rx="1" />
		<text class="tinta chico" x="199" y="332.5">N</text>
		<path class="oro" d="M192 339H206C206 349 192 349 192 339Z" />
		<!-- Encima, los legajos atados y los planos enrollados. -->
		<path class="toldo" d="M22 172H94V188H22Z" />
		<path class="rotulo" d="M28 156H88V172H28Z" />
		<path class="puerta" d="M24 142H90V156H24Z" />
		<path class="filete" d="M58 142V188M24 149H90M22 180H94" />
		<path class="marfil" d="M196 188 184 134 196 131 210 188ZM214 188 216 124H230L228 188ZM232 188 250 138 262 142 246 188Z" />
		<path class="madera" d="M190 158H254L248 188H196Z" />
		<!-- El mostrador y sus tres ventanillas. -->
		<path class="madera oscura" d="M440 166H916V440H440Z" />
		<path class="madera clara" d="M428 158H928V168H428ZM440 212H916V217H440Z" />
		<path class="filete" d="M450 174H906V206H450Z" />
		<text x="678" y="200">Ventanillas de consulta</text>
		{#each [462, 618, 774] as x, i (x)}
			{@const arco = `M${x} 358V272A60 44 0 0 1 ${x + 120} 272V358Z`}
			<path class="hueco" d={arco} />
			{#if i < 2}
				<path class="puerta" d={[0, 1, 2, 3, 5, 6, 7, 8].map((n) => `M${x + 12 + n * 11} ${n % 3 === 1 ? 262 : 258}h8v${n % 3 === 1 ? 28 : 32}h-8z`).join('')} />
				<path class="madera" d="M{x} 290H{x + 120}V295H{x}Z" />
				{@render farola(x + 60, 326, 74)}
				<path
					class="filete reja"
					d={serie(7)
						.map((n) => `M${x + 15 + n * 15} ${(272 - 44 * Math.sqrt(1 - ((n - 3) / 4) ** 2)).toFixed(0)}V326`)
						.join('')}
				/>
				<path class="filete grueso" d="M{x + 1} 272H{x + 119}M{x + 1} 326H{x + 119}" />
			{:else}
				<path class="persiana" d={serie(12).map((n) => `M${x + (n < 4 ? [26, 14, 7, 2][n]! : 0)} ${238 + n * 10}H${x + 120 - (n < 4 ? [26, 14, 7, 2][n]! : 0)}`).join('')} />
				<path class="tirante" d="M{x + 34} 292 {x + 60} 270 {x + 86} 292" />
				<rect class="rotulo" x={x + 20} y="290" width="80" height="26" rx="2" />
				<text class="tinta numero" x={x + 60} y="308">Cerrada</text>
			{/if}
			<path class="marco laton" d={arco} />
			<circle class="esfera" cx={x + 60} cy="230" r="14" />
			<circle class="filete" cx={x + 60} cy="230" r="14" />
			<text class="tinta numero" x={x + 60} y="235.500">{i + 1}</text>
			<path class="talla" d="M{x} 384H{x + 120}V428H{x}Z" />
		{/each}
		<path class="madera clara" d="M428 356H928V370H428Z" />
		<path class="luz" d="M560 370H644L668 440H536ZM716 370H800L824 440H692Z" />
		<path class="rotulo" d="M494 349H550V356H490Z" />
		<path class="toldo" d="M486 342H548V349H486Z" />
		<path class="oro" d="M662 356C662 340 690 340 690 356ZM674 336H678V342H674Z" />
		{#each [600, 756] as x (x)}<g transform="translate({x} 356)">{@render lampara()}</g>{/each}
		<!-- Los postes de la cola. -->
		{@render postes(640, 160)}
		<!-- El reloj de pared. -->
		<circle class="madera oscura" cx="1128" cy="222" r="44" />
		<circle class="oro" cx="1128" cy="222" r="38" />
		<circle class="esfera" cx="1128" cy="222" r="33" />
		<circle class="horas" cx="1128" cy="222" r="28" />
		<path class="tirante grueso" d="M1128 222V200M1128 222 1142 231" />
		<path class="cerca" d="M1064 282H1192V318H1064Z" />
		<path class="filete" d="M1069 287H1187V313H1069Z" />
		<text class="menor" x="1128" y="307">Silencio</text>
		<!-- La mesa de lectura, con un expediente abierto. -->
		<path class="madera oscura" d="M944 440H962V500H944ZM1172 440H1190V500H1172Z" />
		<path class="madera" d="M936 422H1200V444H936Z" />
		<path class="madera clara" d="M924 410H1200V424H924Z" />
		<path class="toldo" d="M958 402H1078L1086 411H950Z" />
		<path class="marfil" d="M964 398Q992 390 1018 400 1044 390 1072 398L1080 408H956Z" />
		<path class="tirante fino" d="M976 400 1008 402M1030 402 1062 400" />
		<g transform="translate(1130 410) scale(1.3)">{@render lampara()}</g>
	{:else if parada === 6}
		<!-- La sala de recortes, en el mismo edificio: los periódicos en sus varillas, el tablón, la mesa y el teletipo. -->
		{@render archivo([338, 902], 622)}
		<path class="madera oscura" d="M12 158H24V440H12ZM252 158H264V440H252Z" />
		<path class="madera clara" d="M4 152H272V162H4ZM4 434H272V442H4Z" />
		<path class="madera oscura" d="M24 172H252V180H24ZM24 308H252V316H24Z" />
		{#each ['Mañana', 'Tarde', 'Noche', 'Extra'] as edicion, i (edicion)}
			{@render periodico(30 + (i % 2) * 112, i < 2 ? 180 : 316, edicion, i % 3 === 0)}
		{/each}
		<!-- El rótulo y el tablón, con un hilo que lo junta todo. -->
		<path class="madera oscura" d="M458 160H786V210H458Z" />
		<path class="filete" d="M466 167H778V203H466Z" />
		<text x="622" y="195">Sala de recortes</text>
		<path class="madera oscura" d="M506 258H738V370H506Z" />
		<path class="corcho" d="M514 266H730V362H514Z" />
		<g transform="translate(524 278) rotate(-3)">{@render recorte(54, 72)}</g>
		<g transform="translate(594 272) rotate(2)">{@render recorte(78, 54)}</g>
		<g transform="translate(606 336) rotate(-2)">{@render recorte(48, 22)}</g>
		<g transform="translate(680 282) rotate(3)">{@render recorte(42, 66)}</g>
		<path class="cordon hilo" d="M550 283 632 279 700 289M632 279 630 341" />
		<path class="toldo" d={[[550, 283], [632, 279], [700, 289], [630, 341]].map(([x, y]) => `M${x} ${y! - 5}a5 5 0 1 0 .1 0Z`).join('')} />
		<!-- Las tijeras grandes, en su clavo. -->
		<path class="cable" d="M778 258 768 278M778 258 788 278" />
		<circle class="oro" cx="778" cy="258" r="4" />
		<g transform="translate(778 286) scale(.86)">{@render tijeras()}</g>
		<!-- La balda de los tomos encuadernados. -->
		<path class="madera clara" d="M988 246H1200V255H988Z" />
		{#each serie(9) as i (i)}
			{@const x = 996 + i * 22.5}
			<path class={['toldo', 'puerta', 'madera'][i % 3]} d="M{x} {[178, 186, 172][i % 3]}H{x + 20}V246H{x}Z" />
			<path class="filete" d="M{x} {[194, 202, 188][i % 3]}H{x + 20}M{x} 230H{x + 20}" />
		{/each}
		<!-- El teletipo, en su mueble, y la cinta que da la vuelta por las dos poleas: una casilla por byte. -->
		<path class="madera oscura" d="M1000 408H1188V492H1000Z" />
		<path class="talla" d="M1014 424H1088V480H1014ZM1100 424H1174V480H1100Z" />
		<path class="madera clara" d="M990 398H1200V410H990Z" />
		<path class="rotulo" d="M1064 270H1148V336H1064Z" />
		<path class="titular" d="M1074 282H1138M1074 292H1130M1074 302H1138M1074 312H1112" />
		<path class="hierro" d="M1050 322H1162V336H1050Z" />
		<path class="coche" d="M1022 344C1022 334 1028 330 1038 330H1168C1178 330 1184 334 1184 344V398H1022Z" />
		<path class="hueco" d="M1052 338H1160V350H1052Z" />
		<path class="hierro" d="M1014 366H1188L1196 398H1006Z" />
		<path class="teclas" d="M1024 373H1180M1019 381.500H1186M1014 390H1190" />
		<path class="hierro" d="M988 338H1024V362H988Z" />
		<path class="oro" d="M984 334H1000V342H984Z" />
		<path class="cinta" d="M980 238H1004V336H980ZM392 238H416V392H392Z" />
		<path class="casillas" d="M980 262h24m-24 22h24m-24 22h24M392 262h24m-24 22h24m-24 22h24m-24 22h24m-24 22h24m-24 22h24" />
		<path class="cinta" d="M404 224H992V248H404Z" />
		{#each serie(27) as i (i)}
			{@const x = 424 + i * 20.4}
			{@const letra = 'EXTRAÑ·A SEÑ·AL EN EL BANCO'[i]}
			{@const doble = letra === 'Ñ'}
			{#if letra !== '·'}
				<path class="casillas" d="M{x} 224V248" />
				<text class="tinta letra" x={x + (doble ? 20.4 : 10.2)} y="241.500">{letra}</text>
				{#if doble}<path class="oro" d="M{x + 8} 244H{x + 11}V248H{x + 30}V244H{x + 33}V252H{x + 8}Z" />{/if}
			{/if}
		{/each}
		<path class="ventanilla" d="M730 217H607.500V256H730" />
		<path class="ventanilla punteada" d="M730 217V256" />
		{#each [404, 992] as x (x)}
			<circle class="oro" cx={x} cy="236" r="17" />
			<circle class="madera oscura" cx={x} cy="236" r="6" />
		{/each}
		<!-- La mesa larga: una hoja con su hueco, lo que se ha cortado, más tijeras y el bote de cola. -->
		<path class="madera oscura" d="M300 430H320V508H300ZM916 430H936V508H916Z" />
		<path class="madera clara" d="M316 384H918L966 424H268Z" />
		<path class="madera" d="M268 424H966V438H268Z" />
		<g transform="matrix(1 0 -.8 .42 562 389)">{@render recorte(150, 74, true)}</g>
		<g transform="matrix(1 .08 -.8 .42 750 390)">{@render recorte(66, 46)}</g>
		<g transform="matrix(.3 .4 -1.050 -.08 742 407)">{@render tijeras()}</g>
		<path class="cinta" d="M392 384H416C416 396 440 392 440 400S400 412 376 404 384 388 392 392Z" />
		<path class="rotulo" d="M914 378H940V408C940 414 914 414 914 408Z" />
		<path class="toldo" d="M914 386H940V399H914Z" />
		<path class="tirante grueso" d="M927 378 935 350" />
		<path class="luz" d="M424 384H508L540 424H390ZM822 384H906L940 424H796Z" />
		{#each [466, 866] as x (x)}<g transform="translate({x} 400) scale(1.1)">{@render lampara()}</g>{/each}
	{:else if parada === 7}
		<!-- La sala de fichas: los archivadores, la pared de tallar, el tablón y las dos mesas, con la noche entre las lamas. -->
		{@render tejados()}
		<path class="luces" d="M296 262h7v10h-7zM318 270h7v10h-7zM404 296h7v10h-7zM1050 288h7v10h-7zM1120 258h7v10h-7zM1134 258h7v10h-7z" />
		<path class="calle" d="M258 46H448V322H258ZM990 46H1180V322H990Z" />
		{#each [330, 1110] as x (x)}{@render farola(x, 170, 170)}{/each}
		<path class="pared" fill-rule="evenodd" d="M0 0H1200V440H0ZM258 46V322H448V46ZM990 46V322H1180V46Z" />
		<path class="friso" d="M0 334H1200V440H0Z" />
		<path class="acero claro" d="M0 328H1200V335H0ZM0 0H1200V9H0Z" />
		<path class="acero oscuro" d="M0 432H1200V440H0Z" />
		<g transform="translate(258 46)">{@render persiana(238, 0)}</g>
		<g transform="translate(990 46)">{@render persiana(196, 26)}</g>
		<path class="linoleo" d="M0 440H1200V520H0Z" />
		<path class="tiras" d="{tiras(300, 446, 190, 5, 14, 26)}{tiras(846, 446, 190, 5, 14, 26)}{tiras(724, 24, 206, 9, 14, 7)}" />
		<!-- La pared de tallar: una raya cada diez centímetros. -->
		<path class="medida" d="M512 30H688V440H512Z" />
		<path class="titular" d={serie(19).map((i) => `M${i % 5 ? 556 : 548} ${51 + i * 20}H${i % 5 ? 644 : 652}`).join('')} />
		<path class="tirante fino" d="M548 51H652M548 151H652M548 251H652M548 351H652" />
		{#each serie(19) as i (i)}
			{#each [529, 671] as x (x)}
				<text class="tinta chico" {x} y={55 + i * 20}>{(2 - i / 10).toFixed(2).replace('.', ',')}</text>
			{/each}
		{/each}
		<path class="acero claro" d="M506 24H694V32H506ZM506 30H512V440H506ZM688 30H694V440H688Z" />
		<!-- El rótulo y el tablón. -->
		<path class="cerca" d="M716 170H962V208H716Z" />
		<path class="filete" d="M722 175H956V203H722Z" />
		<text x="839" y="199">Sala de fichas</text>
		<path class="acero claro" d="M716 214H962V338H716Z" />
		<path class="corcho" d="M722 220H956V332H722Z" />
		<g transform="translate(728 225) rotate(-1.500 37 25)">{@render policial('sombrero')}</g>
		<g transform="translate(803 224) rotate(1 37 25)">{@render policial('moño')}</g>
		<g transform="translate(877 226) rotate(-1 37 25)">{@render policial('gorra')}</g>
		<g transform="translate(802 279) rotate(1.500 37 25)">{@render policial('gorra')}</g>
		<g transform="translate(878 278) rotate(-1 37 25)">{@render policial(undefined)}</g>
		<path class="toldo" d={[[765, 226], [840, 226], [914, 228], [839, 281], [915, 280]].map(([x, y]) => `M${x} ${y! - 3.5}a3.500 3.500 0 1 0 .1 0Z`).join('')} />
		<!-- Los archivadores, con un cajón fuera; encima, la gorra de plato y la caja de los objetos perdidos. -->
		<path class="acero oscuro" d="M0 212H242V440H0Z" />
		{#each serie(16) as i (i)}
			{@const x = 2 + (i % 4) * 60}
			{@const y = 218 + Math.floor(i / 4) * 55}
			{@const fuera = i === 6}
			{#if fuera}
				<path class="hueco" d="M{x} {y}H{x + 58}V{y + 51}H{x}Z" />
				<path class="rotulo" d="M{x + 6} {y + 2}H{x + 24}V{y - 3}H{x + 40}V{y + 2}H{x + 52}V{y + 30}H{x + 6}Z" />
				<path class="titular" d="M{x + 12} {y + 10}H{x + 46}" />
			{/if}
			<g transform={fuera ? `translate(${x - 4} ${y + 16}) scale(1.14 1)` : `translate(${x} ${y})`}>
				<rect class={['acero', { claro: fuera }]} width="58" height="51" rx="2" />
				<rect class="rotulo" x="11" y="8" width="36" height="16" rx="1" />
				<text class="tinta chico" x="29" y="20">{['A', 'B', 'C', 'CH', 'D', 'E-F', 'G', 'H-I', 'J-K', 'L', 'LL', 'M', 'N-Ñ', 'O-R', 'S-T', 'U-Z'][i]}</text>
				<path class="oro" d="M17 32H41V37H17Z" />
			</g>
		{/each}
		<path class="acero claro" d="M-4 206H246V214H-4Z" />
		<path class="gorra" d="M28 182C22 172 34 160 66 160S110 172 104 182L98 194H34Z" />
		<path class="baquelita" d="M34 188H98V197H34ZM36 196H96C96 206 84 206 66 206S36 206 36 196Z" />
		<path class="oro" d="M66 168 73 172V180L66 187 59 180V172Z" />
		<path class="corcho" d="M134 170H226V206H134Z" />
		<path class="brazo" d="M206 172 218 148C222 140 232 144 228 152" />
		<path class="rotulo" d="M146 178H214V198H146Z" />
		<text class="tinta chico" x="180" y="192">Perdidos</text>
		<!-- La cámara de las fichas, en su trípode, con el plato del fogonazo. -->
		<path class="brazo" d="M752 386 728 474M756 386 788 474M754 386 757 470M776 346V318" />
		<path class="acero claro" d="M754 306H800L794 320H760Z" />
		<path class="baquelita" d="M746 342H792V384H746ZM726 346H748V380H726ZM716 352H728V374H716Z" />
		<path class="lustre" d="M731 348V378M737 348V378M743 348V378M752 348H786" />
		<path class="oro" d="M710 351H717V375H710Z" />
		<!-- Las dos mesas, de chapa. -->
		{#each [[238, 270], [828, 380]] as const as [x, ancho] (x)}
			<path class="acero oscuro" d="M{x + 10} 366H{x + ancho - 10}V452H{x + 10}Z" />
			<path class="acero" d="M{x + 8} 366H{x + 82}V466H{x + 8}ZM{x + ancho - 82} 366H{x + ancho - 8}V466H{x + ancho - 82}Z" />
			{#each [x + 8, x + ancho - 82] as c (c)}
				<path class="tirante fino" d="M{c + 6} 374h62v24h-62zM{c + 6} 403h62v24h-62zM{c + 6} 432h62v26h-62z" />
				<path class="oro" d="M{c + 27} 383h20v5h-20zM{c + 27} 412h20v5h-20zM{c + 27} 442h20v5h-20z" />
			{/each}
			<path class="acero claro" d="M{x} 354H{x + ancho}V367H{x}Z" />
		{/each}
		<g transform="translate(284 354)">{@render telefono()}</g>
		<g transform="translate(484 354) scale(-1 1)">{@render flexo()}</g>
		<g transform="translate(394 354)">{@render maquina()}</g>
		<g transform="translate(1000 354)">{@render maquina()}</g>
		<!-- El café y la radio, encendida. -->
		<path class="lustre" d="M885 329C880 323 890 319 885 312M895 329C890 323 900 319 895 312" />
		<path class="esfera" d="M874 334H904C904 348 900 354 894 354H884C878 354 874 348 874 334Z" />
		<path class="tirante fino" d="M903 338C912 336 912 348 901 348" />
		<path class="brazo" d="M1184 298V206" />
		<path class="baquelita" d="M1122 354V306C1122 298 1126 294 1134 294H1186C1194 294 1198 298 1198 306V354Z" />
		<path class="lustre" d="M1126 312V306C1126 300 1129 298 1134 298H1166" />
		<path class="acero claro" d="M1130 306H1162V346H1130Z" />
		<path class="tirante" d="M1130 314H1162M1130 322H1162M1130 330H1162M1130 338H1162" />
		<path class="ventana" d="M1168 306H1192V322H1168Z" />
		<path class="tirante fino" d="M1174 312V318M1180 308V320M1186 312V318" />
		<path class="oro" d="M1174 330A5.500 5.500 0 1 1 1174 341 5.500 5.500 0 0 1 1174 330ZM1188 330A5.500 5.500 0 1 1 1188 341 5.500 5.500 0 0 1 1188 330Z" />
		{@render farola(1180, 314, 44)}
		<g transform="translate(1094 354) scale(-1 1)">{@render flexo()}</g>
	{:else if parada === 8}
		<!-- La sala de juego: las tragaperras, el rincón de la orquesta, los ventanales y la mesa de la ruleta, bajo las arañas. -->
		{@render tejados()}
		<path class="luces" d="M368 262h7v10h-7zM384 270h7v10h-7zM420 284h7v10h-7zM762 270h7v10h-7zM800 306h7v10h-7zM816 300h7v10h-7z" />
		<path class="granate" fill-rule="evenodd" d="M0 0H1200V440H0Z{[405, 795].map((x) => `M${x - 56} 352V100A56 56 0 0 1 ${x + 56} 100V352Z`).join('')}" />
		<path class="lises" d={PAPEL} />
		<path class="granate oscuro" d="M0 362H1200V440H0Z" />
		<path class="filete" d={[[14, 212], [252, 246], [512, 176], [702, 186], [902, 284]].map(([x, ancho]) => `M${x} 376h${ancho}v50h-${ancho}z`).join('')} />
		<path class="oro" d="M0 356H1200V363H0ZM0 0H1200V7H0Z" />
		<path class="granate oscuro" d="M0 7H1200V18H0ZM0 434H1200V440H0Z" />
		{#each [405, 795] as x (x)}<g transform="translate({x})">{@render arcada()}</g>{/each}
		<path class="alfombra" d="M0 440H1200V520H0Z" />
		<path class="rombos" d={ROMBOS} />
		<!-- El rótulo, con sus bombillas. -->
		{@render farola(970, 212, 170)}
		<rect class="cerca" x="884" y="170" width="172" height="86" rx="30" />
		<rect class="bombillas" x="891" y="177" width="158" height="72" rx="23" />
		<rect class="filete" x="899" y="185" width="142" height="56" rx="15" />
		<text class="local" x="970" y="210">Casino</text>
		<text class="local" x="970" y="233">Oriente</text>
		<!-- Las tragaperras. -->
		<g transform="translate(66 444)">{@render tragaperras(['cereza', 'campana', 'cereza'])}</g>
		<g transform="translate(184 444)">{@render tragaperras(['siete', 'cereza', 'siete'])}</g>
		<!-- El rincón de la orquesta: el contrabajo en su pie y, en el atril, la trompeta con su sordina. -->
		<path class="madera oscura" d="M492 432H700V446H492Z" />
		<path class="oro" d="M488 427H704V433H488Z" />
		<path class="madera clara" d="M606 266H613L615 332C634 330 641 342 636 356 632 368 632 372 640 384 650 402 640 426 610 426S570 402 580 384C588 372 588 368 584 356 579 342 586 330 604 332Z" />
		<path class="madera oscura" d="M606 250C604 242 616 242 614 250L613 340H607ZM600 386H620V390H600ZM597 360C594 368 599 372 596 380M623 360C626 368 621 372 624 380M606 426H614V430H606Z" />
		<path class="tirante fino" d="M610 262V388M598 256H622M600 262H620M593 358C588 366 596 372 591 380M627 358C632 366 624 372 629 380" />
		<path class="brazo dorado" d="M532 384V424M532 414 516 427M532 414 548 427" />
		<path class="hueco" d="M504 346H560L556 386H508Z" />
		<path class="filete" d="M510 351H554L551 381H513Z" />
		<path class="filete grueso" d="M508 334H566M528 334A6.500 6.500 0 0 0 528 347H548A6.500 6.500 0 0 0 548 334" />
		<path class="oro" d="M488 322C495 330 504 332 514 332V336C504 336 495 338 488 346ZM564 329H569V339H564ZM531 324H535V350H531ZM537 324H541V350H537ZM543 324H547V350H543Z" />
		<path class="rotulo" d="M489 327V341L478 345V323Z" />
		<!-- La mesa: el paño verde, con su tablero, y la ruleta en la punta. -->
		<path class="madera oscura" d="M706 404H734L728 482H712ZM906 410H934L928 486H912ZM1126 410H1154L1148 486H1132Z" />
		<path class="madera" d="M632 316C634 366 690 386 790 386H1200V424H800C700 424 648 400 632 346Z" />
		<path class="filete" d="M646 372C672 402 720 412 800 412H1200" />
		<path class="tapete" d="M1206 264H790C690 264 640 290 640 316S690 370 790 370H1206Z" />
		<path class="borde" d="M1206 264H790C690 264 640 290 640 316S690 370 790 370H1206" />
		<g transform="matrix(1 0 .22 .86 922 281)">
			<path class="toldo" d={ROJOS.map(casilla).join('')} />
			<path class="negras" d={serie(36).map((i) => i + 1).filter((n) => !ROJOS.includes(n)).map(casilla).join('')} />
			<path class="rayas" d="M0 0H240V60H0ZM0 20H240M0 40H240M80 0V80M160 0V80M0 60V80H240V60{serie(11).map((i) => `M${20 + i * 20} 0V60`).join('')}M0 0H-14L-22 30-14 60H0" />
		</g>
		{#each [[1000, 306, 4, 'toldo'], [1022, 340, 2, 'oro'], [1086, 324, 6, 'negras'], [1144, 300, 3, 'oro'], [1168, 346, 5, 'toldo']] as const as [x, y, cuantas, color] (x)}
			<g transform="translate({x} {y})">{@render monton(cuantas, color)}</g>
		{/each}
		<g transform="translate(770 312)">{@render ruleta()}</g>
		<!-- Los taburetes. -->
		{#each [840, 1020, 1190] as x (x)}
			<path class="brazo dorado" d="M{x} 424V486M{x - 20} 500 {x} 482 {x + 20} 500" />
			<path class="toldo" d="M{x - 30} 416C{x - 30} 406 {x + 30} 406 {x + 30} 416L{x + 27} 428H{x - 27}Z" />
			<path class="oro" d="M{x - 28} 426H{x + 28}V431H{x - 28}Z" />
		{/each}
		<!-- Las arañas. -->
		<g transform="translate(600 92)">{@render arana()}</g>
		<g transform="translate(236 196) scale(.86)">{@render arana()}</g>
	{:else if parada === 9}
		<!-- El vestíbulo: la cúpula de cristal, la escalera con su reloj, los despachos de arriba y las ventanillas de abajo. -->
		<path class="cupula" d="M400 0H800V150H400Z" />
		<path class="estrellas" d="M474 104h.1M524 66h.1M566 112h.1M580 58h.1M628 98h.1M640 44h.1M690 60h.1M686 116h.1M748 108h.1M722 74h.1M438 118h.1" />
		<path
			class="nervios"
			d="M404 138A196 124 0 0 1 796 138M600 14V138{[56, 108, 152, 182].map((r) => `M${600 - r} 138A${r} 124 0 0 1 ${600 + r} 138`).join('')}M419 92Q600 66 781 92M470 44Q600 26 730 44"
		/>
		<path class="nervios relleno" d="M572 10H628L622 24H578Z" />
		<path class="marmol" fill-rule="evenodd" d="M0 0H1200V440H0ZM404 138A196 124 0 0 1 796 138Z" />
		<path class="moldura" d="M397 138A203 131 0 0 1 803 138" />
		<path class="marmol pulido" d="M360 138H840V152H360ZM360 166H840V171H360Z" />
		<path class="marmol hondo" d={serie(24).map((i) => `M${366 + i * 20} 152h10v9h-10z`).join('')} />
		<path class="marmol pulido" d="M0 26H362V40H0ZM838 26H1200V40H838Z" />
		<path class="marmol hondo" d={serie(36).map((i) => `M${(i < 18 ? 4 : 484) + i * 20} 40h10v8h-10z`).join('')} />
		{@render ala()}
		<g transform="translate(1200) scale(-1 1)">{@render ala()}</g>
		{#each [[170, 300, 130], [1030, 300, 130], [342, 244, 130], [858, 244, 130]] as const as [x, y, r] (x)}{@render farola(x, y, r)}{/each}
		{#each [57, 149, 241, 959, 1051, 1143] as x (x)}<text class="tinta chico" {x} y="126">Privado</text>{/each}
		<!-- El descansillo, con el reloj donde otros ponen un retrato. -->
		<path class="marmol hondo" d="M508 186H692V318H508Z" />
		<path class="marmol" d="M514 192H686V318H514Z" />
		<path class="vetas" d="M520 214C544 220 540 244 556 258M644 300C660 284 672 286 682 270M392 188C404 196 402 204 416 212M806 186C796 196 800 208 786 218" />
		<path class="marmol pulido" d="M488 180H508V318H488ZM692 180H712V318H692ZM482 171H514V181H482ZM686 171H718V181H686Z" />
		{@render subida()}
		<g transform="translate(1200) scale(-1 1)">{@render subida()}</g>
		{#each [500, 700] as x (x)}
			{@render farola(x, 234, 120)}
			{@render aplique(x, 250, 0.9)}
		{/each}
		<circle class="oro" cx="600" cy="236" r="38" />
		<circle class="esfera" cx="600" cy="236" r="33" />
		<circle class="horas" cx="600" cy="236" r="28" />
		<path class="tirante grueso" d="M600 236V213M600 236 585 227" />
		<path class="oro" d="M562 282H638V287H562ZM574 276H626V282H574Z" />
		<!-- El suelo, con su rosa de mármoles, y la escalera, con su alfombra. -->
		<path class="marmol hondo" d="M0 440H1200V520H0Z" />
		<path class="juntas" d="M0 462H1200M0 490H1200{serie(15).map((i) => i - 7).filter((i) => i).map((i) => `M${600 + i * 92} 440L${600 + i * 138} 520`).join('')}" />
		<ellipse class="marmol" cx="600" cy="478" rx="330" ry="34" />
		<ellipse class="marmol hondo" cx="600" cy="480" rx="296" ry="28" />
		<path class="marmol" d="M400 461 600 473 800 461 700 480 800 501 600 488 400 501 500 480Z" />
		<path class="marmol pulido" d="M600 508 642 489 880 480 642 471H558L320 480 558 489Z" />
		<path class="marmol" d="M482 318H718L{600 + tramo(456)} 456H{600 - tramo(456)}Z" />
		<path class="marmol hondo" d={PELDANOS.slice(0, 9).map((y) => deLadoALado(y + 4, 2.5, tramo(y))).join('')} />
		<path class="marmol pulido" d="{deLadoALado(314, 12, 124)}{PELDANOS.map((y) => deLadoALado(y, 4, tramo(y))).join('')}" />
		<path class="moqueta" d="M544 314H656L{600 + tramo(460, 56, 0.24)} 460H{600 - tramo(460, 56, 0.24)}Z" />
		<path class="huella" d={PELDANOS.map((y) => deLadoALado(y, 4, tramo(y, 56, 0.24))).join('')} />
		<path class="filete" d="{PELDANOS.slice(0, 9).map((y) => `M${(597 - tramo(y, 56, 0.24)).toFixed(1)} ${(y + 6).toFixed(1)}H${(603 + tramo(y, 56, 0.24)).toFixed(1)}`).join('')}M551 314 {608 - tramo(460, 56, 0.24)} 460M649 314 {592 + tramo(460, 56, 0.24)} 460" />
		{#each [1, -1] as lado (lado)}
			<g transform="translate(600) scale({lado} 1)">
				<path class="balaustres" d={serie(7).map((i) => `M${130 + i * 9.5} ${296 + i * 13.5}V${(326 + i * 17.6).toFixed(1)}`).join('')} />
				<path class="pasamanos" d="M122 280 200 392" />
				<path class="marmol pulido" d="M110 274H134V326H110ZM107 268H137V276H107ZM184 392H220V464H184ZM178 384H226V394H178ZM178 456H226V466H178Z" />
				<path class="marmol hondo" d="M192 402H212V448H192Z" />
				{@render farola(202, 330, 140)}
				<path class="oro" d="M192 384C194 374 200 374 199 364V352H205V364C204 374 210 374 212 384ZM190 344H214L209 353H195Z" />
				<circle class="bombilla" cx="202" cy="329" r="16" />
			</g>
			<g transform="translate({600 + lado * 202} 486) scale(1 .22)">{@render farola(0, 0, 130)}</g>
		{/each}
		<!-- El letrero grande, el número por el que van y las cuatro ventanillas. -->
		<path class="cerca" d="M26 217H314V247H26Z" />
		<path class="filete" d="M31 221H309V243H31Z" />
		<text class="publico" x="170" y="239">Atención al público</text>
		<path class="cerca" d="M926 217H1134V247H926Z" />
		<path class="filete" d="M931 221H1129V243H931Z" />
		<text class="publico" x="984" y="239">Turno</text>
		{#each ['0', '8', '7'] as cifra, i (i)}
			<path class="rotulo" d="M{1040 + i * 27} 223h24v18h-24z" />
			<path class="casillas" d="M{1040 + i * 27} 232h24" />
			<text class="tinta menor" x={1052 + i * 27} y="239">{cifra}</text>
		{/each}
		<g transform="translate(44)">{@render taquilla('Padrón', true)}</g>
		<g transform="translate(184)">{@render taquilla('Pólizas', true)}</g>
		<g transform="translate(904)">{@render taquilla('Urbanismo', false)}</g>
		<g transform="translate(1044)">{@render taquilla('Registro', true)}</g>
		<!-- Encima de los mostradores: el tampón y su sello, el timbre y las instancias, por triplicado. -->
		<path class="baquelita" d="M60 344H96V352H60Z" />
		<path class="toldo" d="M63 341H93V345H63Z" />
		<path class="madera clara" d="M103 344H127V352H103ZM110 344C113 336 108 334 109 327 110 319 120 319 121 327 122 334 117 336 120 344Z" />
		<path class="oro" d="M204 352C204 338 230 338 230 352ZM215 333H219V340H215Z" />
		<path class="rotulo" d="M1056 344H1098V352H1056ZM1060 337H1101V344H1060ZM1054 330H1096V337H1054Z" />
		<path class="tirante fino" d="M1056 344H1101M1054 337H1101" />
		<!-- Las dos columnas, de abajo arriba. -->
		{#each [342, 858] as x (x)}
			{@render columna(x)}
			{@render farola(x, 244, 76)}
			{@render aplique(x, 262)}
		{/each}
		{@render aplique(170, 316, 0.8)}
		{@render aplique(1030, 316, 0.8)}
		<!-- El banco de esperar, con un paraguas olvidado, y los legajos que nadie ha venido a buscar. -->
		<path class="madera oscura" d="M58 440H72V484H58ZM258 440H272V484H258Z" />
		<path class="madera" d="M50 390H280V402H50ZM54 408H276V420H54ZM60 384H72V436H60ZM258 384H270V436H258Z" />
		<path class="madera clara" d="M44 432H286V443H44Z" />
		<path class="cerca" d="M218 384 226 392 208 466 204 482 201 465Z" />
		<path class="tirante doble" d="M223 388 227 370C229 360 217 358 215 367" />
		{#each [[946, 456, 104], [958, 428, 88], [950, 404, 92]] as const as [x, y, ancho] (y)}
			<path class="toldo" d="M{x - 4} {y + 18}h{ancho + 8}v8h-{ancho + 8}zM{x - 4} {y - 2}h{ancho + 8}v6h-{ancho + 8}z" />
			<path class="rotulo" d="M{x} {y + 4}h{ancho}v14h-{ancho}z" />
			<path class="casillas" d="M{x} {y + 9}h{ancho}M{x} {y + 14}h{ancho}" />
			<path class="filete" d="M{x + ancho / 2} {y - 2}v28" />
		{/each}
		<!-- De día, lo que entra por la cúpula. -->
		<path class="rayo de-la-cupula" d="M452 138H540L700 520H580ZM566 138H632L836 520H738ZM660 138H690L904 520H866Z" />
	{:else if parada === 10}
		<!-- El vestíbulo del hotel: la recepción, el ascensor de reja, el guardarropa y la puerta giratoria. -->
		{@render tejados()}
		<path class="luces" d="M1040 296h9v13h-9zM1062 318h9v13h-9zM1146 300h9v13h-9zM1166 330h9v13h-9z" />
		<path class="hierro" d="M1078 262H1082V440H1078ZM1072 250H1088L1084 266H1076Z" />
		{@render farola(1080, 258, 110)}
		<path class="miel" fill-rule="evenodd" d="M0 0H1200V440H0ZM1010 440V160H1190V440ZM1016 148A84 84 0 0 1 1184 148Z" />
		<path class="miel rayado" d={serie(25).map((i) => `M${i * 40 + 8} 0h20v352h-20z`).join('')} />
		<path class="marmol pulido" d="M0 0H1200V20H0Z" />
		<path class="oro" d="M0 20H1200V25H0Z" />
		<path class="madera" d="M0 352H1004V440H0Z" />
		<path class="talla" d={serie(9).map((i) => `M${12 + i * 112} 370h88v52h-88z`).join('')} />
		<path class="madera clara" d="M0 346H1004V354H0Z" />
		<path class="madera oscura" d="M0 432H1004V440H0Z" />
		<path class="alfombra pavo" d="M0 440H1200V520H0Z" />
		<path class="abanicos" d={ABANICOS} />
		<path class="oro" d="M0 440H1200V444H0Z" />
		<!-- La puerta giratoria, con su abanico de cristal encima: por ahí entra el sol. -->
		<path class="cristal" d="M1016 148A84 84 0 0 1 1184 148ZM1010 160H1190V440H1010Z" />
		<path class="tirante" d={[36, 63, 90, 117, 144].map((g) => `M${1100 + enArco(g, 28)[0]} ${148 + enArco(g, 28)[1]}L${1100 + enArco(g, 84)[0]} ${148 + enArco(g, 84)[1]}`).join('') + 'M1072 148A28 28 0 0 1 1128 148'} />
		<path class="marco dorado" d="M1016 154V148A84 84 0 0 1 1184 148V154" />
		<path class="marmol hondo" d="M1004 438H1196Q1192 466 1100 466T1004 438Z" />
		<path class="ventanilla" d="M1012 444Q1100 470 1188 444" />
		<path class="madera clara" fill-rule="evenodd" d="M1096 176V440L1046 452V176ZM1088 188H1055V338H1088ZM1088 352H1055V412L1088 404ZM1104 176V436L1150 428V176ZM1112 188H1142V338H1112ZM1112 352H1142V400L1112 405Z" />
		<path class="oro" d="M1096 170H1104V442H1096ZM1055 340H1088V348H1055ZM1112 340H1142V348H1112Z" />
		<path class="madera" d="M1000 170H1015V446H1000ZM1185 170H1200V446H1185ZM1030 170H1035V450H1030ZM1165 170H1170V450H1165Z" />
		<path class="madera oscura" d="M994 156Q1100 140 1206 156V186Q1100 170 994 186Z" />
		<path class="filete" d="M994 156Q1100 140 1206 156M994 186Q1100 170 1206 186" />
		<!-- Las letras del hotel, en la pared, y las arañas. -->
		<text class="hotel gran" x="610" y="122">Gran Hotel</text>
		<text class="hotel" x="610" y="151">Continental</text>
		<g transform="translate(425 92)">{@render saco()}</g>
		<g transform="translate(795 92)">{@render saco()}</g>
		<!-- El ascensor: la cabina, encendida, detrás de su reja, y la aguja que dice por qué piso va. -->
		{@render farola(610, 330, 200)}
		<path class="madera oscura" d="M502 440V204H518V186H536V168H684V186H702V204H718V440Z" />
		<path class="filete" d="M508 440V210H524V192H542V174H678V192H696V210H712V440" />
		<path class="cabina" d="M546 238H674V440H546Z" />
		<path class="madera clara" d="M546 238H674V262H546ZM546 372H674V380H546Z" />
		<path class="ventana" d="M574 246H646V254H574Z" />
		<path class="cristal" d="M572 278H648V356H572Z" />
		<path class="madera oscura" d="M546 428H674V440H546Z" />
		<path class="filete" d={TIJERAS} />
		<path class="filete reja" d="{VARILLAS}M546 338H674" />
		<path class="marco laton" d="M546 238H674V442H546Z" />
		<g transform="translate(610 228)">
			<path class="oro" d="M-50 0A50 50 0 0 1 50 0V5H-50Z" />
			<path class="rotulo" d="M-45 0A45 45 0 0 1 45 0Z" />
			{#each PISOS as [piso, grados] (piso)}
				{@const [x, y] = enArco(grados, 35)}
				<text class="tinta chico" {x} y={y + 4}>{piso}</text>
			{/each}
			<path class="toldo" d="M-3 0 0-27 3 0Z" transform="rotate(12)" />
			<circle class="oro" r="5" cy="-1" />
		</g>
		<path class="oro" d="M689 322H703V356H689Z" />
		<path class="bombilla" d="M696 327 701 336H691Z" />
		<path class="hueco" d="M696 351 701 342H691Z" />
		<!-- La palmera, que está en todos los vestíbulos. -->
		<path class="palma" d="M466 414C464 360 446 326 420 318M466 414C462 350 452 302 428 282M466 414C466 350 464 300 462 272M466 414C470 350 480 304 500 286M466 414C470 362 484 334 508 326M466 414C458 380 440 362 414 362M466 414C474 382 488 366 512 366" />
		<path class="oro" d="M442 408H490L484 458H448Z" />
		<path class="madera oscura" d="M446 418H486V424H446ZM448 456H484V462H448Z" />
		<!-- La recepción: el casillero de las llaves, su letrero y el mostrador. -->
		<path class="madera clara" d="M40 206H360V330H40Z" />
		<path class="madera oscura" d={CASILLAS.map(([, x, y]) => `M${x + 1} ${y}h34v32h-34z`).join('')} />
		<path class="rotulo" d={conCosa('c', (x, y) => `M${x + 7} ${y + 32}l4-24 18 3-4 21z`)} />
		<path class="tirante fino" d={conCosa('l', (x, y) => `M${x + 18} ${y}v6`)} />
		<path class="chapa" fill-rule="evenodd" d={conCosa('l', (x, y) => `M${x + 18} ${y + 4}a5.500 5.500 0 0 1 1.500 10.800v5h4v2.500h-4v2h4v2.500h-4v2h-3V${y + 14.8}a5.500 5.500 0 0 1 1.500-10.800Zm0 3a2.500 2.500 0 0 0 0 5 2.500 2.500 0 0 0 0-5Z`)} />
		<path class="madera oscura" d="M118 174H282V206H118Z" />
		<path class="filete" d="M123 178H277V202H123Z" />
		<text class="menor" x="200" y="196">Recepción</text>
		{@render farola(78, 296, 110)}
		<path class="oro" d="M76 306H80V340H76ZM64 339H92V346H64Z" />
		<path class="bombilla" d="M64 284H92L104 314H52Z" />
		<path class="filete" d="M52 314H104M64 284H92" />
		<path class="madera" d="M0 358H418V470H0Z" />
		<path class="talla" d={serie(4).map((i) => `M${14 + i * 101} 378h87v70h-87z`).join('')} />
		<path class="madera oscura" d="M0 460H418V472H0Z" />
		<path class="madera clara" d="M0 346H430V358H0Z" />
		<path class="oro" d="M0 358H424V362H0Z" />
		<!-- Encima: el timbre, que es lo primero que busca quien llega, y el libro de huéspedes con su pluma. -->
		<path class="baquelita" d="M150 340H204V346H150Z" />
		<path class="oro" d="M155 340C155 317 199 317 199 340ZM175 314H179V325H175Z" />
		<path class="oro" d="M170 311H184V315H170Z" />
		<path class="reflejos" d="M161 336C162 330 166 327 171 326" />
		<path class="toldo" d="M248 341H340V346H248Z" />
		<path class="rotulo" d="M252 341C262 333 282 333 294 339 306 333 326 333 336 341Z" />
		<path class="filete" d="M318 334 342 312" />
		<!-- El equipaje que espera al mozo. -->
		<path class="coche" d="M34 432H158V500H34Z" />
		<path class="madera clara" d="M34 452H158V458H34ZM54 432H62V500H54ZM130 432H138V500H130Z" />
		<path class="oro" d="M34 432H46V442H34ZM146 432H158V442H146ZM34 490H46V500H34ZM146 490H158V500H146ZM88 448H104V464H88Z" />
		<path class="esmaltada" d="M52 392H142V432H52Z" />
		<path class="filete" d="M82 392V384H112V392" />
		<path class="rotulo" d="M62 402H84V416H62ZM108 422A9 9 0 1 1 126 422 9 9 0 0 1 108 422Z" />
		<path class="madera clara" d="M174 454H236A6 6 0 0 1 242 460V500H168V460A6 6 0 0 1 174 454Z" />
		<path class="madera oscura" d="M182 454H190V500H182ZM220 454H228V500H220Z" />
		<path class="filete" d="M193 453V446H217V453M168 474H242" />
		<!-- El guardarropa: cada cosa, con su resguardo, y los números, en ningún orden. -->
		<path class="madera clara" d="M734 200H992V356H734Z" />
		<path class="madera oscura" d="M744 210H982V356H744Z" />
		{@render farola(863, 250, 130)}
		<path class="hueco" d="M762 234V214H792V234ZM754 232H800V237H754ZM814 236C814 214 846 214 846 236ZM806 234H854V238H806Z" />
		<path class="gorra" d="M868 236C866 216 876 212 884 217 892 212 902 216 900 236ZM860 234H908V238H860Z" />
		<path class="filete" d="M762 230H792M868 231H900" />
		<path class="marfil" d="M920 214H968V238H920Z" />
		<path class="solapas" d="M929 219V238M938 219V238M947 219V238M956 219V238" />
		<path class="toldo" d="M917 211H971V219H917Z" />
		<path class="madera clara" d="M744 238H982V243H744Z" />
		<path class="oro" d="M744 249H982V253H744Z" />
		{#each [[776, 'negras', 110], [822, 'madera clara', 110], [868, 'toldo', 84], [913, 'gorra', 110], [957, 'coche', 72]] as const as [x, prenda, largo] (x)}
			<g transform="translate({x} 251)">{@render percha(prenda, largo)}</g>
		{/each}
		{#each [[822, 23], [868, 5], [913, 41], [957, 12]] as const as [x, numero] (x)}
			<path class="casillas" d="M{x} 264V286" />
			<path class="rotulo" d="M{x - 12} 289l6-8h12l6 8v19h-24z" />
			<text class="tinta chico" {x} y="303">{numero}</text>
		{/each}
		<path class="cordon fino" d="M768 266C768 274 772 276 776 282 780 276 784 274 784 266" />
		<circle class="chapa" cx="776" cy="302" r="20" />
		<circle class="tirante fino" cx="776" cy="302" r="16" />
		<text class="tinta" x="776" y="310">8</text>
		<path class="madera oscura" d="M776 168H950V200H776Z" />
		<path class="filete" d="M781 172H945V196H781Z" />
		<text class="menor" x="863" y="190">Guardarropa</text>
		<path class="madera" d="M734 360H992V440H734Z" />
		<path class="talla" d="M748 376h106v48h-106zM872 376h106v48h-106z" />
		<path class="madera clara" d="M724 348H1002V360H724Z" />
		<path class="oro" d="M728 360H998V363H728Z" />
		<ellipse class="esfera" cx="930" cy="345" rx="24" ry="4.500" />
		<path class="oro" d="M916 344V339H928V344ZM930 344V341H942V344Z" />
		<!-- De día, el sol que entra por la puerta. -->
		<path class="sol" d="M1024 200H1048L700 520H560ZM1056 196H1092L880 520H740ZM1112 196H1146L1040 520H920ZM1156 200H1176L1170 520H1090Z" />
	{:else if parada === 11}
		<!-- La sala de telégrafos de la central de Correos: el clasificador, los tubos neumáticos, la mesa del telégrafo y las sacas. -->
		<path class="estrellas" d="M318 22h0M394 34h0M452 14h0M537 28h0M640 18h0M702 38h0M765 12h0M838 30h0M893 16h0" />
		<path class="yeso" fill-rule="evenodd" d="M0 0H1200V136H0ZM250 0H950L918 52H282Z" />
		<path class="cristal" d="M250 0H950L918 52H282Z" />
		<path class="tirante" d={serie(11).map((i) => `M${317 + i * 56.6} 0L${340 + i * 52} 52`).join('') + 'M264 24H936'} />
		<path class="marco" d="M248-4 282 52H918L952-4" />
		<path class="hierro" d="M0 54H1200V64H0Z" />
		<path d="M0 136H1200V440H0Z" fill="url(#{id}-azulejos)" />
		<path class="telegrafo" d="M0 132H1200V142H0ZM0 424H1200V440H0Z" />
		<path class="tarima" d="M0 440H1200V520H0Z" />
		<path class="solapas" d={serie(25).map((i) => `M${600 + (i - 12) * 56} 440L${(600 + (i - 12) * 81).toFixed(0)} 520`).join('')} />
		<!-- Los tubos: el latón, su brillo, los anillos de cada unión y los hierros que los sujetan. -->
		<path class="hierro" d={[150, 330, 690, 830, 1010, 1150].map((x) => `M${x} 60h7v70h-7z`).join('')} />
		<path class="tubo" d={TUBOS} />
		<path class="tubo medio-tubo" d={TUBOS} />
		<path class="tubo brillo-de-tubo" d={TUBOS} transform="translate(-3 -3)" />
		<path class="oro" d={[[250, 120], [60, 120], [548, 74], [548, 97], [548, 120], [760, 74], [760, 97], [980, 74], [980, 97], [1104, 74], [1104, 97]].map(([x, y]) => `M${x} ${y! - 11}h9v22h-9z`).join('') + [404, 437, 470, 503].map((x) => `M${x - 11} 158h22v8h-22z`).join('')} />
		<path class="hierro" d="M390 176H517V183H390Z" />
		<!-- Dos tramos son de cristal, para ver pasar los cartuchos. -->
		<path class="vidrio" d="M636 111H746V129H636ZM461 190H479V246H461Z" />
		<g transform="translate(702 120)">{@render cartucho()}</g>
		<g transform="translate(470 215) rotate(90)">{@render cartucho()}</g>
		<path class="oro" d="M628 109H637V131H628ZM745 109H754V131H745ZM459 185H481V192H459ZM459 244H481V251H459Z" />
		<path class="reflejos" d="M642 115H740M465 195V241" />
		<!-- El clasificador: en cada casilla, lo que va a un sitio. -->
		<path class="madera clara" d="M16 178H356V346H16Z" />
		<path class="madera oscura" d="M10 172H362V181H10Z" />
		<path class="madera oscura" d={CLASIFICADOR.map(([, x, y]) => `M${x} ${y}h31v23h-31z`).join('')} />
		<path class="esfera" d={conCarta('f', (x, y) => `M${x + 8} ${y + 23}l3-20h17l-3 20z`)} />
		<path class="lona" d={conCarta('f', (x, y) => `M${x + 5} ${y + 23}l3-17h17l-3 17z`)} />
		<path class="rotulo" d={conCarta('cfa', (x, y) => `M${x + 3} ${y + 23}v-14h22v14z`)} />
		<path class="doblez" d={conCarta('cf', (x, y) => `M${x + 3} ${y + 9}l11 8 11-8`)} />
		<path class="de-avion" d={conCarta('a', (x, y) => `M${x + 4} ${y + 10}h20v12h-20z`)} />
		<path class="rotulo" d={CLASIFICADOR.map(([, x, y]) => `M${x + 9} ${y + 24}h13v4h-13z`).join('')} />
		<path class="madera" d="M10 356H362V440H10Z" />
		<path class="talla" d="M22 370h100v56H22zM136 370h100v56H136zM250 370h100v56H250z" />
		<path class="madera clara" d="M0 344H372V357H0Z" />
		<!-- Encima, los fajos atados y el matasellos con su tampón. -->
		<path class="rotulo" d="M42 330H92V344H42Z" />
		<path class="esfera" d="M46 319H94V331H46Z" />
		<path class="casillas" d="M42 334H92M42 339H92M46 323H94M46 327H94" />
		<path class="cordon fino" d="M68 319V344" />
		<path class="hierro" d="M276 335H322V344H276Z" />
		<path class="toldo" d="M280 332H318V336H280Z" />
		<path class="oro" d="M333 334H355V344H333ZM340 322H348V336H340Z" />
		<path class="baquelita" d="M336 304C336 296 352 296 352 304L349 323H339Z" />
		<!-- La estación de los tubos: las cuatro bocas con su número y la bandeja donde caen los cartuchos. -->
		<path class="oro" d={[404, 437, 470, 503].map((x) => `M${x - 9} 250h18l5 17h-28z`).join('')} />
		<path class="telegrafo" d="M382 266H526V330H382Z" />
		<path class="filete" d="M386 270H522V326H386Z" />
		{#each [404, 437, 470, 503] as x, i (x)}
			<circle class="oro" cx={x} cy="289" r="14" />
			<circle class={i === 1 ? 'hueco' : 'chapa'} cx={x} cy="289" r="10" />
			<path class={i === 1 ? 'oro' : 'madera oscura'} d={i === 1 ? `M${x - 11} 300h22l3 7h-28z` : `M${x - 5} 287.500h10v3h-10z`} />
			<path class="rotulo" d="M{x - 8} 309h16v14h-16z" />
			<text class="tinta chico" {x} y="320.500">{i + 1}</text>
		{/each}
		<path class="madera" d="M388 350H520V440H388Z" />
		<path class="talla" d="M398 364H449V428H398ZM459 364H510V428H459Z" />
		<g transform="translate(416 328) rotate(-7)">{@render cartucho()}</g>
		<g transform="translate(466 329) rotate(4)">{@render cartucho()}</g>
		<path class="chapa" d="M374 334H534L524 352H384Z" />
		<path class="oro" d="M372 332H536V337H372Z" />
		<!-- La mesa del telégrafo. -->
		<path class="madera oscura" d="M610 360H886V440H610Z" />
		<path class="hueco" d="M700 366H796V440H700Z" />
		<path class="talla" d="M620 370h70v28h-70zM620 404h70v28h-70zM806 370h70v28h-70zM806 404h70v28h-70z" />
		<path class="oro" d="M647 382h16v4h-16zM647 416h16v4h-16zM833 382h16v4h-16zM833 416h16v4h-16z" />
		<path class="madera clara" d="M600 351H896V362H600Z" />
		<path class="madera oscura" d="M612 170H738V202H612Z" />
		<path class="filete" d="M617 174H733V198H617Z" />
		<text class="menor" x="675" y="193">Telégrafos</text>
		<!-- El reloj de pared. -->
		<circle class="madera" cx="780" cy="190" r="36" />
		<circle class="oro" cx="780" cy="190" r="32" />
		<circle class="esfera" cx="780" cy="190" r="28" />
		<circle class="horas" cx="780" cy="190" r="23.600" pathLength="176" />
		<path class="tirante manecillas" d="M780 190 766 180M780 190 790 171" />
		<circle class="toldo" cx="780" cy="190" r="3.500" />
		<!-- Los auriculares, en su gancho. -->
		<path class="oro" d="M653 222H663V230H653Z" />
		<path class="brazo" d="M636 262C632 224 684 224 680 262" />
		<path class="baquelita" d="M627 256H641V284H627ZM675 256H689V284H675Z" />
		<path class="lustre" d="M631 262V276M685 262V276" />
		<path class="cable" d="M634 284C634 306 648 312 654 322" />
		<!-- El manipulador: se aprieta el botón, la palanca baja y cierra el circuito. -->
		<path class="madera" d="M626 342H716V351H626Z" />
		<path class="oro" d="M664 322H678V342H664ZM632 337H646V342H632ZM698 328H706V342H698Z" />
		<path class="chapa" d="M638 323 710 331V336L638 328Z" />
		<circle class="baquelita" cx="671" cy="329" r="4" />
		<path class="baquelita" d="M629 312H651V318H629ZM636 318H644V326H636Z" />
		<path class="cable" d="M714 346C722 346 726 340 738 344" />
		<!-- El receptor: la cinta sale de su carrete, pasa por la rueda que escribe y cae por el hueco de la mesa. -->
		<path class="oro" d="M785 262H795V300H785Z" />
		<circle class="cinta" cx="790" cy="262" r="30" />
		<circle class="casillas" cx="790" cy="262" r="30" />
		<circle class="casillas" cx="790" cy="262" r="24" />
		<circle class="casillas" cx="790" cy="262" r="18" />
		<circle class="madera" cx="790" cy="262" r="10" />
		<circle class="oro" cx="790" cy="262" r="4" />
		<path class="tira canto" d="M761 268C758 284 756 296 748 308" />
		<path class="tira" d="M761 268C758 284 756 296 748 308" />
		<path class="madera" d="M736 342H838V351H736Z" />
		<path class="oro" d="M758 296H828V342H758Z" />
		<path class="hueco" d="M766 303H806V335H766Z" />
		<circle class="chapa" cx="778" cy="322" r="9" />
		<circle class="chapa" cx="794" cy="313" r="7" />
		<circle class="madera oscura" cx="778" cy="322" r="2.500" />
		<circle class="madera oscura" cx="794" cy="313" r="2" />
		<path class="madera oscura" d="M815 312H820V328H815ZM811 308H824V313H811Z" />
		<circle class="toldo" cx="751" cy="312" r="8" />
		<path class="tira canto" d="M752 304C736 300 728 312 728 330V384C728 410 758 410 756 392 754 378 736 384 740 402 744 424 772 420 776 404" />
		<path class="tira" d="M752 304C736 300 728 312 728 330V384C728 410 758 410 756 392 754 378 736 384 740 402 744 424 772 420 776 404" />
		<path class="morse" stroke-dasharray={HERRUMBRE} d="M744 303C734 304 728 314 728 330V384C728 410 758 410 756 392 754 378 736 384 740 402 744 424 772 420 776 404" />
		<!-- La bandeja del cuarto tubo, con lo que acaba de llegar. -->
		<path class="oro" d="M855 300H873L878 316H850Z" />
		<g transform="translate(866 341) rotate(-5)">{@render cartucho()}</g>
		<path class="chapa" d="M842 341H890L886 351H846Z" />
		<!-- Los certificados: los paquetes, con su cordel y su lacre, y las sacas, cada una con su destino. -->
		<path class="madera oscura" d="M978 166H1126V198H978Z" />
		<path class="filete" d="M983 170H1121V194H983Z" />
		<text class="menor" x="1052" y="189">Certificados</text>
		<path class="corcho" d="M932 212H1002V262H932ZM1066 224H1114V262H1066Z" />
		<path class="estantes" d="M1008 232H1062V262H1008ZM1120 206H1176V262H1120Z" />
		<path class="cordel" d="M967 212V262M932 236H1002M1035 232V262M1090 224V262M1066 243H1114M1138 206V262M1120 228H1176" />
		<path class="toldo" d="M967 230a6 6 0 1 1-.1 0zM1138 222a6 6 0 1 1-.1 0zM1035 242a5 5 0 1 1-.1 0z" />
		<path class="rotulo" d="M978 218h18v12h-18zM1152 238h18v14h-18zM1096 248h14v9h-14z" />
		<path class="madera clara" d="M920 262H1190V272H920Z" />
		<path class="hierro" d="M922 272H929V446H922ZM1181 272H1188V446H1181ZM922 282H1188V288H922ZM922 420H1188V426H922Z" />
		{#each [['Norte', 928], ['Centro', 1016], ['Puerto', 1104]] as const as [destino, x] (destino)}
			<g transform="translate({x} 286)">{@render saca(destino)}</g>
		{/each}
		{#each [190, 566, 926] as x (x)}{@render industrial(x)}{/each}
		<!-- Una saca llena, en el suelo, esperando a que la repartan. -->
		<path class="lona" d="M52 404C40 440 34 480 44 502 60 512 140 512 154 502 164 478 156 438 144 404Z" />
		<path class="rotulo" d="M60 408 66 386 92 392 88 410ZM104 410 110 388 134 394 128 412Z" />
		<path class="esfera" d="M84 410V384H112V410Z" />
		<path class="doblez" d="M84 385 98 396 112 385" />
		<path class="lona" d="M48 404C70 416 126 416 148 404L150 416C126 428 70 428 46 416Z" />
		<path class="solapas" d="M46 417C70 429 126 429 150 417M62 430C56 456 56 480 62 500M136 430C142 456 142 480 136 500" />
		<text class="tinta menor" x="98" y="472">Correos</text>
		<!-- De día, el sol que cae del lucernario. -->
		<path class="rayo del-lucernario" d="M330 52H400L200 520H80ZM470 52H510L390 520H310ZM600 52H690L640 520H500Z" />
	{:else if parada === 12}
		<!-- El patio de las casas gremiales: la fragua de los herreros en medio, abierta, y las puertas de los demás oficios. -->
		<path class="estrellas" d="M40 14h0M118 30h0M196 10h0M286 24h0M352 8h0M842 12h0M930 28h0M1012 8h0M1090 24h0M1168 12h0" />
		<path class="vapor" d="M676-20C700-34 740-28 734-6 760-16 790 6 768 22 740 36 690 26 676-20Z" />
		<!-- Los dos lados del patio: la cal, que en algún sitio ha saltado y deja ver el ladrillo, el alero y las ventanas de arriba. -->
		<path fill="url(#{id}-cal)" d="M0 58H1200V440H0Z" />
		{#each ['M0 246 22 242 34 250 58 246 70 258 92 262 88 274 100 284 84 298 60 296 48 306 22 300 0 304Z', 'M1200 326 1184 322 1176 332 1164 336 1168 350 1160 360 1172 372 1186 370 1200 376Z'] as d (d)}
			<path class="ladrillo" {d} /><path fill="url(#{id}-hiladas)" {d} />
		{/each}
		<path class="zocalo" d="M0 404H1200V440H0Z" />
		<path class="sol del-patio" d="M1200 86V440H800V250L964 86Z" />
		<path class="madera oscura" d="M0 60H400V70H0ZM800 60H1200V70H800Z" />
		<path class="teja" d="M0 34H392V52H0ZM808 34H1200V52H808Z" />
		<path class="teja clara" d={serie(48).filter((i) => i < 16 || i > 31).map((i) => `M${i * 25} 50a12.500 13 0 0 0 25 0z`).join('')} />
		{#each [40, 284, 960] as x (x)}
			<path class="ladrillo" d="M{x - 7} 88H{x + 67}V96H{x - 7}ZM{x - 9} 152H{x + 69}V161H{x - 9}Z" />
			<path class="hueco" d="M{x} 96H{x + 60}V152H{x}Z" />
			<path class="filete" d="M{x + 30} 96V152M{x} 124H{x + 60}" />
			<path class="postigo" d="M{x - 22} 94H{x - 2}V154H{x - 22}ZM{x + 62} 94H{x + 82}V154H{x + 62}Z" />
			<path class="solapas" d={[x - 22, x + 62].map((p) => serie(6).map((i) => `M${p + 3} ${102 + i * 9}h14`).join('')).join('')} />
		{/each}
		<!-- Los tiestos, que esto también es un patio. -->
		{#each [[52, 152], [84, 152], [302, 152], [972, 152], [1004, 152]] as const as [x, y] (x)}
			<path class="palma" d="M{x} {y - 12}C{x - 4} {y - 22} {x - 12} {y - 22} {x - 14} {y - 16}M{x} {y - 12}C{x + 4} {y - 24} {x + 12} {y - 22} {x + 13} {y - 15}M{x} {y - 12}V{y - 26}" />
			<path class="toldo" d="M{x - 9} {y - 24}a5 5 0 1 1-.1 0zM{x + 8} {y - 26}a5 5 0 1 1-.1 0zM{x} {y - 33}a5 5 0 1 1-.1 0z" />
			<path class="tiesto" d="M{x - 11} {y - 12}H{x + 11}L{x + 8} {y + 3}H{x - 8}Z" />
		{/each}
		<!-- Las puertas, cada una con la insignia de su gremio encima. -->
		<g transform="translate(200 0)">
			{@render portal()}
			{@render insignia('azul')}
			<g transform="translate(0 208)">
				<path class="esfera" d="M-15-31-8-32 5 5-2 9ZM15-31 8-32-5 5 2 9Z" />
				<path class="aro" d="M-3 5-9 14M3 5 9 14M-13 14A7 8 0 1 1-13.100 14ZM13 14A7 8 0 1 1 12.900 14Z" />
				<circle class="oro" r="3.500" />
			</g>
		</g>
		<g transform="translate(908 0)">
			{@render portal()}
			{@render insignia('verde')}
			<g transform="translate(0 208)">
				<circle class="aro llave" cy="-19" r="10" />
				<path class="oro" d="M-4-9H4V34H-4ZM-8-6H8V0H-8ZM4 14H17V20H4ZM4 25H14V32H4Z" />
			</g>
		</g>
		<g transform="translate(1090 0)">
			{@render portal()}
			{@render insignia('granate')}
			<g transform="translate(0 206)">
				<circle class="oro" r="25" />
				<circle class="esfera" r="20.500" />
				<circle class="horas" r="16.500" pathLength="176" />
				<path class="tirante manecillas" d="M0 0-7-7M0 0 5-13" />
			</g>
		</g>
		<!-- La casa de los herreros: el hastial, la chimenea y su insignia. El arco está abierto, y dentro se ve la fragua. -->
		<path class="ladrillo" d="M650-20H704V60H650Z" />
		<path class="sillar" d="M644-20H710V-8H644Z" />
		<path fill="url(#{id}-ladrillo)" d="M400 122 600 6 800 122V440H400Z" />
		<path fill="url(#{id}-hiladas)" d="M400 122 600 6 800 122V440H400Z" />
		<path class="zocalo" d="M400 404H800V440H400Z" />
		<path class="teja" d="M600-12 378 118V138L600 8 822 138V118Z" />
		<path class="teja clara" d="M378 130 600 0 822 130V138L600 8 378 138Z" />
		<path class="sillar" d="M416 440V262A184 134 0 0 1 784 262V440Z" />
		<path class="llagas" d={[172, 156, 139, 122, 105, 75, 58, 41, 24, 8].map((g) => `M${(600 + 164 * Math.cos((g * Math.PI) / 180)).toFixed(0)} ${(262 - 112 * Math.sin((g * Math.PI) / 180)).toFixed(0)}L${(600 + 184 * Math.cos((g * Math.PI) / 180)).toFixed(0)} ${(262 - 134 * Math.sin((g * Math.PI) / 180)).toFixed(0)}`).join('') + 'M416 300H436M416 340H436M416 380H436M764 300H784M764 340H784M764 380H784'} />
		<path class="hogar" d="M436 440V262A164 112 0 0 1 764 262V440Z" />
		<path fill="url(#{id}-lumbre)" d="M436 440V262A164 112 0 0 1 764 262V440Z" />
		<g transform="translate(600 88)">
			<path class="oro" d="M-41-42H41V6C41 32 18 46 0 54-18 46-41 32-41 6Z" />
			<path class="esmaltada" d="M-35-36H35V5C35 27 15 40 0 47-15 40-35 27-35 5Z" />
			<path class="esfera" d="M-27-16H16C19-16 24-15 29-12 25-3 15 1 8 3V13L15 19V26H-15V19L-8 13V3C-14 2-21 0-23-6H-27Z" />
		</g>
		<!-- La campana de la chimenea, con su cincho. -->
		<path class="campana" d="M572 152H628L632 188C638 214 656 238 688 258H512C544 238 562 214 568 188Z" />
		<path class="lustre calido" d="M578 158 575 190C569 214 554 236 533 250" />
		<path class="oro" d="M506 256H694V270H506ZM566 184H634V191H566Z" />
		<path class="agujeros" d="M517 263H687" />
		<!-- De una barra, a un lado, las llaves en bruto; al otro, los moldes. -->
		<path class="tirante" d="M452 212H510M690 212H750" />
		{#each [[462, 0], [477, 9], [493, 2]] as const as [x, baja] (x)}
			<g transform="translate({x} {212 + baja})">
				<path class="tirante fino" d="M0-{baja}V4" />
				<circle class="aro" cy="10" r="6.500" />
				<path class="chapa" d="M-2.500 16H2.500V52H-2.500ZM2.500 38H10V51H2.500Z" />
			</g>
		{/each}
		{#each [[708, 0], [737, 6]] as const as [x, baja] (x)}
			<g transform="translate({x} {212 + baja})">
				<path class="tirante fino" d="M0-{baja}V6M-10 12 0 3 10 12" />
				<path class="molde" d="M-12.500 11H12.500V59H-12.500Z" />
				<path class="hueco" d="M0 17A5.500 5.500 0 0 1 2 27.600V53H-2V27.600A5.500 5.500 0 0 1 0 17ZM2 40H8V51H2Z" />
			</g>
		{/each}
		<!-- El hogar: la obra de ladrillo, el carbón encendido y el fuego. -->
		<path class="ladrillo" d="M500 356H700V440H500Z" />
		<path fill="url(#{id}-hiladas)" d="M500 356H700V440H500Z" />
		<path class="hueco" d="M566 440V404A34 26 0 0 1 634 404V440Z" />
		<path class="lenna" d="M572 440a9 9 0 0 1 18 0zM590 440a9 9 0 0 1 18 0zM609 440a9 9 0 0 1 18 0zM581 425a9 9 0 0 1 18 0zM600 425a9 9 0 0 1 18 0z" />
		<g class="fuego">
			<path class="llama" d="M540 346C524 322 540 306 546 290 554 300 560 302 562 310 566 288 580 282 584 258 600 272 606 286 606 298 614 288 622 284 624 270 640 286 640 304 644 312 650 306 652 302 652 296 664 312 668 330 658 346Z" />
			<path class="llama media" d="M556 346C546 328 558 320 562 312 570 320 574 322 576 324 580 306 590 300 592 284 604 298 606 312 610 322 616 314 620 310 622 302 634 316 638 332 642 346Z" />
			<path class="llama viva" d="M574 346C568 334 578 330 582 322 588 330 592 330 594 332 596 322 600 316 602 308 612 320 614 334 626 346Z" />
		</g>
		<path class="carbon" d="M528 350C532 338 544 342 550 334 560 340 566 332 576 334 586 326 598 334 606 330 618 328 622 336 632 334 642 332 648 340 656 340 666 340 670 346 672 350Z" />
		<path class="brasas" d="M541 346H662M556 340H650" />
		<path class="sillar" d="M490 346H532C534 352 540 354 548 354H652C660 354 666 352 668 346H710V362H490Z" />
		<!-- El fuelle, con su palo: sopla por la tobera, debajo del carbón. -->
		<path class="tirante grueso" d="M462 360V440M446 440H480" />
		<path class="cuero" d="M446 292C438 312 438 336 446 352L510 342V326Z" />
		<path class="solapas" d="M452 300C446 316 446 330 452 344M464 306C459 318 459 330 464 341M478 314C474 322 474 330 478 338" />
		<path class="madera clara" d="M438 284 516 322V330L436 294ZM438 360 516 346V338L436 350Z" />
		<path class="oro" d="M508 322H522V346H508ZM522 329H540V339H522Z" />
		<path class="tirante grueso" d="M444 288 452 246" />
		<path class="pavesas chispas" d="M566 246C560 232 572 222 566 206M598 250C608 238 594 226 602 200M636 248C628 232 640 226 634 212M520 300C510 290 514 282 506 274M684 306C694 296 688 286 698 278" />
		<!-- El suelo: las losas del patio y, encima, la luz del fuego. -->
		<path class="losa" d="M0 440H1200V520H0Z" />
		<path class="juntas del-patio" d={'M0 456H1200M0 480H1200' + serie(17).map((i) => i - 8).map((i) => `M${600 + i * 92} 440L${600 + i * 99} 456M${600 + (i + 0.5) * 99} 456L${600 + (i + 0.5) * 109} 480M${600 + i * 109} 480L${600 + i * 126} 520`).join('')} />
		<path class="sol del-patio" d="M800 440H1200L1010 520H700Z" />
		<ellipse cx="600" cy="470" rx="460" ry="60" fill="url(#{id}-charco)" />
		<!-- El carbón, la pala y la tina de templar. -->
		<path class="carbon" d="M296 452C300 432 316 436 322 420 332 424 338 408 350 412 360 402 370 416 380 414 388 420 392 434 402 436 410 442 412 448 414 452Z" />
		<path class="tirante" d="M352 416 384 336M376 333 393 339" />
		<path class="acero claro" d="M344 408 362 415 354 438C346 442 338 438 336 432Z" />
		<path class="madera" d="M826 392H890L884 462C870 468 846 468 832 462Z" />
		<path class="hueco" d="M826 392A32 8 0 0 1 890 392 32 8 0 0 1 826 392Z" />
		<path class="oro" d="M828 408C846 414 870 414 888 408V415C870 421 846 421 828 415ZM831 442C848 448 868 448 885 442V449C868 455 848 455 832 449Z" />
		<path class="tirante" d="M862 394 896 336M868 394 908 342" />
		<!-- El yunque, en su tronco, con el martillo encima. -->
		<path class="madera" d="M706 374H786L792 462C772 472 720 472 700 462Z" />
		<path class="madera clara" d="M706 374A40 8 0 0 1 786 374 40 8 0 0 1 706 374Z" />
		<path class="solapas" d="M720 384 716 464M738 386V468M758 386 760 468M774 384 780 462" />
		<path class="hierro" d="M704 392C724 399 768 399 788 392V401C768 408 724 408 703 401Z" />
		<path class="yunque" d="M690 314H770C784 314 798 317 810 324 798 336 782 341 768 342 760 344 758 348 758 356L774 367V375H718V367L734 356C734 348 730 344 722 342L690 336Z" />
		<path class="al-rojo" d="M690 336V314H770C784 314 798 317 810 324M734 356C734 348 730 344 722 342" />
		<g transform="translate(710 295.500) rotate(104)">
			<path class="madera clara" d="M-3.500-62H3.500V-4H-3.500Z" />
			<path class="acero claro" d="M-19-9H15L21-4V8H-19Z" />
			<path class="acero" d="M-19-9H-12V8H-19Z" />
		</g>
		<!-- De noche lo alumbra todo el fuego; de día, la sombra corta de los aleros. -->
		<rect class="resplandor" width="1200" height="520" fill="url(#{id}-lumbre)" />
		<path class="mediodia" d="M0 70H400V86H0ZM800 70H1200V86H800ZM400 125 600 8 800 125V142L600 25 400 142Z" />
	{:else if parada === 13}
		<!-- Detrás de la esfera del reloj de la plaza. Por el ventanal se ven el cielo y, abajo, unos tejados: nada más. -->
		<path class="estrellas" d="M982 108h0M1018 92h0M1040 140h0M976 182h0M1006 158h0M1046 214h0M990 246h0M1026 272h0" />
		<path class="lejos" d="M940 440V326H966L978 306 990 326H1002V300L1009 268 1016 300V326H1042V312H1080V440Z" />
		<path class="cerca" d="M940 440V362H972V350H988V362L1016 344 1044 362V354H1080V440Z" />
		<path class="luces" d="M970 336h5v7h-5zM1024 334h5v7h-5zM1048 322h5v7h-5zM1004 372h7v9h-7zM1022 372h7v9h-7z" />
		{@render farola(984, 356, 26)}
		{@render farola(1048, 366, 30)}
		<path class="bombilla" d="M981 352h6v8h-6zM1045 362h6v8h-6z" />
		<!-- El muro, con el hueco del ventanal. -->
		{#each [`url(#${id}-piedra)`, `url(#${id}-sillares)`] as fill (fill)}
			<path {fill} fill-rule="evenodd" d="M0 0H1200V440H0ZM965 392V118A45 45 0 0 1 1055 118V392Z" />
		{/each}
		<path class="cristal" d="M965 392V118A45 45 0 0 1 1055 118V392Z" />
		<path class="tirante" d="M995 77V392M1025 77V392M965 118H1055M965 173H1055M965 228H1055M965 283H1055M965 338H1055" />
		<path class="derrame" d="M958 394V118A52 52 0 0 1 1062 118V394" />
		<path class="sillar" d="M944 392H1076V406H944Z" />
		<circle cx="600" cy="250" r="470" fill="url(#{id}-claridad)" />
		<!-- La viga de la que cuelga lo que no se apoya en el suelo. -->
		<path class="hierro" d="M0 12H1200V18H0ZM0 30H1200V36H0ZM405-20H419V64H405ZM822 30H836V171H822Z" />
		<path class="tirante" d={serie(25).map((i) => `M${i * 50 - 25} 34 ${i * 50} 14 ${i * 50 + 25} 34`).join('')} />
		<!-- La esfera, por detrás: los números, del revés, y las agujas, al otro lado del cristal. Es una hora cualquiera. -->
		<circle class="hierro" cx="600" cy="250" r="184" />
		<circle class="aro-de-esfera" cx="600" cy="250" r="173" />
		<circle cx="600" cy="250" r="163" fill="url(#{id}-opal)" />
		<g transform="translate(600 250)">
			<circle class="minutos" r="152" pathLength="240" />
			{#each serie(12) as n (n)}
				<text class="cifra" transform="translate({alrededor(-120 - n * 30, 126)}) scale(-1 1)" y="11">{n + 1}</text>
			{/each}
			<path class="sombra-de-aguja" transform="rotate(-56)" d="M-4.500 22V-42C-14-50-13-62 0-86 13-62 14-50 4.500-42V22Z" />
			<path class="sombra-de-aguja" transform="rotate(48)" d="M-3.500 34V-70C-10-78-9-90 0-136 9-90 10-78 3.500-70V34Z" />
			<circle class="plomo" r="100" />
			<path class="plomo" d={serie(12).map((i) => `M${alrededor(i * 30 + 15, i % 2 ? 40 : 100)}L${alrededor(i * 30 + 15, 163)}`).join('')} />
			<circle class="plomo" r="40" />
			<!-- La rueda que mueve las agujas. -->
			<path class="hierro" fill-rule="evenodd" d={engranaje(16, 0, 0, 1.9)} />
			<circle class="llanta" r="20" />
			<circle class="oro" r="7" />
		</g>
		<!-- Las ruedas. A la izquierda, la grande y su piñón, que asoma por arriba; a la derecha, otras dos. -->
		<path class="hierro" d="M166 205 108 440H136L175 268 214 440H242L184 205ZM128 372H222V382H128Z" />
		<g transform="translate(175 205)">{@render rueda(44, 6, -31.5, 'laton-hondo')}</g>
		<g transform="translate(412 60)">{@render rueda(18, 5, 158.5, 'laton-claro', true)}</g>
		<path class="hierro" d="M853 330 822 440H844L862 366 880 440H902L871 330Z" />
		<g transform="translate(862 330)">{@render rueda(22, 5, -101.7, 'laton-hondo', true)}</g>
		<g transform="translate(829 171)">{@render rueda(14, 4, 91.200, 'laton-claro')}</g>
		<!-- La pesa, que es la que tira de todo, y el péndulo, que no la deja caer de golpe. -->
		<path class="maroma" d="M928 34V128" />
		<path class="hierro" d="M921 122H935V136H921Z" />
		<path class="pesa" d="M912 134H944V210H912Z" />
		<path class="aros-de-pesa" d="M912 146H944M912 198H944" />
		<g class="pendulo">
			<path class="varilla" d="M66-60V300" />
			<path class="oro" d="M54 270H78V278H54Z" />
			<circle class="lenteja" cx="66" cy="318" r="35" />
			<circle class="llanta" cx="66" cy="318" r="27" />
			<path class="brillo-de-lenteja" d="M46 306A24 24 0 0 1 62 295" />
		</g>
		<!-- El suelo de tablas, con el charco de luz. -->
		<path class="tablas" d="M0 440H1200V520H0Z" />
		<path class="juntas-de-tabla" d={'M0 458H1200M0 484H1200' + serie(9).map((i) => `M${i * 150 + 40} 440V458M${i * 170 - 30} 458V484M${i * 190 + 70} 484V520`).join('')} />
		<ellipse cx="600" cy="474" rx="470" ry="58" fill="url(#{id}-charco)" />
		<!-- La escalera de caracol. -->
		{#each CARACOL.filter((c) => c.detras) as { peldano, baranda } (peldano)}<path class="peldano lejano" d={peldano} /><path class="baranda lejana" d={baranda} />{/each}
		<path class="poste" d="M1139-20H1153V452H1139ZM1126 448H1166V456H1126Z" />
		{#each CARACOL.filter((c) => !c.detras) as { peldano, baranda } (peldano)}<path class="peldano" d={peldano} /><path class="baranda" d={baranda} />{/each}
		<!-- Dos palomas, que aquí viven mejor que nadie. -->
		{#each ['translate(742 462)', 'translate(796 470) scale(-1 1)'] as transform (transform)}
			<g {transform}>
				<path class="pata" d="M-2-6V1M4-6V1" />
				<path class="paloma" d="M-28-8C-18-12-12-22 0-24 4-26 5-32 9-35A6.500 6.500 0 0 1 20-31L25-28 19-27C19-18 14-6 0-5-10-4-18-6-28-8Z" />
				<path class="ala" d="M-24-9C-14-12-8-19 3-19 4-11-4-7-12-7Z" />
			</g>
		{/each}
		<rect width="1200" height="520" fill="url(#{id}-penumbra)" />
	{:else if parada === 14}
		<!-- El almacén: el techo de tablas, con sus vigas, y la claraboya. Por ella entran la luz de fuera y las goteras. -->
		<path class="cubierta" d="M0 0H1200V118H0Z" />
		<path class="rendija" d={serie(27).map((i) => (i - 13) * 88).map((x) => `M${600 + x} 0L${(600 + x * 0.546).toFixed(0)} 118`).join('')} />
		<path class="viga" d="M0 30H1200V42H0ZM0 74H1200V83H0ZM0 108H1200V118H0Z" />
		<path class="viga" d="M300 0H322L428 118H416ZM878 0H900L784 118H772Z" />
		<path fill="url(#{id}-cielo)" d="M424 12H776L715 98H485Z" />
		<path class="claro-de-luna" d="M424 12H776L715 98H485Z" />
		<path class="estrellas" d="M470 30h0M508 62h0M530 24h0M556 84h0M590 38h0M622 70h0M650 22h0M694 80h0M736 26h0" />
		<path class="luna-de-fuera" d="M676 32A15 15 0 1 0 690 56 17 17 0 0 1 676 32Z" />
		<path class="emplomado" d="M512 12 543 98M600 12V98M688 12 657 98M451 50H749" />
		<path class="marco-de-claraboya" d="M424 12H776L715 98H485Z" />
		<!-- La pared, de chapa ondulada, con sus chorretones de óxido. -->
		<path fill="url(#{id}-ceniza)" d="M0 118H1200V440H0Z" />
		<path fill="url(#{id}-ondas)" d="M0 118H1200V440H0Z" />
		<path class="oxido" d="M868 226H902V262C898 286 893 280 890 258 886 300 878 292 876 262 873 270 870 262 868 250ZM1078 118H1112V146C1106 170 1100 160 1096 142 1090 186 1080 170 1078 140ZM18 334H40V380C35 396 30 388 28 366 24 372 20 366 18 356Z" />
		<path class="viga" d="M316 118H334V440H316ZM866 118H884V440H866Z" />
		<!-- A la izquierda, el portón corredero, con el rótulo colgando de un solo clavo. -->
		<path class="hierro" d="M20 150H312V158H20Z" />
		<path class="tabla" d="M44 176H284V440H44Z" />
		<path class="rendija" d={serie(9).map((i) => `M${68 + i * 24} 176V440`).join('')} />
		<path class="tabla clara" d="M44 176H284V194H44ZM44 300H284V318H44ZM44 422H284V440H44ZM44 194H58V422H44ZM270 194H284V422H270ZM58 408 256 318H270V332L72 422H58Z" />
		<path class="hierro" d="M76 144H88V184H76ZM240 144H252V184H240ZM262 344H274V384H262Z" />
		<circle class="hierro" cx="82" cy="154" r="9" />
		<circle class="hierro" cx="246" cy="154" r="9" />
		<g transform="translate(102 214) rotate(11)">
			<path class="rotulo-viejo" d="M-12-12H148V26H-12Z" />
			<path class="clavos" d="M0-4h0M136-4h0M0 18h0M136 18h0" />
			<text class="almacen" x="68" y="15">Almacén</text>
		</g>
		<!-- A la derecha, la ventana, cegada con tablones. -->
		<path fill="url(#{id}-cielo)" d="M986 166H1130V300H986Z" />
		<path class="claro-de-luna" d="M986 166H1130V300H986Z" />
		<path class="estrellas" d="M1004 178h0M1118 214h0M1012 246h0M1098 288h0" />
		<path class="emplomado" d="M1034 166V300M1082 166V300M986 233H1130" />
		<path class="marco-de-ventana" d="M986 166H1130V300H986Z" />
		<path class="tabla" d="M970 196 1142 176 1144 200 972 220ZM972 232 1146 240 1145 263 971 255ZM974 284 1140 262 1143 285 977 307Z" />
		<path class="clavos" d="M980 209h0M1135 189h0M982 244h0M1136 252h0M984 295h0M1133 274h0" />
		<!-- De día, lo que entra por la claraboya. -->
		<path fill="url(#{id}-claraboya)" d="M485 98H715L850 500H350Z" />
		<!-- El suelo de cemento, con sus grietas. -->
		<path class="cemento" d="M0 440H1200V520H0Z" />
		<path class="grietas" d="M96 440 118 456 108 468 142 488 136 520M300 480 338 474 360 486 402 482M932 440 920 452 948 466 940 480M1064 508 1100 496 1128 502 1200 486" />
		<ellipse cx="600" cy="478" rx="360" ry="40" fill="url(#{id}-charco)" />
		<!-- Las marcas de tiza: la planta del Banco, por dónde se entra y dónde se pone cada cual. -->
		<path class="tiza" d="M886 458H1078L1112 508H876ZM946 458 942 482M942 492 940 508M942 482H1014M1014 458 1022 508M1022 482H1044M1074 482H1094" />
		<path class="tiza" d="M744 498C790 508 820 506 858 492M846 486 860 491 852 503" />
		<path class="tiza gorda" d="M970 464 988 476M988 464 968 476M700 486 722 500M724 486 698 500" />
		<path class="tiza" d="M322 462C322 456 350 456 350 462S322 468 322 462M306 494 330 484 354 494M330 484V508M300 508H312M348 508H360" />
		<!-- Los cajones de los rincones, el maniquí de ensayar a quitar carteras (si suena un cascabel, mal) y una polea con su saco. -->
		<g transform="translate(1040 462)">{@render cajon(128, 74, true)}</g>
		<g transform="translate(1062 388)">{@render cajon(92, 62, false)}</g>
		<g transform="translate(-26 470)">{@render cajon(104, 78, true)}</g>
		<g transform="translate(-14 392)">{@render cajon(70, 52, false)}</g>
		<path class="maroma" d="M352 60V232" />
		<path class="hierro" d="M345 38H359V58H345Z" />
		<circle class="hierro" cx="352" cy="62" r="13" />
		<circle class="oro" cx="352" cy="62" r="4" />
		<path class="arpillera" d="M346 230H358C357 238 362 242 370 248 384 258 388 300 378 316 372 324 332 324 326 316 316 300 320 258 334 248 342 242 347 238 346 230Z" />
		<path class="solapas" d="M344 236H360M338 254C332 270 332 290 336 306M366 254C372 268 373 286 370 302" />
		<g transform="translate(944 462)">
			<path class="hierro" d="M-3-140H3V-14L34-2V4L0-7-34 4V-2L-3-14Z" />
			<path class="arpillera" d="M-10-250H10V-236C26-232 42-226 42-208 42-186 28-180 27-164 26-148 36-138 34-116H-34C-36-138-26-148-27-164-28-180-42-186-42-208-42-226-26-232-10-236Z" />
			<path class="solapas" d="M0-236V-116M-27-164C-12-158 12-158 27-164" />
			<path class="tiza gorda" d="M12-206 24-194M24-206 12-194" />
			<path class="gorra" d="M-15-250C-15-268 15-268 15-250ZM-19-250H17L15-244H-24Z" />
			<circle class="oro" cy="-257" r="3.500" />
			<path class="cascabeles" d="M-24-206C-22-190-20-180-18-172M-22-138C-8-132 8-132 22-138" />
		</g>
		<!-- La luz del flexo y, en la pared, la sombra que da: del tamaño del Banco de verdad. -->
		<g class="del-flexo">
			<ellipse cx="560" cy="282" rx="480" ry="300" fill="url(#{id}-foco)" />
			<path class="sombra-del-banco" d="M4 120V114H11V108H18V58H12V48L58.800 30C61 20 69 13.500 79 13V3H92L89 7 92 10H81V13C91 13.500 99 20 101.200 30L148 48V58H142V108H149V114H156V120Z" transform="translate(276 136) scale(2.500)" />
			<path fill="url(#{id}-cono)" d="M737 146 296 178V440H440V372H742L783 206Z" />
		</g>
		<!-- La mesa: una puerta vieja sobre dos caballetes. Del borde cuelga el plano, cogido con cinta. -->
		<ellipse class="sombra-de-mesa" cx="640" cy="464" rx="250" ry="14" />
		<path class="tabla honda" d="M506 384H518L540 456H528ZM770 384H758L736 456H748ZM474 384H486L472 462H460ZM802 384H814L828 462H816Z" />
		<path class="tabla honda" d="M470 418H528V426H469ZM748 418H820L821 426H746Z" />
		<path class="tabla clara" d="M432 372H864V386H432Z" />
		<path class="tabla honda" d="M432 384H864V388H432Z" />
		<g transform="translate(560 374) rotate(-1.500)">
			<path class="cianotipo" d="M0 0H150V66C120 60 40 74 0 66Z" />
			<path class="blanco-de-plano" d="M14 48H64V18H14ZM30 18V48M30 34H64M84 16H136M84 26H128M84 36H136M84 46H112M22 56H56" />
			<path class="cinta" d="M-7-3H14L11 7H-10ZM138-3H158L155 7H135Z" />
		</g>
		<!-- La maqueta: el Banco Central, en cartón, madera y paciencia. Es la misma silueta que en el plano de la ciudad. -->
		<path class="tabla" d="M440 360H780V372H440Z" />
		<path class="cinta" d="M464 361.500H506V370.500H464Z" />
		<text class="escala" x="485" y="369.500">1:50</text>
		<g transform="translate(450 120) scale(2)">
			<path class="carton-claro" d="M4 120V114H156V120ZM11 114V108H149V114Z" />
			<path class="junta-de-carton" d="M4 114H156M11 108H149" />
			<path class="carton" d="M18 108V58H142V108Z" />
			<path class="junta-de-carton" d="M18 74H142M18 91H142M40 58V108M120 58V108M66 58V64M94 58V64" />
			<path class="recortado" d={[35, 118].flatMap((x) => [68, 88].map((y) => `M${x} ${y}h7v13h-7z`)).join('')} />
			<path class="cobre" d="M58 33A22 20 0 0 1 102 33Z" />
			<path class="gajos" d="M80 13V33M69 15.500C65 20 63 26 62.500 33M91 15.500C95 20 97 26 97.500 33" />
			<path class="carton-claro" d="M12 48L80 22L148 48Z" />
			<path class="carton-claro" d={[22, 46, 105, 129].map((x) => `M${x} 60h9v48h-9z`).join('')} />
			<path class="canto-de-carton" d={[22, 46, 105, 129].map((x) => `M${x} 64h3v41h-3zM${x} 60h9v4h-9zM${x} 105h9v3h-9z`).join('')} />
			<path class="cobre" d="M12 58V48H148V58Z" />
			<path class="sombra-de-cornisa" d="M18 58H142V61.500H18Z" />
			<circle class="cobre" cx="80" cy="86" r="23" />
			<circle class="acero-de-maqueta" cx="80" cy="86" r="18" />
			<path class="radios" d="M80 71V101M67 78.500L93 93.500M93 78.500L67 93.500" />
			<circle class="cobre" cx="80" cy="86" r="6" />
			<path class="purpurina" d="M12 48L80 22L148 48ZM57 86A23 23 0 0 1 103 86A23 23 0 0 1 57 86M80 13V3M80 4H92L89 7L92 10H80M16 53H144" />
			<path class="estrella-de-maqueta" d="M80 30L82.600 35.600L88.600 36.200L84 40.200L85.400 46L80 43L74.600 46L76 40.200L71.400 36.200L77.400 35.600Z" />
			<path class="tabla clara" d="M-2.400-6H-.3V8H-2.400ZM.3-6H2.400V8H.3Z" transform="translate(39 35) rotate(-14)" />
		</g>
		<!-- Dos lucecitas de probar, los guardias (a uno ya lo han tumbado), unos árboles de esponja y la regla. -->
		<g transform="translate(476 360)">{@render guardia()}</g>
		<g transform="translate(744 360)">{@render guardia()}</g>
		<g transform="translate(790 370) rotate(-90)">{@render guardia()}</g>
		<path class="baquelita" d="M437 353H461V372H437Z" />
		<circle class="piloto" cx="443.500" cy="350" r="4.500" />
		<circle class="piloto rojo" cx="454.500" cy="350" r="4.500" />
		<!-- El flexo, sujeto a la mesa: es la única luz de noche. -->
		<path class="peana-de-flexo" d="M800 372C800 360 814 356 828 356S856 360 856 372Z" />
		<path class="brazo" d="M828 356 858 262 802 148" />
		<path class="muelle" d="M836 330 855 272M852 250 822 188" />
		<circle class="oro" cx="858" cy="262" r="7" />
		<g transform="translate(800 146) rotate(143)">
			<ellipse class="bombilla-de-flexo" cx="49" rx="13" ry="21" />
			<path class="esmaltada" d="M-20-10C-22-6-22 6-20 10H-4C14 13 32 28 46 40 50 26 50-26 46-40 32-28 14-13-4-10Z" />
			<path class="brillo rojizo" d="M4 13C18 18 30 27 38 34" />
		</g>
		<!-- La gotera y su cubo. -->
		<ellipse class="mojado" cx="424" cy="497" rx="46" ry="8" />
		<path class="cinc" d="M400 456H448L441 496H407Z" />
		<path class="aros-de-cubo" d="M402.500 468H445.500M406 488H442" />
		<ellipse class="boca-de-cubo" cx="424" cy="456" rx="24" ry="5.500" />
		<ellipse class="agua" cx="424" cy="457.500" rx="19" ry="3.500" />
		<path class="asa" d="M401 456C392 474 412 482 424 482S456 474 447 456" />
		<path class="remojo" d="M400 108H452L444 118H412Z" />
		<path class="gota" d="M424 117C429 127 431 130 431 134A7 7 0 0 1 417 134C417 130 419 127 424 117Z" />
		<ellipse class="onda-de-agua" cx="424" cy="457.500" rx="11" ry="2" />
		<rect width="1200" height="520" fill="url(#{id}-rincones)" />
	{:else if parada === 15}
		<!-- La nave: el tejado en dientes de sierra, como el de las fábricas, la pared alicatada hasta media altura y los ventanales. -->
		<path class="estrellas" d="M96 14h0M178 8h0M352 18h0M428 6h0M568 16h0M664 10h0M802 14h0M906 8h0M1050 18h0M1146 8h0" />
		<path fill="url(#{id}-nave)" d="M0 440V-6L240 36V-6L480 36V-6L720 36V-6L960 36V-6L1200 36V440Z" />
		<path class="hastial" d={serie(5).map((i) => `M${i * 240 + 14} 36V4L${i * 240 + 190} 36Z`).join('')} />
		<path class="techumbre" d={serie(5).map((i) => `M${i * 240 - 5} 38V-16L${i * 240 + 242} 30V42L${i * 240 + 5} 0V38Z`).join('') + 'M0 34H1200V43H0Z'} />
		<path class="alicatado" d="M0 312H1200V440H0Z" />
		<path fill="url(#{id}-alicatado)" d="M0 312H1200V440H0Z" />
		<path class="cenefa" d="M0 300H1200V312H0Z" />
		{#each [330, 600, 870] as x (x)}<path class={{ parpadea: x === 870 }} fill="url(#{id}-caida)" d="M{x - 88} 124H{x + 88}L{x + 190} 450H{x - 190}Z" />{/each}
		{#each [410, 600, 790] as x (x)}
			<path fill="url(#{id}-cielo)" d="M{x - 70} 290V150Q{x} 118 {x + 70} 150V290Z" />
			<path class="claro-de-nave" d="M{x - 70} 290V150Q{x} 118 {x + 70} 150V290Z" />
			<path class="mastiles" d="M{x - 44} 290V206M{x - 58} 236H{x - 30}M{x - 44} 206 {x - 64} 290M{x + 22} 290V188M{x + 4} 222H{x + 40}M{x + 22} 188 {x + 52} 290" />
			<path class="estrellas" d="M{x - 52} 172h0M{x - 6} 160h0M{x + 48} 196h0M{x - 16} 214h0" />
			<path class="emplomado de-nave" d="M{x - 35} 290V140M{x} 290V134M{x + 35} 290V140M{x - 70} 185H{x + 70}M{x - 70} 220H{x + 70}M{x - 70} 255H{x + 70}" />
			<path class="marco-de-nave" d="M{x - 70} 290V150Q{x} 118 {x + 70} 150V290Z" />
		{/each}
		<path class="viga-de-nave" d="M308 43H322V440H308ZM498 43H512V440H498ZM688 43H702V440H688ZM878 43H892V440H878Z" />
		<!-- El portón, abierto al muelle: el agua, una barca y su palo. -->
		<path fill="url(#{id}-cielo)" d="M906 206H1070V440H906Z" />
		<path class="claro-de-nave" d="M906 206H1070V352H906Z" />
		<path class="estrellas" d="M924 226h0M950 254h0M1012 220h0M926 296h0M1056 300h0M1034 268h0" />
		<path class="luna-de-fuera" d="M1046 222A13 13 0 1 0 1058 243 15 15 0 0 1 1046 222Z" />
		<path class="bahia" d="M906 344H1070V426H906Z" />
		<path class="ola" d="M912 356H944M1012 354H1040M918 372H930M1046 370H1064" />
		<path class="reflejo" d="M1030 362H1062M1036 380H1058" />
		{@render farola(1000, 270, 62)}
		<path class="jarcia" d="M1000 236 946 378M1000 236 1066 372" />
		<path class="palo" d="M1000 212V378M976 262H1024" />
		<path class="toldo" d="M1000 212H1022L1016 219 1022 226H1000Z" />
		<circle class="bombilla" cx="1000" cy="270" r="6" />
		<path class="marfil" d="M1014 344H1046V380H1014Z" />
		<path class="hueco" d="M1020 351H1031V364H1020ZM1035 351H1042V364H1035Z" />
		<path class="minio" d="M930 376H1068V424H944Z" />
		<path class="marfil" d="M929 374H1068V383H932Z" />
		<path class="muelle-de-tablas" d="M906 420H1070V440H906Z" />
		<path class="solapas" d="M932 420 928 440M960 420 957 440M988 420V440M1016 420 1019 440M1044 420 1048 440" />
		<path class="viga-de-nave" d="M892 194H906V440H892ZM1070 194H1084V440H1070ZM892 194H1200V206H892Z" />
		<path class="esmaltada" d="M934 173H1042V201H934Z" />
		<path class="filete" d="M938 177H1038V197H938Z" />
		<text class="destino" x="988" y="192.500">Muelle</text>
		<!-- La hoja del portón, corrida, con el pez de la casa. -->
		<path class="hoja-de-porton" d="M1084 214H1208V440H1084Z" />
		<path class="solapas" d={serie(6).map((i) => `M${1104 + i * 20} 214V440`).join('')} />
		<path class="hierro" d="M1098 200H1108V222H1098ZM1180 200H1190V222H1180Z" />
		<path class="esfera" d={pez(1144, 244, 84)} />
		<circle class="hueco" cx="1116" cy="241" r="3" />
		<!-- El suelo de cemento, siempre mojado, con su sumidero. -->
		<path class="suelo-de-nave" d="M0 440H1200V520H0Z" />
		<path class="juntas-de-nave" d="M0 466H1200M0 498H1200M210 440 170 520M480 440 464 520M720 440 736 520M990 440 1030 520" />
		{#each [330, 600, 870] as x (x)}<ellipse class="mojado-de-luz" cx={x} cy="480" rx="190" ry="34" fill="url(#{id}-verdor)" />{/each}
		<path class="sol" d="M906 440H1070L900 520H640Z" />
		<!-- La caldera: el fuego abajo, el manómetro arriba y una válvula que nunca ha cerrado del todo. De ella sale el vapor de toda la casa. -->
		<path class="tuberia" d="M78 150V-10M140 372H880M142 236H168" />
		<path class="brillo-de-tuberia" d="M74 146V-10M140 369H880M142 233H166" />
		<path class="brida" d="M66 96H90V106H66ZM250 361H258V383H250ZM470 361H478V383H470ZM660 361H668V383H660ZM160 226H178V248H160Z" />
		<path class="caldera" d="M6 200C6 164 38 148 78 148S150 164 150 200V430H6Z" />
		<path class="caldera clara" d="M20 196C22 176 36 164 52 160V430H20Z" />
		<path class="cinchos" d="M6 208H150M6 300H150M6 424H150" />
		<path class="remaches" d="M15 218H148M15 290H148M15 310H148M15 414H148" />
		<path class="inox oscuro" d="M0 430H156V446H0Z" />
		<circle class="oro" cx="94" cy="252" r="24" />
		<circle class="esfera" cx="94" cy="252" r="19" />
		<circle class="horas" cx="94" cy="252" r="15" pathLength="176" />
		<path class="tirante manecillas" d="M94 252 105 241" />
		{@render farola(80, 362, 92)}
		<path class="hierro" d="M40 328H120V398H40Z" />
		<path class="fogon" d="M48 336H112V390H48Z" />
		<path class="tirante" d="M60.800 336V390M73.600 336V390M86.400 336V390M99.200 336V390" />
		<path class="tirante fino" d="M169 226V214" />
		<circle class="volante" cx="169" cy="206" r="9" />
		<!-- La cinta de arriba trae las latas vacías; de ella cuelgan los fluorescentes. -->
		<path class="tirante fino" d={serie(8).map((i) => `M${258 + i * 132} 42V88`).join('')} />
		<g class="indexa del-techo">
			<path class="hojalata" d={enCinta(268, 56, 18, (x) => costado(x, 85, 15, 0, 28))} />
			<path class="tapa-de-lata" d={enCinta(268, 56, 18, (x) => tapa(x, 57, 15))} />
		</g>
		<path class="inox clara" d="M212 84H1210V90H212Z" />
		<path class="inox" d="M212 90H1210V101H212Z" />
		<path class="rodillos" d="M240 95.500H1210" />
		{#each [330, 600, 870] as x (x)}
			<path class="tirante fino" d="M{x - 66} 101V112M{x + 66} 101V112" />
			<path class="reflector" d="M{x - 84} 111H{x + 84}L{x + 96} 122H{x - 96}Z" />
			<path class="tubo-de-luz" d="M{x - 88} 124H{x + 88}" />
			<g class={{ parpadea: x === 870 }}>
				<path class="tubo-de-luz encendido" d="M{x - 88} 124H{x + 88}" />
				<ellipse cx={x} cy="126" rx="220" ry="120" fill="url(#{id}-verdor)" />
			</g>
		{/each}
		<!-- La cinta transportadora. Las latas caen por la bajante, la máquina les pone la etiqueta y, al final, un cajón las recoge. -->
		<path class="tirante grueso" d="M262 338V446M430 338V446M590 338V446M750 338V446M262 420H430M590 420H750" />
		<path class="goma" d="M212 308H872A16 16 0 0 1 872 340H212A16 16 0 0 1 212 308Z" />
		<path class="goma clara" d="M206 309H878L872 318H212Z" />
		<g clip-path="url(#{id}-sin-vestir)">
			<g class="indexa">
				<path class="hojalata" d={enCinta(212, 66, 3, (x) => costado(x, 313, 22, 0, 42))} />
				<path class="tapa-de-lata" d={enCinta(212, 66, 3, (x) => tapa(x, 271, 22))} />
				<path class="cantos-de-lata" d={enCinta(212, 66, 3, (x) => `M${x - 22} 283q22 10 44 0M${x - 22} 303q22 10 44 0`)} />
			</g>
		</g>
		<g clip-path="url(#{id}-vestidas)">
			<g class="indexa por-colores">
				<path class="hojalata" d={enCinta(146, 66, 12, (x) => costado(x, 313, 22, 0, 42))} />
				<path class="tapa-de-lata" d={enCinta(146, 66, 12, (x) => tapa(x, 271, 22))} />
				{#each ['atun', 'sardina', 'bonito'] as de, i (de)}
					<path class={['etiqueta', de]} d={enCinta(146 + i * 66, 198, 4, (x) => costado(x, 313, 22, 6, 34))} />
				{/each}
				<path class="esfera" d={enCinta(146, 66, 12, (x) => pez(x, 298, 27))} />
			</g>
		</g>
		<path class="inox" d="M212 322H872V333H212Z" />
		<path class="rodillos" d="M226 327.500H866" />
		<!-- La bajante, que baja del techo, con su mirilla. -->
		<path class="inox" d="M190 40H234V104L230 112V256H194V112L190 104Z" />
		<path class="inox clara" d="M190 40H198V104L200 112V256H194V112L190 104Z" />
		<path class="hueco" d="M206 134H222V226H206Z" />
		<path class="hojalata" d={enCinta(0, 1, 3, (i) => costado(214, 164 + i * 30, 8, 0, 20))} />
		<path class="inox oscuro" d="M186 112H238V120H186ZM188 250H236V260H188Z" />
		<path class="inox" d="M184 260H240V318H184Z" />
		<path class="goma" d="M232 266H240V318H232Z" />
		<!-- La etiquetadora: el rollo de etiquetas, la boca de goma y el piloto. -->
		<circle class="esfera" cx="344" cy="212" r="30" />
		<circle class="vueltas-de-papel" cx="344" cy="212" r="21" />
		<circle class="oro" cx="344" cy="212" r="8" />
		<path class="esfera" d="M368 208H374V254H362Z" />
		<path class="inox oscuro" d="M338 212H350V250H338Z" />
		<path class="inox" d="M306 250C306 243 311 240 318 240H370C377 240 382 243 382 250V322H306Z" />
		<path class="inox clara" d="M306 250C306 243 311 240 318 240H370C377 240 382 243 382 250V256H306Z" />
		<path class="goma" d="M306 262H314V318H306ZM374 262H382V318H374Z" />
		<path class="esmaltada" d="M320 266H368V298H320Z" />
		<path class="esfera" d={pez(344, 282, 34)} />
		<circle class="piloto" cx="328" cy="310" r="4.500" />
		<circle class="piloto rojo" cx="342" cy="310" r="4.500" />
		<!-- El final de la cinta y el cajón que recoge. -->
		<path class="inox" d="M848 250H896V346H848Z" />
		<path class="inox clara" d="M848 250H896V258H848Z" />
		<path class="goma" d="M848 264H856V318H848Z" />
		<path class="inox oscuro" d="M860 346H896L934 392H884Z" />
		<g transform="translate(864 474)">{@render cajon(104, 70, true)}</g>
		<!-- Las pilas de cajas, listas para embarcar. -->
		<g transform="translate(1088 478)">{@render cajon(124, 78, true)}</g>
		<g transform="translate(1100 400)">{@render cajon(108, 66, false)}</g>
		<g transform="translate(1112 334)">{@render cajon(84, 56, true)}</g>
		<g transform="translate(-34 496)">{@render cajon(112, 62, false)}</g>
		<!-- El vapor de la válvula. -->
		<g class="escape">
			<path d="M172 204C164 190 176 176 188 180 192 166 214 166 216 182 230 184 230 202 216 204 208 214 182 216 172 204Z" />
			<path d="M190 168C180 152 194 134 210 140 216 122 244 124 244 142 262 144 262 166 244 168 232 180 202 182 190 168Z" />
			<path d="M212 122C202 104 218 86 236 92 244 72 276 76 276 96 296 98 296 122 276 124 262 136 226 138 212 122Z" />
		</g>
		<!-- Un gato, que lleva toda la noche mirando pasar latas. -->
		<g transform="translate(676 474)">
			<path class="gato" d="M-16 0C-24-16-18-34-8-44-14-52-14-62-10-68L-10-80-2-73H8L16-80 16-66C20-58 16-50 10-46 18-32 20-16 18 0ZM-14-4C-30-2-40-10-38-22-37-28-30-28-30-22-30-14-22-12-14-12Z" />
			<path class="ojos-de-gato" d="M-3-63h0M9-63h0" />
		</g>
		<rect width="1200" height="520" fill="url(#{id}-rincones)" />
	{:else if sala === 'camara'}
		<!-- Dentro de la cámara del Banco: una habitación redonda de acero, y en ella, un taller. Ni una moneda. -->
		<path fill="url(#{id}-muro)" d="M0 0H1200V520H0Z" />
		<path class="juntas-de-chapa" d={[80, 250, 430, 575].map((x) => `M${600 - x} 0V500M${600 + x} 0V500`).join('')} />
		{#each [70, -50] as alto (alto)}
			<path class="cincho" d={comba(alto)} />
			<path class="remaches-de-chapa" d={comba(alto + 11) + comba(alto - 11)} />
		{/each}
		<path class="techo-de-acero" d="M0 0H1200V13Q600 146 0 13Z" />
		<path class="cincho" d={comba(190)} />
		<ellipse class="aro-de-puerta" cx="600" cy="32" rx="92" ry="19" />
		<path class="rendijas-del-aire" d="M532 24H668M518 32H682M532 40H668" />
		<path class="suelo-de-acero" d="M0 493Q600 377 1200 493V520H0Z" />
		<path class="juntas-de-chapa" d="M190 520 330 450M430 520 474 438M770 520 726 438M1010 520 870 450M0 516Q600 430 1200 516" />
		<!-- La puerta, abierta. Fuera se ve el vestíbulo: de noche, con su luz de emergencia; de día, con toda la que entra aquí. -->
		<path fill="url(#{id}-entra)" d="M1010 96 600 190V520H1130L1052 434Z" />
		<ellipse class="aro-de-puerta" cx="1048" cy="262" rx="110" ry="196" />
		<ellipse class="remaches-de-chapa" cx="1050" cy="262" rx="99" ry="184" />
		<g class="banco" clip-path="url(#{id}-boca)">
			<path class="marmol" d="M960 80H1144V440H960Z" />
			<path class="suelo-de-marmol" d="M960 390H1144V440H960Z" />
			<path class="moqueta" d="M1034 390H1060L1076 440H1024Z" />
			<g transform="translate(846 84) scale(.7)">{@render cajeros(['Cobros', 'Pagos'])}</g>
			<g transform="translate(1108 44) scale(.8)">{@render columna(0)}</g>
			{@render emergencia(1014, 158)}
		</g>
		<g transform="translate(1204 268) scale(.27 .7)">{@render puertaRedonda()}</g>
		<!-- A la izquierda, la balda de los candados, las llaves en bruto y el mueble de los cajones. -->
		<path class="tabla clara" d="M80 256H346V266H80Z" />
		<path class="tabla honda" d="M98 266H108V284H98ZM318 266H328V284H318Z" />
		<path class="arco-de-candado" d={arcoDeCandado(98, 256) + arcoDeCandado(212, 256)} />
		<path class="oro" d={candado(98, 256) + candado(212, 256)} />
		<path class="arco-de-candado" d="{arcoDeCandado(155, 256)}M290 230v-19a9 9 0 0 1 18 0v4" />
		<path class="acero claro" d={candado(155, 256) + candado(282, 256)} />
		<path class="hueco" d={[115, 172, 229, 299].map((x) => `M${x - 2} 245a4 4 0 1 1 4 0l1.500 7h-7z`).join('')} />
		<path class="filete grueso" d={serie(6).map((i) => `M${128 + i * 33} 272V278M${128 + i * 33} 278a7 7 0 1 1-.1 0M${128 + i * 33} 292V${316 + (i % 3) * 6}m0-4h6m-6-8h${4 + (i % 2) * 3}`).join('')} />
		<path class="tabla" d="M80 354H346V466H80Z" />
		<path class="tabla clara" d="M72 344H354V356H72Z" />
		<path class="talla" d={serie(6).map((i) => `M${90 + (i % 3) * 84} ${364 + Math.floor(i / 3) * 48}h78v40h-78z`).join('')} />
		<path class="tornillos dorados" d={serie(6).map((i) => `M${129 + (i % 3) * 84} ${384 + Math.floor(i / 3) * 48}h0`).join('')} />
		<path class="marfil" d="M104 344 90 300 101 297 118 344ZM122 344 126 292H139L137 344ZM142 344 158 304 169 308 156 344Z" />
		<path class="madera oscura" d="M98 324H164L159 344H103Z" />
		<g transform="translate(236 344)">{@render cajon(86, 46, false)}</g>
		<!-- El tablero de las herramientas y los planos: siempre la misma cerradura, cada vez de una manera. -->
		<path class="tabla" d="M396 122H584V236H396Z" />
		<path class="contorno-de-tablero" d="M396 122H584V236H396Z" />
		<path class="tabla clara" d="M423 158H432V220H423ZM454 138H482V160H468L464 168H454ZM546 146A6 6 0 0 1 558 146V170H546Z" />
		<path class="toldo" d="M568 146A6 6 0 0 1 580 146V170H568Z" />
		<path class="filo" d="M410 138H440C446 140 447 146 448 152L440 156H410ZM454 168H482L476 226H462ZM550 170H554V212H550ZM572 170H576V204L574 212 572 204ZM502 158 508 138H514L516 158ZM530 158 524 138H518L516 158Z" />
		<path class="mangos" d="M505 160C512 176 500 196 502 220M527 160C520 176 532 196 530 220" />
		<circle class="oro" cx="516" cy="162" r="5" />
		<g transform="translate(618 128) rotate(-1.500)">
			<path class="cianotipo" d="M0 0H176V100H0Z" />
			<path class="blanco-de-plano" d="M14 12H96V86H14ZM55 49m-26 0a26 26 0 1 0 52 0a26 26 0 1 0-52 0M55 49m-9 0a9 9 0 1 0 18 0a9 9 0 1 0-18 0M55 5V94M8 49H102M110 18H162M110 30H150M110 42H158M110 62h16v22h-16zM134 62h28v22h-28z" />
			<path class="cinta" d="M-8 5 8-7 14-1-2 11ZM168-7 184 5 178 11 162-1Z" />
		</g>
		<g transform="translate(806 150) rotate(3)">
			<path class="rotulo" d="M0 0H92V118H0Z" />
			<path class="titular" d="M12 14H60M12 100H80M12 90H52" />
			<path class="tirante fino" d="M46 52m-24 0a24 24 0 1 0 48 0a24 24 0 1 0-48 0M46 52m-7 0a7 7 0 1 0 14 0a7 7 0 1 0-14 0M46 45V28M53 52H70M39 52H22M46 59V76" />
			<path class="clavos" d="M46 5h0" />
		</g>
		<!-- La mesa de trabajo, con lo que se guarda debajo. -->
		<ellipse class="sombra-de-mesa" cx="612" cy="474" rx="262" ry="13" />
		<path class="tabla honda" d="M410 388H434V474H410ZM790 388H814V474H790ZM434 440H790V450H434Z" />
		<g transform="translate(456 440)">{@render cajon(104, 38, true)}</g>
		<path class="hojalata" d="M690 406H724V440H690ZM732 414H758V440H732Z" />
		<path class="toldo" d="M690 416H724V430H690Z" />
		<path class="tabla" d="M400 372H824V392H400Z" />
		<path class="talla" d="M560 376H664V389H560Z" />
		<path class="tabla clara" d="M388 356H836V372H388Z" />
		<g class="del-flexo">
			<ellipse cx="596" cy="300" rx="330" ry="210" fill="url(#{id}-lumbre)" />
			<g transform="translate(446 356) scale(1.150)">{@render flexo()}</g>
		</g>
		<!-- El libro grande, abierto por la última página, que está a medias. -->
		<path class="madera oscura" d="M546 356 560 338H652L666 356Z" />
		<path class="cuero" d="M514 268H606 698V352H606 514Z" />
		<path class="cantos-de-libro" d="M520 346Q564 336 606 350 648 336 692 346M520 342Q564 332 606 346 648 332 692 342" />
		<path class="esfera" d="M606 278C582 260 548 260 520 266V338C548 332 582 332 606 346 630 332 664 332 692 338V266C664 260 630 260 606 278Z" />
		<path class="titular" d={[284, 294, 304, 314].map((y) => `M534 ${y - 4}Q566 ${y - 9} 592 ${y + 3}`).join('') + 'M620 287Q646 275 678 280M620 297Q646 285 662 288'} />
		<path class="tirante fino" d="M606 278V346" />
		<path class="cordon fino" d="M606 280C612 310 604 336 612 366L606 374" />
		<!-- La cerradura, a medio hacer: le falta la tapa, y se ve por dentro. -->
		<g transform="translate(712 246)">
			<path class="filo" d="M96 20H114V36H96ZM96 66H114V82H96Z" />
			<path class="acero claro" d="M0 8A8 8 0 0 1 8 0H92A8 8 0 0 1 100 8V110H0Z" />
			<path class="hueco" d="M8 8H92V102H8Z" />
			<path class="muelle" d="M54 20H88" />
			<path class="laton-hondo" fill-rule="evenodd" d={engranaje(13, 5, 0, 2.1)} transform="translate(36 42)" />
			<path class="oro" fill-rule="evenodd" d={engranaje(10, 4, 12, 2.1)} transform="translate(70 76)" />
			<circle class="hierro" cx="36" cy="42" r="4" /><circle class="hierro" cx="70" cy="76" r="4" />
			<path class="chapa" d="M8 78H42V102H8Z" />
			<path class="hueco" d="M22.500 90A4.500 4.500 0 1 1 27.500 90L29 98H21Z" />
			<path class="tornillos dorados" d="M6 5h0M94 5h0" />
		</g>
		<path class="clavos" d="M694 353h0M702 353h0" />
		<rect width="1200" height="520" fill="url(#{id}-rincones)" />
	{:else if sala === 'epilogo'}
		<!-- La nueva cámara de la ciudad: la puerta recién puesta, delante de un ventanal por el que amanece. De noche falta un minuto. -->
		<path fill="url(#{id}-alba)" d="M0 0H1200V520H0Z" />
		<path class="estrellas" d="M300 96h0M392 60h0M476 104h0M560 44h0M662 72h0M764 58h0M880 108h0M958 92h0" />
		<ellipse cx="780" cy="300" rx="560" ry="290" fill="url(#{id}-lumbre)" />
		<circle class="sol-naciente" cx="782" cy="208" r="29" />
		<path class="nubes" d="M236 176H352M262 188H318M826 150H936M858 162H902M440 150H498" />
		<g class="ciudad">
			{@render tejados()}
			<path class="medio" d="M80 440V356H150V330H196V356H262L300 322 338 356H452V440ZM748 440V350H806V324H852V350H930L968 316 1006 350H1050V330H1120V440Z" />
			<path class="luces" d="M160 342h8v12h-8zM178 342h8v12h-8zM292 340h8v12h-8zM308 340h8v12h-8zM196 322h7v10h-7zM232 326h7v10h-7zM822 336h8v12h-8zM960 334h8v12h-8zM976 334h8v12h-8zM880 258h7v10h-7zM888 282h7v10h-7zM1068 342h8v12h-8z" />
		</g>
		<path class="emplomado del-alba" d="M210 0V400M330 0V400M450 0V400M750 0V400M870 0V400M990 0V400M96 170H1104M96 282H1104" />
		<path fill="url(#{id}-muro)" fill-rule="evenodd" d="M0 0H1200V440H0ZM96 396V250A504 236 0 0 1 1104 250V396Z" />
		<path class="marco-del-alba" d="M96 396V250A504 236 0 0 1 1104 250V396Z" />
		<path class="marmol pulido" d="M74 392H1126V406H74ZM0 430H1200V440H0Z" />
		<path class="marmol hondo" d={serie(15).filter((i) => i < 5 || i > 9).map((i) => `M${i * 80 + 10} 412h60v12h-60z`).join('')} />
		<path class="suelo-de-marmol" d="M0 440H1200V520H0Z" />
		<path class="losas" d={LOSAS} />
		<path class="sol-en-el-suelo" d="M770 440H880L800 520H640ZM900 440H1010L960 520H830ZM330 440H430L330 520H190Z" />
		{@render columna(140)}
		{@render columna(1060)}
		<!-- El frontispicio y la puerta. -->
		<path class="marmol pulido" d="M440 440V276A160 160 0 0 1 760 276V440Z" />
		<path class="marmol hondo" d="M456 440V276A144 144 0 0 1 744 276V440Z" />
		<g transform="translate(600 276) scale(.470)">{@render puertaRedonda(true)}</g>
		<path class="destello" d="M516 176 519.500 190.500 534 194 519.500 197.500 516 212 512.500 197.500 498 194 512.500 190.500Z" />
		<path class="destello tardio" d="M654 322 656.500 332.500 667 335 656.500 337.500 654 348 651.500 337.500 641 335 651.500 332.500Z" />
		<path class="marmol pulido" d="M420 424H780V440H420ZM406 438H794V452H406Z" />
		<!-- Lo que aún no ha recogido quien la ha puesto: la escalera y la caja de herramientas. -->
		<path class="escalera" d="M884 474 912 300M960 474 928 300M890 438H954M896 402H948M902 366H942M907 332H935" />
		<path class="asa-de-caja" d="M812 446V428H856V446" />
		<path class="toldo" d="M792 444H876V482H792Z" />
		<path class="oro" d="M826 440H842V454H826Z" />
		<path class="filete" d="M792 456H876" />
	{:else}
		<!-- El vestíbulo del Banco Central: mármol, ventanillas de latón y, al fondo, la puerta de la cámara. Encima, el lucernario. -->
		<path class="marmol hondo" d="M0 0H1200V100H0Z" />
		<path class="cupula" d="M404 0H796L732 84H468Z" />
		<path class="estrellas" d="M470 20h0M528 52h0M560 18h0M624 60h0M652 24h0M704 48h0M742 16h0" />
		<path class="nervios" d="M404 0 468 84H732L796 0M502 0 534 84M600 0V84M698 0 666 84M434 40H766" />
		<path fill="url(#{id}-muro)" d="M0 26H394V84H806V26H1200V440H0Z" />
		<path class="marmol pulido" d="M0 26H396V40H0ZM804 26H1200V40H804ZM394 82H806V92H394Z" />
		<path class="marmol hondo" d={serie(36).map((i) => `M${(i < 18 ? 4 : 484) + i * 20} 40h10v8h-10z`).join('') + 'M24 66H330V146H24ZM870 66H1176V146H870Z'} />
		<path class="marmol" d="M32 74H322V138H32ZM878 74H1168V138H878Z" />
		{@render cajeros(['Cobros', 'Pagos'])}
		<!-- Al espejo, menos los letreros. -->
		<g transform="translate(864)">{@render cajeros(['Cambio', 'Ahorro'])}</g>
		<path class="suelo-de-marmol" d="M0 440H1200V520H0Z" />
		<path class="losas" d={LOSAS} />
		<path class="rayo" d="M480 92H574L470 520H300ZM620 92H700L900 520H760Z" />
		<!-- El nicho y la puerta. -->
		{@render farola(600, 276, 270)}
		<path class="marmol pulido" d="M432 440V276A168 168 0 0 1 768 276V440Z" />
		<path class="estrias" d={serie(9).map((i) => `M${600 + Number(alrededor(180 + i * 22.5, 152).split(' ')[0])} ${276 + Number(alrededor(180 + i * 22.5, 152).split(' ')[1])}L${600 + Number(alrededor(180 + i * 22.5, 168).split(' ')[0])} ${276 + Number(alrededor(180 + i * 22.5, 168).split(' ')[1])}`).join('') + 'M432 330H448M432 384H448M752 330H768M752 384H768'} />
		<path class="marmol hondo" d="M448 440V276A152 152 0 0 1 752 276V440Z" />
		<g transform="translate(600 276) scale(.490)">{@render puertaRedonda()}</g>
		<path class="cerca" d="M508 88H692V114H508Z" />
		<path class="filete" d="M512 92H688V110H512Z" />
		<text class="letra" x="600" y="107">Banco Central</text>
		<path class="marmol pulido" d="M446 424H754V438H446ZM430 436H770V450H430Z" />
		<path class="moqueta" d="M556 424H644L648 438 668 520H532L552 438Z" />
		<path class="filete" d="M561 424 557 438 538 520M639 424 643 438 662 520" />
		{@render columna(372)}
		{@render columna(828)}
		{#each [[177, 98], [1023, 98], [372, 196], [828, 196]] as const as [x, y] (x)}{@render emergencia(x, y)}{/each}
		{@render postes(170, 112)}
		{@render postes(1030, 112)}
		<rect width="1200" height="520" fill="url(#{id}-rincones)" />
	{/if}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: 100%;
	}
	/* Colores de decorado: de noche, casi todo es silueta; de día, bruma. */
	.cielo-alto {
		stop-color: light-dark(#dce8ea, #0a1a20);
	}
	.cielo-bajo {
		stop-color: light-dark(#bdd0cd, #21454a);
	}
	.lejos {
		fill: light-dark(#a9c0bb, #17353a);
	}
	.medio {
		fill: light-dark(#86a59c, #1c443c);
	}
	.cerca {
		fill: light-dark(#4d6e64, #0e2520);
	}
	.anden {
		fill: light-dark(#6d8b82, #12302a);
	}
	.hierro {
		fill: light-dark(#40605a, #0c211d);
	}
	.puerta {
		fill: light-dark(#a3beb5, #28584c);
	}
	.hueco {
		fill: light-dark(#3c5a52, #091a16);
	}
	.claro {
		fill: light-dark(#d3e1db, #3a7060);
	}
	.cristal {
		fill: light-dark(#f2f6f1, #2b5357);
		opacity: 0.45;
	}
	.ventana {
		fill: light-dark(#f4f6ee, #f1c56e);
	}
	.rotulo {
		fill: light-dark(#f3ecd8, #cfc39c);
	}
	.esfera {
		fill: light-dark(#fffbf0, #f6e3b0);
	}
	.toldo {
		fill: light-dark(#a6414b, #7a2531);
	}
	.oro {
		fill: light-dark(#a47c1e, #d9a93f);
	}
	.bombilla {
		fill: light-dark(#f3ecd8, #ffe6a8);
	}
	.vapor {
		fill: light-dark(#ffffff, #8fb0ab);
		opacity: 0.3;
	}
	.tirante {
		fill: none;
		stroke: light-dark(#40605a, #0c211d);
		stroke-width: 3;
	}
	.grueso {
		stroke-width: 6;
		stroke-linecap: round;
	}
	.persiana {
		fill: none;
		stroke: light-dark(#6d8b82, #12302a);
		stroke-width: 4;
	}
	.cable {
		fill: none;
		stroke: light-dark(#40605a, #0c211d);
		stroke-width: 2.5;
	}
	text {
		fill: light-dark(#f8efd6, #ecca76);
		font: 700 30px var(--fuente-titulos);
		text-anchor: middle;
	}
	.tinta {
		fill: light-dark(#2f4d46, #12302a);
	}
	.chico {
		font-size: 12px;
	}
	.filete {
		fill: none;
		stroke: light-dark(#a47c1e, #d9a93f);
		stroke-width: 2;
	}
	.filete.grueso {
		stroke-width: 4;
	}
	.llave {
		stroke-width: 8;
	}
	/* Las doce rayas de una esfera. */
	.horas {
		fill: none;
		stroke: light-dark(#40605a, #0c211d);
		stroke-width: 5;
		stroke-dasharray: 2.4 12.26;
		stroke-dashoffset: 1.2;
	}
	/* Los tranvías, verde y marfil, y las vías, que brillan de tanto uso. */
	.marfil {
		fill: light-dark(#fbf3dc, #dccfa6);
	}
	.luna {
		fill: light-dark(#6f948c, #f1c56e);
	}
	.coche {
		fill: light-dark(#2f7a5f, #2c7a63);
	}
	.apagado {
		fill: light-dark(#a9c0bb, #5f8a7e);
	}
	.carril {
		fill: none;
		stroke: light-dark(#40605a, #8fb0ab);
		stroke-width: 3.5;
	}
	/* Los arcos eléctricos: de noche tiñen de azul lo que tienen cerca; de día, casi solo la chispa. */
	.arco {
		fill: light-dark(#ffffff, #eef7ff);
	}
	.azul {
		stop-color: light-dark(rgb(59 110 165 / 0.75), rgb(140 200 255 / 0.85));
	}
	.medio-azul {
		stop-color: light-dark(rgb(59 110 165 / 0.22), rgb(110 180 255 / 0.36));
	}
	.fin-azul {
		stop-color: light-dark(rgb(59 110 165 / 0), rgb(110 180 255 / 0));
	}
	.flecha {
		stroke-width: 4;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.pavesas {
		fill: none;
		stroke: light-dark(#ffffff, #ffe6a8);
		stroke-width: 3.5;
		stroke-linecap: round;
		stroke-dasharray: 0 11;
	}
	.luz.azulada {
		fill: light-dark(transparent, rgb(140 200 255 / 0.17));
	}
	/* De día, la luz que cae del lucernario. */
	.rayo {
		fill: light-dark(rgb(255 255 255 / 0.2), transparent);
	}
	/* El puerto. La niebla, a bancos: blanca de día; de noche, del color de la luz que le llega. */
	.niebla {
		stop-color: light-dark(rgb(255 255 255 / 0.95), rgb(120 164 166 / 0.5));
	}
	.media-niebla {
		stop-color: light-dark(rgb(255 255 255 / 0.6), rgb(120 164 166 / 0.26));
	}
	.fin-niebla {
		stop-color: light-dark(rgb(255 255 255 / 0), rgb(120 164 166 / 0));
	}
	.rasa {
		opacity: 0.55;
	}
	.bruma :is(.hierro, .ventana) {
		fill: light-dark(#a3bab6, #17353a);
	}
	.bruma .ventana {
		fill: light-dark(#d3e1db, #c79f52);
	}
	.bruma .tirante {
		stroke: light-dark(#a3bab6, #17353a);
	}
	.mar {
		fill: light-dark(#a5c1be, #133b44);
	}
	.ola,
	.reflejo {
		fill: none;
		stroke: light-dark(#dbe8e4, #2f626a);
		stroke-width: 3;
		stroke-linecap: round;
	}
	.reflejo {
		stroke: light-dark(#f8fbf8, #e9b85c);
	}
	.doble {
		stroke-width: 5;
		stroke-linejoin: round;
	}
	.fino {
		stroke-width: 2;
	}
	.rejilla {
		stroke: light-dark(#6d8b82, #12302a);
		stroke-width: 3;
	}
	.cadena {
		fill: none;
		stroke: light-dark(#40605a, #0c211d);
		stroke-width: 6;
		stroke-linecap: round;
		stroke-dasharray: 5 8;
	}
	.numero {
		font-size: 15px;
	}
	.marino,
	.cabo {
		fill: none;
		stroke: light-dark(#fbf3dc, #dccfa6);
		stroke-width: 5;
	}
	.cabo {
		stroke: light-dark(#8d7a48, #b9a873);
		stroke-width: 4;
	}
	.llavin {
		stroke-width: 3.5;
	}
	/* El Archivo: caoba, latón y lámparas verdes, que de noche es casi lo único que alumbra. */
	.madera {
		fill: light-dark(#a87a5c, #54321f);
	}
	.madera.clara {
		fill: light-dark(#cda585, #8a5836);
	}
	.madera.oscura {
		fill: light-dark(#7d543e, #2e1b13);
	}
	.talla {
		fill: none;
		stroke: light-dark(rgb(255 240 220 / 0.32), rgb(214 150 96 / 0.24));
		stroke-width: 2.5;
	}
	.marco {
		fill: none;
		stroke: light-dark(#d3e1db, #3a7060);
		stroke-width: 7;
	}
	.marco.laton {
		stroke: light-dark(#a47c1e, #b98d35);
		stroke-width: 4;
	}
	.reja {
		stroke-width: 3;
	}
	/* Las ventanas encendidas de la ciudad, por los cristales. */
	.luces {
		fill: light-dark(transparent, #e9b85c);
	}
	.losas {
		fill: light-dark(rgb(255 255 255 / 0.2), rgb(120 170 150 / 0.13));
	}
	.pantalla {
		fill: light-dark(#1d7a54, #35b27c);
	}
	.brillo {
		fill: none;
		stroke: light-dark(#8fd3b2, #c9f5de);
		stroke-width: 3;
		stroke-linecap: round;
	}
	.verde {
		stop-color: light-dark(rgb(53 178 124 / 0), rgb(72 214 150 / 0.5));
	}
	.fin-verde {
		stop-color: light-dark(rgb(53 178 124 / 0), rgb(72 214 150 / 0));
	}
	.cordon {
		fill: none;
		stroke: light-dark(#a6414b, #8f2f3c);
		stroke-width: 6;
	}
	.menor {
		font-size: 20px;
	}
	/* La sala de recortes: el papel, las tijeras y la cinta del teletipo, con su ventanilla de latón. */
	.titular {
		fill: none;
		stroke: light-dark(#7c8d83, #6f7c63);
		stroke-width: 3.5;
	}
	.corcho {
		fill: light-dark(#dcc09c, #6d4a30);
	}
	.hilo {
		stroke-width: 2.5;
	}
	.filo {
		fill: light-dark(#e4ebe9, #b7cbc8);
	}
	.ojos {
		fill: none;
		stroke: light-dark(#a6414b, #a83a49);
		stroke-width: 6;
	}
	.teclas {
		fill: none;
		stroke: light-dark(#f3ecd8, #cfc39c);
		stroke-width: 6;
		stroke-linecap: round;
		stroke-dasharray: 0 11;
	}
	.cinta {
		fill: light-dark(#fffbf0, #efe2b8);
	}
	.casillas {
		fill: none;
		stroke: light-dark(#b9ad8e, #a4946a);
		stroke-width: 1.5;
	}
	.letra {
		font-size: 16px;
	}
	.ventanilla {
		fill: none;
		stroke: light-dark(#a47c1e, #d9a93f);
		stroke-width: 5;
	}
	.punteada {
		stroke-dasharray: 5 5;
	}
	/* La Jefatura: chapa pintada, baquelita y flexos rojos. Más azul que las demás, para no confundirla con el Archivo. */
	.pared {
		fill: light-dark(#a9bac1, #1d3d49);
	}
	.friso {
		fill: light-dark(#8199a3, #142d37);
	}
	.linoleo {
		fill: light-dark(#6a818b, #0f242d);
	}
	/* La pared de tallar, más apagada que un papel: de noche, tan clara, se comería a quien se ponga delante. */
	.medida {
		fill: light-dark(#eee9d9, #8f8d72);
	}
	.acero {
		fill: light-dark(#8ba1aa, #2f505d);
	}
	.acero.claro {
		fill: light-dark(#cbd7da, #517684);
	}
	.acero.oscuro {
		fill: light-dark(#566d77, #12272f);
	}
	.contorno {
		fill: none;
		stroke: light-dark(#cbd7da, #517684);
		stroke-width: 8;
	}
	.lamas {
		fill: none;
		stroke: light-dark(#f4f1e4, #33555f);
		stroke-width: 8.5;
	}
	/* Lo que pasa entre las lamas: de día, el sol; de noche, la farola de la calle. */
	.tiras {
		fill: light-dark(rgb(255 255 255 / 0.36), rgb(246 198 107 / 0.13));
	}
	.calle {
		fill: light-dark(transparent, rgb(246 198 107 / 0.38));
	}
	.baquelita {
		fill: light-dark(#2f4147, #0a161b);
	}
	.gorra {
		fill: light-dark(#33505f, #26495a);
	}
	.lustre {
		fill: none;
		stroke: light-dark(#7d959d, #4f7380);
		stroke-width: 2.5;
		stroke-linecap: round;
	}
	.brazo {
		fill: none;
		stroke: light-dark(#40565f, #7b9ba6);
		stroke-width: 5;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.esmaltada {
		fill: light-dark(#a6414b, #b8404f);
	}
	.rojizo {
		stroke: light-dark(#e2a5a4, #f3b9b4);
	}
	.agujeros,
	.puntos {
		fill: none;
		stroke: light-dark(#40605a, #0c211d);
		stroke-width: 2.6;
		stroke-linecap: round;
		stroke-dasharray: 0 4.080;
	}
	.puntos {
		stroke-width: 1.6;
	}
	/* El Casino: terciopelo granate, latón y luz de velas. De día, cerrado: sin luces, la persiana echada y las sábanas puestas. */
	.granate {
		fill: light-dark(#cf9f9b, #4c1823);
	}
	.granate.oscuro {
		fill: light-dark(#a9716f, #34101a);
	}
	.lises {
		fill: light-dark(rgb(255 246 230 / 0.25), rgb(217 120 90 / 0.14));
	}
	.terciopelo {
		fill: light-dark(#a6535a, #7d2331);
	}
	.pliegues {
		fill: none;
		stroke: light-dark(#8c3f48, #561520);
		stroke-width: 4;
		stroke-linecap: round;
	}
	.marco.dorado {
		stroke: light-dark(#a47c1e, #b98d35);
	}
	.brazo.dorado {
		stroke: light-dark(#a47c1e, #c99a38);
	}
	/* Los cristales de las arañas, y las lamas y las rendijas de la persiana, que de noche está subida. */
	.cuentas {
		fill: none;
		stroke: light-dark(#fffbf0, #ffedc2);
		stroke-width: 4;
		stroke-linecap: round;
		stroke-dasharray: 0 6.5;
	}
	.colgantes {
		fill: light-dark(#f2f6f1, #ffe6a8);
	}
	.echada {
		fill: light-dark(#8d6a52, transparent);
	}
	.rendijas {
		fill: none;
		stroke: light-dark(#fff3cf, transparent);
		stroke-width: 2.5;
	}
	.alfombra {
		fill: light-dark(#8f5557, #2a0c16);
	}
	.rombos {
		fill: light-dark(rgb(255 236 200 / 0.22), rgb(217 169 63 / 0.2));
	}
	.bombillas {
		fill: none;
		stroke: light-dark(#f3ecd8, #ffe6a8);
		stroke-width: 7;
		stroke-linecap: round;
		stroke-dasharray: 0 15;
	}
	.local {
		font-size: 25px;
	}
	.siete {
		fill: none;
		stroke: light-dark(#a6414b, #7a2531);
		stroke-width: 4.5;
	}
	.sabana {
		fill: light-dark(#f1e9d9, transparent);
	}
	.dobleces {
		fill: none;
		stroke: light-dark(#d2c5ae, transparent);
		stroke-width: 3.5;
		stroke-linecap: round;
	}
	.tapete {
		fill: light-dark(#3f8a6c, #1f6a50);
	}
	.borde {
		fill: none;
		stroke: light-dark(#cda585, #8a5836);
		stroke-width: 12;
	}
	.negras {
		fill: light-dark(#2f4147, #0c1512);
	}
	.rayas {
		fill: none;
		stroke: light-dark(#f3ecd8, #cfc39c);
		stroke-width: 1.8;
	}
	.cantos {
		fill: none;
		stroke: light-dark(#fffbf0, #f6e3b0);
		stroke-width: 2.5;
		stroke-dasharray: 4 5;
		stroke-dashoffset: -3.650;
	}
	/* La rueda: treinta y siete sitios, uno rojo y uno negro, y el cero. */
	.sitios {
		fill: none;
		stroke: light-dark(#2f4147, #0c1512);
		stroke-width: 24;
	}
	.sitios.rojos {
		stroke: light-dark(#b8404f, #b52f40);
		stroke-dasharray: 1 1;
		stroke-dashoffset: -1;
	}
	.sitios.cero {
		stroke: light-dark(#3f8a6c, #35b27c);
		stroke-dasharray: 1 36;
	}
	.aro {
		fill: none;
		stroke: light-dark(#a47c1e, #d9a93f);
		stroke-width: 4;
	}
	.reflejos {
		fill: none;
		stroke: light-dark(#f4dfc8, #e2ae7c);
		stroke-width: 3;
		stroke-linecap: round;
	}
	/* El Ayuntamiento: mármol por todas partes, del color de la piedra y no del de la noche, y la alfombra de las visitas. */
	.marmol {
		fill: light-dark(#ddd4c2, #3b382f);
	}
	.marmol.pulido {
		fill: light-dark(#f6f0e2, #6f6857);
	}
	.marmol.hondo {
		fill: light-dark(#bfb39b, #28261f);
	}
	.vetas,
	.juntas,
	.estrias {
		fill: none;
		stroke: light-dark(#c9bda6, #4f4a3d);
		stroke-width: 2;
		stroke-linecap: round;
	}
	.juntas {
		stroke: light-dark(#ddd4c2, #3b382f);
		stroke-width: 3;
	}
	.estrias {
		stroke: light-dark(#d3c9b4, #4d4839);
		stroke-width: 3.5;
	}
	.moldura,
	.pasamanos,
	.balaustres {
		fill: none;
		stroke: light-dark(#f6f0e2, #6f6857);
		stroke-width: 14;
	}
	.pasamanos {
		stroke-width: 10;
	}
	.balaustres {
		stroke-width: 5;
	}
	.cupula {
		fill: light-dark(#cfe7ee, #14303f);
	}
	.estrellas {
		fill: none;
		stroke: light-dark(transparent, #f6e3b0);
		stroke-width: 3.5;
		stroke-linecap: round;
	}
	/* El cobre de fuera, que se ha puesto verde. */
	.nervios {
		fill: none;
		stroke: light-dark(#6ea394, #3f7768);
		stroke-width: 5;
	}
	.nervios.relleno {
		fill: light-dark(#6ea394, #3f7768);
	}
	.moqueta {
		fill: light-dark(#a6414b, #7a2531);
	}
	.publico {
		font-size: 22px;
	}
	.de-la-cupula {
		opacity: 0.75;
	}
	.huella {
		fill: light-dark(rgb(255 255 255 / 0.2), rgb(255 210 170 / 0.18));
	}
	.estantes {
		fill: light-dark(#b9a27c, #a4682f);
	}
	/* El Gran Hotel: papel de rayas de color miel, nogal, latón y una moqueta azul pavo. Ni el terciopelo del Casino ni el mármol del Ayuntamiento. */
	.miel {
		fill: light-dark(#eed9a2, #523a1b);
	}
	.rayado {
		fill: light-dark(#e3c680, #604522);
	}
	.pavo {
		fill: light-dark(#3f7f8f, #0f3440);
	}
	.abanicos {
		fill: none;
		stroke: light-dark(rgb(255 240 200 / 0.42), rgb(217 169 63 / 0.34));
		stroke-width: 2;
	}
	.gasa {
		fill: light-dark(rgb(255 255 255 / 0.5), rgb(255 230 168 / 0.3));
	}
	.hotel {
		font-size: 29px;
		fill: light-dark(#8a6512, #ecca76);
	}
	.gran {
		font-size: 18px;
	}
	.cabina {
		fill: light-dark(#c79a5e, #a86f30);
	}
	.solapas {
		fill: none;
		stroke: light-dark(rgb(20 48 41 / 0.32), rgb(0 0 0 / 0.36));
		stroke-width: 2;
	}
	.chapa {
		fill: light-dark(#e3b84e, #e9bd55);
	}
	.cordon.fino {
		stroke-width: 3;
	}
	.palma {
		fill: none;
		stroke: light-dark(#3c7d5c, #23694d);
		stroke-width: 7;
		stroke-linecap: round;
	}
	/* El sol de la mañana, que entra por la puerta giratoria a rebanadas. */
	.sol {
		fill: light-dark(rgb(255 243 196 / 0.28), transparent);
	}
	/* Correos y Telégrafos: azulejo blanco, latón y azul telégrafo. Es la única sala que es casi un taller. */
	.yeso {
		fill: light-dark(#e3e6da, #262b35);
	}
	.azulejo {
		fill: light-dark(#f4f5ee, #454d58);
	}
	.juntas-de-azulejo {
		fill: none;
		stroke: light-dark(#d5dad3, #353c46);
		stroke-width: 2;
	}
	.telegrafo {
		fill: light-dark(#3b6ea5, #2f5f93);
	}
	.tarima {
		fill: light-dark(#c39c74, #35261d);
	}
	.tubo {
		fill: none;
		stroke: light-dark(#7a5a14, #5d4013);
		stroke-width: 18;
	}
	.medio-tubo {
		stroke: light-dark(#cda03a, #c3923a);
		stroke-width: 13;
	}
	.brillo-de-tubo {
		stroke: light-dark(#f3dd9a, #f6d88a);
		stroke-width: 3.5;
	}
	.vidrio {
		fill: light-dark(#e4eef0, #23343c);
	}
	.lona {
		fill: light-dark(#dccda6, #8b7a55);
	}
	.doblez {
		fill: none;
		stroke: light-dark(#b9ad8e, #8d7f58);
		stroke-width: 2;
	}
	/* El borde a rayas de los sobres de avión. */
	.de-avion {
		fill: none;
		stroke: light-dark(#a6414b, #a83a49);
		stroke-width: 3;
		stroke-dasharray: 4 4;
	}
	.cordel {
		fill: none;
		stroke: light-dark(#7d543e, #e0c48c);
		stroke-width: 2;
	}
	.destino {
		font-size: 15px;
	}
	.del-lucernario {
		opacity: 0.7;
	}
	.manecillas {
		stroke-width: 3.5;
		stroke-linecap: round;
	}
	.tira {
		fill: none;
		stroke: light-dark(#fffbf0, #efe2b8);
		stroke-width: 9;
	}
	.tira.canto {
		stroke: light-dark(#b9ad8e, #a4946a);
		stroke-width: 11.5;
	}
	.morse {
		fill: none;
		stroke: light-dark(#2f4d46, #12302a);
		stroke-width: 3;
	}
	/* El Barrio de los Gremios: cal, ladrillo, teja y hierro. De noche no hay más luz que la del fuego: lo de lejos se apaga. */
	.cal-cerca {
		stop-color: light-dark(#f3e6cd, #7a4c30);
	}
	.cal-lejos {
		stop-color: light-dark(#ecdcbf, #221817);
	}
	.ladrillo {
		fill: light-dark(#c98f6c, #63341f);
	}
	.ladrillo-cerca {
		stop-color: light-dark(#d9a37f, #7a3f25);
	}
	.ladrillo-lejos {
		stop-color: light-dark(#cf9672, #2a1613);
	}
	.llagas {
		fill: none;
		stroke: light-dark(rgb(140 80 56 / 0.24), rgb(20 8 6 / 0.34));
		stroke-width: 2;
	}
	.zocalo {
		fill: light-dark(rgb(140 80 56 / 0.3), rgb(20 8 6 / 0.36));
	}
	.sillar {
		fill: light-dark(#efe1c6, #8a6a4c);
	}
	.teja {
		fill: light-dark(#a9573f, #2b1412);
	}
	.teja.clara {
		fill: light-dark(#c4704f, #431f18);
	}
	.postigo {
		fill: light-dark(#4f8f86, #1f4640);
	}
	.tiesto {
		fill: light-dark(#b5613f, #6a3322);
	}
	.losa {
		fill: light-dark(#d9c6a5, #33241e);
	}
	.juntas.del-patio {
		stroke: light-dark(#b9a27e, #1f1512);
		stroke-width: 2.5;
	}
	.hogar {
		fill: light-dark(#5b433a, #1a0d0b);
	}
	.campana {
		fill: light-dark(#a0674a, #7a4027);
	}
	.lustre.calido {
		stroke: light-dark(#dba888, #d98a4e);
		stroke-width: 4;
	}
	.cuero {
		fill: light-dark(#8a4a33, #6a3020);
	}
	.molde {
		fill: light-dark(#d8b98f, #a4774c);
	}
	.lenna {
		fill: light-dark(#cda585, #8a5836);
	}
	.carbon {
		fill: light-dark(#3b3435, #150e0f);
	}
	/* De día no hay llama: queda el rescoldo entre el carbón. */
	.brasas {
		fill: none;
		stroke: light-dark(#e8693a, #ff8a3a);
		stroke-width: 6;
		stroke-linecap: round;
		stroke-dasharray: 0 13;
	}
	.llama {
		fill: light-dark(transparent, #ec6a2c);
	}
	.llama.media {
		fill: light-dark(transparent, #ffab3d);
	}
	.llama.viva {
		fill: light-dark(transparent, #fff0b8);
	}
	.chispas {
		stroke: light-dark(transparent, #ffc26a);
		stroke-dasharray: 0 14;
	}
	.lumbre {
		stop-color: light-dark(rgb(255 140 70 / 0.22), rgb(255 138 48 / 0.5));
	}
	.media-lumbre {
		stop-color: light-dark(rgb(255 140 70 / 0), rgb(255 128 44 / 0.2));
	}
	.fin-lumbre {
		stop-color: light-dark(rgb(255 140 70 / 0), rgb(255 128 44 / 0));
	}
	.yunque {
		fill: light-dark(#5a676c, #3a3a42);
	}
	/* El filo que mira al fuego. */
	.al-rojo {
		fill: none;
		stroke: light-dark(#b9c6c9, #ffb469);
		stroke-width: 3.5;
		stroke-linejoin: round;
		stroke-linecap: round;
	}
	.sol.del-patio {
		fill: light-dark(rgb(255 252 232 / 0.6), transparent);
	}
	.resplandor {
		opacity: 0.5;
	}
	/*
	 * El fuego respira con el fuelle, a saltos: tres o cuatro cambios por segundo bastan para que parezca vivo, y así la
	 * página no se repinta sin parar. `completo` ya cuenta con lo que pide el sistema (`prefers-reduced-motion`). De día
	 * la fragua está apagada: no hay nada que mover.
	 */
	.fuego {
		transform-origin: 600px 346px;
	}
	:global(:root[data-movimiento='completo']) .fuego {
		animation: respirar 4.8s step-end infinite;
	}
	:global(:root[data-tema='dia']) .fuego {
		animation: none;
	}
	@media (prefers-color-scheme: light) {
		:global(:root:not([data-tema='noche'])) .fuego {
			animation: none;
		}
	}
	@keyframes respirar {
		0% {
			transform: scale(0.98, 0.84);
		}
		9% {
			transform: scale(1, 0.9) skewX(1.5deg);
		}
		18% {
			transform: scale(1.02, 0.98);
		}
		27% {
			transform: scale(1.03, 1.06) skewX(-1.5deg);
		}
		36% {
			transform: scale(1.02, 1.02) skewX(1deg);
		}
		46% {
			transform: scale(1.01, 1.05);
		}
		56% {
			transform: scale(1, 0.97) skewX(-1deg);
		}
		68% {
			transform: scale(0.99, 0.92) skewX(1deg);
		}
		80% {
			transform: scale(0.98, 0.88) skewX(-1.5deg);
		}
		91% {
			transform: scale(0.98, 0.85) skewX(0.5deg);
		}
	}
	/*
	 * La Torre del Reloj: piedra, hierro y latón, y una sola luz, la de la esfera. De noche está encendida; de día es la calle la
	 * que alumbra, y todo lo de dentro queda a contraluz.
	 */
	.piedra-cerca {
		stop-color: light-dark(#dde5dc, #6f5a38);
	}
	.piedra-media {
		stop-color: light-dark(#b7c7be, #33372e);
	}
	.piedra-lejos {
		stop-color: light-dark(#93a9a0, #101c1c);
	}
	.juntas-de-torre {
		fill: none;
		stroke: light-dark(rgb(60 88 80 / 0.24), rgb(5 12 12 / 0.36));
		stroke-width: 2.5;
	}
	.derrame {
		fill: none;
		stroke: light-dark(#e7ede4, #4a4a3a);
		stroke-width: 14;
	}
	.opal {
		stop-color: light-dark(#ffffff, #fff4cf);
	}
	.fin-opal {
		stop-color: light-dark(#e6efec, #f2c25f);
	}
	.claridad {
		stop-color: light-dark(rgb(255 255 255 / 0.55), rgb(255 206 112 / 0.42));
	}
	.media-claridad {
		stop-color: light-dark(rgb(255 255 255 / 0.18), rgb(255 200 104 / 0.14));
	}
	.fin-claridad {
		stop-color: light-dark(rgb(255 255 255 / 0), rgb(255 200 104 / 0));
	}
	.penumbra {
		stop-color: light-dark(rgb(38 62 56 / 0.3), rgb(4 12 14 / 0.62));
	}
	.fin-penumbra {
		stop-color: light-dark(rgb(38 62 56 / 0), rgb(4 12 14 / 0));
	}
	.aro-de-esfera {
		fill: none;
		stroke: light-dark(#8f6c1f, #b5862f);
		stroke-width: 5;
	}
	/* Lo que está pintado o gira por fuera se ve a través del cristal: es sombra, no tinta. */
	.cifra {
		fill: light-dark(rgb(47 77 70 / 0.82), rgb(74 44 14 / 0.84));
		font-size: 32px;
	}
	.minutos {
		fill: none;
		stroke: light-dark(rgb(47 77 70 / 0.7), rgb(74 44 14 / 0.7));
		stroke-width: 8;
		stroke-dasharray: 1 3;
		stroke-dashoffset: 0.5;
	}
	.sombra-de-aguja {
		fill: light-dark(rgb(38 62 56 / 0.86), rgb(58 32 10 / 0.88));
	}
	.plomo {
		fill: none;
		stroke: light-dark(#5d7a72, #2a2418);
		stroke-width: 3;
	}
	.laton-hondo {
		fill: light-dark(#7c6329, #8d6828);
	}
	.laton-claro {
		fill: light-dark(#94732a, #c4933a);
	}
	.llanta {
		fill: none;
		stroke: light-dark(rgb(255 240 200 / 0.4), rgb(255 222 150 / 0.4));
		stroke-width: 2.5;
	}
	.tornillos {
		fill: none;
		stroke: light-dark(#40605a, #0c211d);
		stroke-width: 7;
		stroke-linecap: round;
	}
	.maroma {
		fill: none;
		stroke: light-dark(#8d7a48, #8f7d4e);
		stroke-width: 5;
	}
	.pesa {
		fill: light-dark(#5a676c, #2c3336);
	}
	.aros-de-pesa {
		fill: none;
		stroke: light-dark(#94732a, #b5862f);
		stroke-width: 6;
	}
	.varilla {
		fill: none;
		stroke: light-dark(#5d4a1e, #a27a30);
		stroke-width: 6;
	}
	.lenteja {
		fill: light-dark(#a47c1e, #d9a93f);
	}
	.brillo-de-lenteja {
		fill: none;
		stroke: light-dark(#f1dba0, #fff0c4);
		stroke-width: 5;
		stroke-linecap: round;
	}
	.tablas {
		fill: light-dark(#8f7a64, #2f2117);
	}
	.juntas-de-tabla {
		fill: none;
		stroke: light-dark(rgb(60 40 28 / 0.3), rgb(8 5 3 / 0.5));
		stroke-width: 2.5;
	}
	.peldano {
		fill: light-dark(#40605a, #4d6a58);
	}
	.peldano.lejano {
		fill: light-dark(#7b968d, #2b443c);
	}
	.poste {
		fill: light-dark(#35524b, #223a34);
	}
	.baranda {
		fill: none;
		stroke: light-dark(#40605a, #4d6a58);
		stroke-width: 2.5;
		stroke-linecap: round;
	}
	.baranda.lejana {
		stroke: light-dark(#7b968d, #2b443c);
	}
	.paloma {
		fill: light-dark(#6c7f88, #56646b);
	}
	.ala {
		fill: light-dark(#54666f, #3c484f);
	}
	.pata {
		fill: none;
		stroke: light-dark(#a6414b, #a6414b);
		stroke-width: 2;
	}
	/*
	 * El reloj da un golpe cada dos segundos, como en el sonido de este sitio (`arte/audio/lugares.mjs`). Las ruedas solo se mueven
	 * entonces: medio diente cada una, y siempre engranadas. El péndulo va a saltos, cuatro por segundo: así la página no se repinta
	 * sin parar. Como el fuego de la fragua, solo con las animaciones completas.
	 */
	:global(:root[data-movimiento='completo']) .engrana {
		animation: avanzar calc(var(--saltos) * 2s) steps(var(--saltos)) infinite;
	}
	:global(:root[data-movimiento='completo']) .engrana.atras {
		animation-direction: reverse;
	}
	@keyframes avanzar {
		to {
			transform: rotate(1turn);
		}
	}
	.pendulo {
		transform-origin: 66px -60px;
	}
	:global(:root[data-movimiento='completo']) .pendulo {
		animation: oscilar 4s step-end infinite;
	}
	@keyframes oscilar {
		0%,
		50% {
			transform: rotate(0deg);
		}
		6.25%,
		43.75% {
			transform: rotate(1.7deg);
		}
		12.5%,
		37.5% {
			transform: rotate(3.2deg);
		}
		18.75%,
		31.25% {
			transform: rotate(4.2deg);
		}
		25% {
			transform: rotate(4.5deg);
		}
		56.25%,
		93.75% {
			transform: rotate(-1.7deg);
		}
		62.5%,
		87.5% {
			transform: rotate(-3.2deg);
		}
		68.75%,
		81.25% {
			transform: rotate(-4.2deg);
		}
		75% {
			transform: rotate(-4.5deg);
		}
	}
	/*
	 * La Maqueta: un almacén de chapa que no usa nadie, gris malva, y en medio lo único que alguien cuida, el Banco en cartón. De
	 * noche manda el flexo, y la sombra que da en la pared es del tamaño del Banco de verdad; de día está apagado, y la luz baja
	 * por la claraboya.
	 */
	.ceniza-cerca {
		stop-color: light-dark(#ded8df, #66535a);
	}
	.ceniza-media {
		stop-color: light-dark(#c6bfcb, #322b38);
	}
	.ceniza-lejos {
		stop-color: light-dark(#a8a1b1, #15121c);
	}
	.onda {
		fill: none;
		stroke: light-dark(rgb(74 62 88 / 0.17), rgb(8 5 14 / 0.3));
		stroke-width: 3;
	}
	.onda.clara {
		stroke: light-dark(rgb(255 255 255 / 0.3), rgb(255 226 210 / 0.05));
	}
	.oxido {
		fill: light-dark(rgb(166 92 58 / 0.4), rgb(150 74 42 / 0.4));
	}
	.cubierta {
		fill: light-dark(#8f8697, #1d1823);
	}
	.viga {
		fill: light-dark(#6f6577, #17121c);
	}
	.claro-de-luna {
		fill: light-dark(#fffdf4, rgb(96 130 176 / 0.28));
	}
	.luna-de-fuera {
		fill: light-dark(transparent, #f2ecd4);
	}
	.emplomado {
		fill: none;
		stroke: light-dark(#8f8697, #17121c);
		stroke-width: 4;
	}
	.marco-de-claraboya,
	.marco-de-ventana {
		fill: none;
		stroke: light-dark(#5e5566, #332a3a);
		stroke-width: 8;
	}
	.cenital {
		stop-color: light-dark(rgb(255 252 236 / 0.92), rgb(150 180 220 / 0.13));
	}
	.fin-cenital {
		stop-color: light-dark(rgb(255 252 236 / 0.12), rgb(150 180 220 / 0));
	}
	.tabla {
		fill: light-dark(#a88f78, #54402f);
	}
	.tabla.clara {
		fill: light-dark(#c2a98e, #705640);
	}
	.tabla.honda {
		fill: light-dark(#7e6854, #33261d);
	}
	.rendija {
		fill: none;
		stroke: light-dark(rgb(60 44 40 / 0.3), rgb(8 5 8 / 0.42));
		stroke-width: 2.5;
	}
	.clavos {
		fill: none;
		stroke: light-dark(#5e5566, #17121c);
		stroke-width: 4;
		stroke-linecap: round;
	}
	.rotulo-viejo {
		fill: light-dark(#e4dcc8, #a39677);
	}
	.almacen {
		fill: light-dark(#8a4a4a, #4c2228);
		font-size: 29px;
	}
	.cemento {
		fill: light-dark(#8b8392, #221d28);
	}
	.grietas {
		fill: none;
		stroke: light-dark(rgb(50 40 62 / 0.34), rgb(6 4 10 / 0.55));
		stroke-width: 2.5;
		stroke-linejoin: round;
	}
	.tiza {
		fill: none;
		stroke: light-dark(#fffdf6, #d9d3dd);
		stroke-width: 3;
		stroke-linecap: round;
		stroke-linejoin: round;
		stroke-opacity: 0.8;
	}
	.tiza.gorda {
		stroke-width: 5;
	}
	.arpillera {
		fill: light-dark(#cdb48c, #8a7150);
	}
	.cascabeles {
		fill: none;
		stroke: light-dark(#a47c1e, #d9a93f);
		stroke-width: 7;
		stroke-linecap: round;
		stroke-dasharray: 0 11.300;
	}
	.foco {
		stop-color: light-dark(rgb(255 226 170 / 0), rgb(255 222 164 / 0.55));
	}
	.medio-foco {
		stop-color: light-dark(rgb(255 226 170 / 0), rgb(255 206 144 / 0.2));
	}
	.fin-foco {
		stop-color: light-dark(rgb(255 226 170 / 0), rgb(255 206 144 / 0));
	}
	.cono {
		stop-color: light-dark(rgb(255 238 200 / 0), rgb(255 238 200 / 0.62));
	}
	.fin-cono {
		stop-color: light-dark(rgb(255 238 200 / 0), rgb(255 238 200 / 0));
	}
	.sombra-del-banco {
		fill: light-dark(transparent, rgb(18 11 20 / 0.5));
	}
	.sombra-de-mesa {
		fill: light-dark(rgb(40 30 52 / 0.26), rgb(6 4 10 / 0.5));
	}
	.cianotipo {
		fill: light-dark(#3b6ea5, #2f5f93);
	}
	.blanco-de-plano {
		fill: none;
		stroke: light-dark(#dfeaf2, #a9c4dc);
		stroke-width: 2;
	}
	.escala {
		fill: light-dark(#5e4a35, #3b2c1e);
		font-size: 9.500px;
	}
	/* El cartón: de noche le da la luz de lleno. */
	.carton {
		fill: light-dark(#d8bf97, #d9b984);
	}
	.carton-claro {
		fill: light-dark(#f7efdd, #ffedc6);
	}
	.canto-de-carton {
		fill: light-dark(#ddd0b4, #d8bb88);
	}
	.junta-de-carton {
		fill: none;
		stroke: light-dark(rgb(96 70 40 / 0.3), rgb(92 58 26 / 0.36));
		stroke-width: 0.8;
	}
	.sombra-de-cornisa {
		fill: rgb(64 40 20 / 0.32);
	}
	.recortado {
		fill: light-dark(#5e4a4a, #4a2f2c);
	}
	.cobre {
		fill: light-dark(#4f8f7a, #3f8a74);
	}
	.gajos {
		fill: none;
		stroke: light-dark(#3b7361, #2c6856);
		stroke-width: 1.200;
	}
	.acero-de-maqueta {
		fill: light-dark(#d5dcdd, #d9dccb);
	}
	.radios {
		fill: none;
		stroke: light-dark(#7d8a8f, #7c7a68);
		stroke-width: 2.400;
		stroke-linecap: round;
	}
	.purpurina {
		fill: none;
		stroke: light-dark(#a47c1e, #c98f26);
		stroke-width: 1.500;
		stroke-linejoin: round;
	}
	.estrella-de-maqueta {
		fill: light-dark(#a47c1e, #c98f26);
	}
	.plomo-fundido {
		fill: light-dark(#6f7b80, #9a9c94);
	}
	.capote {
		fill: light-dark(#2f4d74, #27486f);
	}
	.correaje {
		fill: none;
		stroke: light-dark(#f7efdd, #ffedc6);
		stroke-width: 1.800;
		stroke-linecap: round;
	}
	.cara {
		fill: light-dark(#d9a583, #e0a67c);
	}
	.piloto {
		fill: light-dark(#1d7a54, #35b27c);
	}
	.piloto.rojo {
		fill: light-dark(#a6414b, #d0505a);
	}
	.peana-de-flexo {
		fill: light-dark(#8c3f48, #8f2f3c);
	}
	.muelle {
		fill: none;
		stroke: light-dark(#8a979c, #b4a99a);
		stroke-width: 3;
		stroke-dasharray: 2 2;
	}
	.bombilla-de-flexo {
		fill: light-dark(#f3ecd8, #fff6da);
	}
	.mojado {
		fill: light-dark(rgb(60 54 84 / 0.4), rgb(120 150 190 / 0.2));
	}
	.remojo {
		fill: light-dark(rgb(44 32 58 / 0.45), rgb(5 3 9 / 0.7));
	}
	.cinc {
		fill: light-dark(#aab4bb, #5d6672);
	}
	.aros-de-cubo {
		fill: none;
		stroke: light-dark(#7c8892, #3d4550);
		stroke-width: 3;
	}
	.boca-de-cubo {
		fill: light-dark(#5b6670, #262b35);
		stroke: light-dark(#d3dadd, #8a95a2);
		stroke-width: 2.500;
	}
	.agua {
		fill: light-dark(#7fa6bd, #42607c);
	}
	.asa {
		fill: none;
		stroke: light-dark(#6d7982, #7c8794);
		stroke-width: 3;
	}
	.gota {
		fill: light-dark(#7fa6bd, #a8c6e0);
	}
	.onda-de-agua {
		fill: none;
		stroke: light-dark(#f2f8fb, #c9dff0);
		stroke-width: 1.800;
		opacity: 0;
	}
	.rincon {
		stop-color: light-dark(rgb(44 32 58 / 0.24), rgb(7 4 12 / 0.66));
	}
	.fin-rincon {
		stop-color: light-dark(rgb(44 32 58 / 0), rgb(7 4 12 / 0));
	}
	/*
	 * Cada pocos segundos, y sin compás, se descuelga una gota: engorda en la viga, cae en tres saltos y riza el agua del cubo. A
	 * la bombilla del flexo, muy de vez en cuando, le falla el contacto. Todo a golpes sueltos: la página no se repinta sin parar.
	 * Como el fuego de la fragua, solo con las animaciones completas; sin ellas, la gota se queda colgando.
	 */
	.gota,
	.onda-de-agua {
		transform-box: fill-box;
		transform-origin: 50% 0;
	}
	.onda-de-agua {
		transform-origin: 50% 50%;
	}
	:global(:root[data-movimiento='completo']) .gota {
		animation: gotear 11s step-end infinite;
	}
	:global(:root[data-movimiento='completo']) .onda-de-agua {
		animation: rizar 11s step-end infinite;
	}
	:global(:root[data-movimiento='completo']) .del-flexo {
		animation: fallar 17s step-end infinite;
	}
	@keyframes gotear {
		0%,
		34%,
		70% {
			transform: scale(0.35);
			opacity: 1;
		}
		8%,
		40%,
		82% {
			transform: scale(0.7);
		}
		16%,
		46%,
		92% {
			transform: none;
		}
		20%,
		48%,
		96% {
			transform: translateY(40px);
		}
		21%,
		49%,
		97% {
			transform: translateY(140px);
		}
		22%,
		50%,
		98% {
			transform: translateY(285px);
		}
		23%,
		51%,
		99% {
			opacity: 0;
		}
	}
	@keyframes rizar {
		0% {
			transform: scale(1.6);
			opacity: 0.7;
		}
		2%,
		27%,
		55% {
			opacity: 0;
		}
		23%,
		51%,
		99% {
			transform: none;
			opacity: 1;
		}
		25%,
		53% {
			transform: scale(1.6);
			opacity: 0.7;
		}
	}
	@keyframes fallar {
		0%,
		61.6%,
		63.6% {
			opacity: 1;
		}
		61% {
			opacity: 0.75;
		}
		63% {
			opacity: 0.86;
		}
	}
	/*
	 * La Conservera: una fábrica alicatada, de acero y hojalata. De noche la alumbran tres fluorescentes que lo ponen todo verdoso, y
	 * es la sala más clara de la ciudad; de día están apagados y la luz entra por el portón y los ventanales, abiertos al muelle.
	 */
	.nave-cerca {
		stop-color: light-dark(#f6f1e2, #7f9f80);
	}
	.nave-media {
		stop-color: light-dark(#e6e6d9, #3f6457);
	}
	.nave-lejos {
		stop-color: light-dark(#c3cfca, #14302d);
	}
	.hastial {
		fill: light-dark(#d9f0f6, #0f2b33);
	}
	.techumbre {
		fill: light-dark(#7f979a, #0d2426);
	}
	.alicatado {
		fill: light-dark(rgb(255 255 255 / 0.62), rgb(212 255 208 / 0.2));
	}
	.juntas-de-alicatado {
		fill: none;
		stroke: light-dark(rgb(86 132 134 / 0.26), rgb(8 34 30 / 0.36));
		stroke-width: 2.5;
	}
	.cenefa {
		fill: light-dark(#5a9ba3, #27665f);
	}
	.claro-de-nave {
		fill: light-dark(#d3eef7, rgb(28 66 92 / 0.45));
	}
	.mastiles {
		fill: none;
		stroke: light-dark(#93b4bd, #0c2229);
		stroke-width: 3;
	}
	.emplomado.de-nave {
		stroke: light-dark(#7f979a, #1a3f3b);
		stroke-width: 4;
	}
	.marco-de-nave {
		fill: none;
		stroke: light-dark(#f4f2e6, #9dbd9c);
		stroke-width: 8;
	}
	.viga-de-nave {
		fill: light-dark(#9db0b0, #24504a);
	}
	.bahia {
		fill: light-dark(#5fa9bb, #14424f);
	}
	.jarcia {
		fill: none;
		stroke: light-dark(#5d7077, #0a1c21);
		stroke-width: 2;
	}
	.palo {
		fill: none;
		stroke: light-dark(#8a5c3c, #7a5637);
		stroke-width: 6;
		stroke-linecap: round;
	}
	/* El rojo de la pintura de barco, que en el muelle sirve para todo. */
	.minio,
	.caldera {
		fill: light-dark(#bd5638, #8f3d2a);
	}
	.caldera.clara {
		fill: light-dark(#d47a58, #b0543a);
	}
	.cinchos {
		fill: none;
		stroke: light-dark(#8e3d28, #5c261b);
		stroke-width: 9;
	}
	.remaches {
		fill: none;
		stroke: light-dark(#e09a7c, #d08262);
		stroke-width: 4.5;
		stroke-linecap: round;
		stroke-dasharray: 0 14.800;
	}
	.fogon {
		fill: light-dark(#5b2f22, #ff9a3c);
	}
	.muelle-de-tablas {
		fill: light-dark(#a88f78, #4b4133);
	}
	.hoja-de-porton {
		fill: light-dark(#4f93a0, #2a6470);
	}
	.suelo-de-nave {
		fill: light-dark(#b3bfb9, #1b3b36);
	}
	.juntas-de-nave {
		fill: none;
		stroke: light-dark(rgb(60 88 86 / 0.26), rgb(5 20 18 / 0.46));
		stroke-width: 2.5;
	}
	.tuberia {
		fill: none;
		stroke: light-dark(#8d9fa1, #55786d);
		stroke-width: 14;
	}
	.brillo-de-tuberia {
		fill: none;
		stroke: light-dark(#dde6e5, #a5c9b1);
		stroke-width: 3;
	}
	.brida {
		fill: light-dark(#66797c, #2c4a44);
	}
	.volante {
		fill: none;
		stroke: light-dark(#a6414b, #c24b52);
		stroke-width: 6;
	}
	.inox {
		fill: light-dark(#a3b4b6, #5f8478);
	}
	.inox.clara {
		fill: light-dark(#e3ebea, #b4d6bb);
	}
	.inox.oscuro {
		fill: light-dark(#66797c, #2c4a44);
	}
	.rodillos {
		fill: none;
		stroke: light-dark(#5b6e71, #23403a);
		stroke-width: 7;
		stroke-linecap: round;
		stroke-dasharray: 0 22;
	}
	.goma {
		fill: light-dark(#3c4b4e, #0e1f1d);
	}
	.goma.clara {
		fill: light-dark(#6a7c7f, #2d4a45);
	}
	.hojalata {
		fill: light-dark(#bccacc, #9dbaa9);
	}
	.tapa-de-lata {
		fill: light-dark(#f3f7f6, #dcf3d9);
		stroke: light-dark(#8a9c9f, #56786b);
		stroke-width: 2;
	}
	.cantos-de-lata {
		fill: none;
		stroke: light-dark(#8a9c9f, #6b9080);
		stroke-width: 2.5;
	}
	.etiqueta.atun {
		fill: light-dark(#b8404f, #b73d49);
	}
	.etiqueta.sardina {
		fill: light-dark(#dea62c, #dba632);
	}
	.etiqueta.bonito {
		fill: light-dark(#3b6ea5, #34689e);
	}
	.vueltas-de-papel {
		fill: none;
		stroke: light-dark(#cdbf97, #c4ae78);
		stroke-width: 2;
	}
	.reflector {
		fill: light-dark(#dfe7e4, #6c9484);
	}
	.tubo-de-luz {
		fill: none;
		stroke: light-dark(#f8faf3, #a5c6a6);
		stroke-width: 7;
		stroke-linecap: round;
	}
	.tubo-de-luz.encendido {
		stroke: light-dark(transparent, #f3ffe6);
	}
	.mojado-de-luz {
		opacity: 0.55;
	}
	.verdor {
		stop-color: light-dark(rgb(214 255 190 / 0), rgb(206 255 178 / 0.5));
	}
	.medio-verdor {
		stop-color: light-dark(rgb(214 255 190 / 0), rgb(196 255 176 / 0.17));
	}
	.fin-verdor {
		stop-color: light-dark(rgb(214 255 190 / 0), rgb(196 255 176 / 0));
	}
	.esquina {
		stop-color: light-dark(rgb(40 74 78 / 0.2), rgb(3 16 16 / 0.62));
	}
	.fin-esquina {
		stop-color: light-dark(rgb(40 74 78 / 0), rgb(3 16 16 / 0));
	}
	.escape {
		fill: light-dark(rgb(255 255 255 / 0.8), rgb(230 255 224 / 0.36));
	}
	.gato {
		fill: light-dark(#38474a, #0b1a19);
	}
	.ojos-de-gato {
		fill: none;
		stroke: light-dark(#e3b23f, #f1d467);
		stroke-width: 5;
		stroke-linecap: round;
	}
	/*
	 * Las cintas avanzan una lata cada tres segundos, en cuatro tirones, y se paran, que es como trabajan las de verdad. La de las
	 * etiquetas cuenta además tres turnos, uno por color, y así la vuelta no se nota. La válvula suelta un poco de vapor cuando ya no
	 * puede más, y a un fluorescente, muy de vez en cuando, le falla el cebador: un solo bajón, sin destellos. Todo a golpes sueltos:
	 * la página no se repinta sin parar. Como el fuego de la fragua, solo con las animaciones completas.
	 */
	.indexa {
		--salto: 66px;
	}
	.indexa.del-techo {
		--salto: -56px;
	}
	:global(:root[data-movimiento='completo']) .indexa {
		animation: indexar 3s step-end infinite;
	}
	:global(:root[data-movimiento='completo']) .por-colores {
		animation:
			indexar 3s step-end infinite,
			contar 9s steps(3) infinite;
	}
	:global(:root[data-movimiento='completo']) .parpadea {
		animation: flaquear 26s step-end infinite;
	}
	.escape path {
		transform-box: fill-box;
		transform-origin: 0 100%;
	}
	:global(:root[data-movimiento='completo']) .escape path {
		animation: bufar 13s step-end infinite;
	}
	:global(:root[data-movimiento='completo']) .escape path:nth-child(2) {
		animation-delay: 0.4s;
	}
	:global(:root[data-movimiento='completo']) .escape path:nth-child(3) {
		animation-delay: 0.8s;
	}
	@keyframes indexar {
		0% {
			transform: none;
		}
		84% {
			transform: translateX(calc(var(--salto) * 0.22));
		}
		88% {
			transform: translateX(calc(var(--salto) * 0.52));
		}
		92% {
			transform: translateX(calc(var(--salto) * 0.84));
		}
		96% {
			transform: translateX(var(--salto));
		}
	}
	@keyframes contar {
		to {
			translate: 198px;
		}
	}
	@keyframes flaquear {
		0%,
		63% {
			opacity: 1;
		}
		62% {
			opacity: 0.6;
		}
	}
	@keyframes bufar {
		0%,
		44% {
			transform: scale(0.6);
			opacity: 0.6;
		}
		3%,
		47% {
			transform: scale(0.85);
			opacity: 1;
		}
		7%,
		52% {
			transform: none;
			opacity: 1;
		}
		13%,
		59% {
			transform: translate(6px, -6px) scale(1.06);
			opacity: 0.7;
		}
		19%,
		66% {
			transform: translate(12px, -12px) scale(1.12);
			opacity: 0.35;
		}
		25%,
		73% {
			opacity: 0;
		}
	}
	/*
	 * El Banco Central, en tres sitios. Comparten el dibujo de la pared, el mármol y la luz, y cada uno les pone sus colores. El
	 * vestíbulo es de mármol frío: de noche solo quedan las luces de emergencia, rojas, y lo que sale por los pestillos; de día lo baña
	 * el lucernario. Dentro de la cámara no entra el sol: siempre está encendido el flexo. En la nueva, amanece.
	 */
	.banco {
		--muro-cerca: light-dark(#f3f1e6, #46524f);
		--muro-medio: light-dark(#dfe7e0, #202e30);
		--muro-lejos: light-dark(#c5d2cc, #0e191c);
		--marmol: light-dark(#dde5de, #25353a);
		--pulido: light-dark(#fdfcf6, #5e6f6e);
		--hondo: light-dark(#b3c4bc, #15242a);
		--estria: light-dark(#cbd7d0, #45575a);
	}
	.banco.camara {
		--muro-cerca: light-dark(#cdccbd, #7d725b);
		--muro-medio: light-dark(#94a3a2, #35423f);
		--muro-lejos: light-dark(#6c7e82, #0f191b);
		--lumbre: light-dark(rgb(255 243 210 / 0.6), rgb(255 214 146 / 0.5));
	}
	.banco.epilogo {
		--muro-cerca: light-dark(#fff4df, #6a5866);
		--muro-medio: light-dark(#f4e4cb, #403749);
		--muro-lejos: light-dark(#dccab0, #211e2e);
		--marmol: light-dark(#efe3ce, #4a4052);
		--pulido: light-dark(#fffaf0, #927b84);
		--hondo: light-dark(#d2c2aa, #2e2839);
		--estria: light-dark(#e3d5bd, #71606b);
		--lumbre: light-dark(rgb(255 238 178 / 0.9), rgb(255 146 84 / 0.8));
	}
	.banco .marmol {
		fill: var(--marmol);
	}
	.banco .marmol.pulido {
		fill: var(--pulido);
	}
	.banco .marmol.hondo {
		fill: var(--hondo);
	}
	.banco :is(.estrias, .vetas) {
		stroke: var(--estria);
	}
	.suelo-de-marmol {
		fill: var(--hondo);
	}
	.tras-la-reja {
		fill: light-dark(#8fa79d, #0c1a1c);
	}
	.banco .estantes {
		fill: light-dark(#b9a27c, #2c3532);
	}
	.roja {
		stop-color: light-dark(rgb(255 96 56 / 0), rgb(255 96 56 / 0.7));
	}
	.media-roja {
		stop-color: light-dark(rgb(255 96 56 / 0), rgb(255 96 56 / 0.24));
	}
	.fin-roja {
		stop-color: rgb(255 96 56 / 0);
	}
	.lampara-roja {
		fill: light-dark(#a6414b, #ff7a4d);
	}
	/* La puerta. Los metales son los de la caja (`materiales.css`); la nueva es de acero pulido. */
	.redonda.nueva {
		--chapa-luz: light-dark(#ffffff, #f0dcd2);
		--chapa: light-dark(#c3d0d3, #a5a0ae);
		--chapa-sombra: light-dark(#86989d, #5a566a);
		--esmalte: light-dark(#a6414b, #b8404f);
	}
	.caida {
		fill: rgb(6 18 16 / 0.32);
	}
	.remaches-de-puerta {
		fill: none;
		stroke: var(--chapa-luz);
		stroke-width: 7;
		stroke-linecap: round;
		stroke-dasharray: 0 2;
	}
	.ranura {
		fill: var(--hueco);
	}
	.cajetin {
		fill: var(--chapa-sombra);
		stroke: rgb(0 0 0 / 0.4);
	}
	.cerradero {
		fill: var(--hueco);
	}
	.cerradero.retirado {
		fill: color-mix(in oklab, var(--luz-sodio), white 58%);
		stroke: color-mix(in srgb, var(--luz-sodio) 40%, transparent);
		stroke-width: 8;
	}
	.canto-de-laton {
		stroke: var(--metal-sombra);
		stroke-width: 2;
	}
	.pan-de-oro {
		fill: var(--pan-de-oro);
	}
	.anillo-de-esmalte {
		fill: none;
		stroke: var(--esmalte, var(--cardenillo));
		stroke-width: 12;
	}
	.marfil-de-esfera {
		fill: var(--marfil-esfera);
	}
	.marcas {
		fill: none;
		stroke: var(--tinta-esfera);
		stroke-width: 15;
		stroke-dasharray: 0.8 4.200;
		stroke-dashoffset: 25.400;
	}
	.cifra-de-puerta {
		fill: var(--tinta-esfera);
		font-size: 36px;
	}
	/* La cámara, por dentro: chapa remachada, que da la vuelta. */
	.camara .halo {
		stop-color: light-dark(rgb(255 246 214 / 0.7), rgb(246 198 107 / 0.55));
	}
	.camara .luz {
		fill: light-dark(rgb(255 246 214 / 0.42), rgb(255 226 160 / 0.32));
	}
	.juntas-de-chapa,
	.cincho {
		fill: none;
		stroke: light-dark(rgb(44 64 68 / 0.3), rgb(4 12 14 / 0.42));
		stroke-width: 3;
	}
	.cincho {
		stroke-width: 34;
		stroke: light-dark(rgb(44 64 68 / 0.17), rgb(4 12 14 / 0.3));
	}
	.remaches-de-chapa {
		fill: none;
		stroke: light-dark(rgb(255 255 255 / 0.5), rgb(255 226 170 / 0.24));
		stroke-width: 5;
		stroke-linecap: round;
		stroke-dasharray: 0 23;
	}
	.techo-de-acero {
		fill: light-dark(#52656a, #0a1214);
	}
	.suelo-de-acero {
		fill: light-dark(#6e8084, #172224);
	}
	.aro-de-puerta {
		fill: light-dark(#5f7479, #223134);
	}
	.entra {
		stop-color: light-dark(rgb(255 251 226 / 0.62), rgb(255 110 70 / 0.14));
	}
	.fin-entra {
		stop-color: light-dark(rgb(255 251 226 / 0), rgb(255 110 70 / 0));
	}
	.rendijas-del-aire {
		fill: none;
		stroke: light-dark(#33454a, #070d0f);
		stroke-width: 4;
		stroke-linecap: round;
	}
	.arco-de-candado,
	.mangos {
		fill: none;
		stroke: light-dark(#dfe6e4, #9fb0ae);
		stroke-width: 5;
	}
	.mangos {
		stroke: light-dark(#a6414b, #b8404f);
		stroke-width: 6;
		stroke-linecap: round;
	}
	.tornillos.dorados {
		stroke: light-dark(#a47c1e, #d9a93f);
	}
	.contorno-de-tablero {
		fill: none;
		stroke: light-dark(#c2a98e, #705640);
		stroke-width: 6;
	}
	.cantos-de-libro {
		fill: none;
		stroke: light-dark(#cdbf97, #b99f62);
		stroke-width: 4;
	}
	/* El amanecer. */
	.alba-alta {
		stop-color: light-dark(#9ccbe0, #16204a);
	}
	.alba-media {
		stop-color: light-dark(#fbe3c2, #6f4a78);
	}
	.alba-baja {
		stop-color: light-dark(#ffc988, #f2895a);
	}
	.sol-naciente {
		fill: light-dark(#fffdf0, transparent);
	}
	.nubes {
		fill: none;
		stroke: light-dark(#fffaf0, #a2647e);
		stroke-width: 7;
		stroke-linecap: round;
	}
	.ciudad .lejos {
		fill: light-dark(#c79f92, #3c2f58);
	}
	.ciudad .medio {
		fill: light-dark(#8e7a82, #1f1c38);
	}
	.emplomado.del-alba {
		stroke: light-dark(#8a7468, #2a2235);
		stroke-width: 5;
	}
	.marco-del-alba {
		fill: none;
		stroke: var(--pulido);
		stroke-width: 14;
	}
	.sol-en-el-suelo {
		fill: light-dark(rgb(255 236 170 / 0.6), rgb(255 150 90 / 0.16));
	}
	.escalera {
		fill: none;
		stroke: light-dark(#a87a4c, #b07f52);
		stroke-width: 6;
		stroke-linecap: round;
	}
	.asa-de-caja {
		fill: none;
		stroke: light-dark(#40605a, #12302a);
		stroke-width: 5;
	}
	.destello {
		fill: #fff;
		transform-box: fill-box;
		transform-origin: 50% 50%;
	}
	/*
	 * Las luces de emergencia flaquean muy de vez en cuando, y la puerta nueva da algún destello. A golpes sueltos, como todo lo demás,
	 * y solo con las animaciones completas.
	 */
	:global(:root[data-movimiento='completo']) .de-emergencia {
		animation: fallar 19s step-end infinite;
	}
	:global(:root[data-movimiento='completo']) .destello {
		animation: brillar 9s step-end infinite;
	}
	:global(:root[data-movimiento='completo']) .destello.tardio {
		animation-delay: 4s;
	}
	@keyframes brillar {
		0%,
		8% {
			transform: scale(0.5);
		}
		3% {
			transform: none;
		}
		11% {
			transform: scale(0);
		}
		97% {
			transform: scale(0.25);
		}
	}
	/* De noche, la luz de los escaparates en la acera; a mediodía, la sombra corta de toldos, rótulos y cornisas. */
	.luz {
		fill: light-dark(transparent, rgb(246 198 107 / 0.2));
	}
	.mediodia {
		fill: light-dark(rgb(20 48 41 / 0.2), transparent);
	}
	.halo {
		stop-color: light-dark(rgb(255 255 255 / 0.35), rgb(246 198 107 / 0.55));
	}
	/* Los escaparates solo alumbran de noche. */
	.escaparate {
		stop-color: light-dark(rgb(255 255 255 / 0), rgb(246 198 107 / 0.55));
	}
	.halo-fin {
		stop-color: light-dark(rgb(255 255 255 / 0), rgb(246 198 107 / 0));
	}
	/* «Fondos ilustrados: Sencillos» (Ajustes, Aspecto): queda el esmalte liso. */
	:global(:root[data-fondos='sencillos']) svg {
		display: none;
	}
	:global(:root[data-contraste='alto']) svg {
		opacity: 0.35;
	}
</style>
