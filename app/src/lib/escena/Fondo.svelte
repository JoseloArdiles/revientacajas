<script lang="ts">
	// El sitio donde pasa una escena (F00 a F07), dibujado como un decorado: el cielo, lo de lejos, lo de en medio y
	// lo de delante. De noche lo encienden las farolas; de día entra la luz por los cristales. Los que aún no tienen
	// el suyo enseñan la ciudad.
	//
	// Es un adorno: nada de lo que hay que saber está solo aquí.
	import type { Parada } from '#lib/nucleo/motor.ts';

	interface Propiedades {
		parada: Parada;
		/** En el Archivo Municipal, la sala: con `p06b`, la de recortes; si no, la de las ventanillas. */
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
	<path class="acero" d="M-9 22-1 34 6 92 0 98-7 38ZM9 22 1 34-6 92 0 98 7 38Z" />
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

<svg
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
			<stop class={['halo', { escaparate: [3, 4, 5, 6, 7].includes(Number(parada)) }]} offset="0" />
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
		<path class="cordon" d="M480 400Q560 452 640 400 720 452 800 400" />
		{#each [480, 640, 800] as x (x)}
			<path class="oro" d="M{x - 3} 398H{x + 3}V462H{x - 3}ZM{x - 7} 396A7 7 0 1 1 {x + 7} 396ZM{x - 18} 468C{x - 18} 460 {x + 18} 460 {x + 18} 468Z" />
		{/each}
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
	{:else}
		<!-- La ciudad, con la cúpula del Banco Central al fondo. -->
		{@render tejados()}
		<path class="medio" d="M430 520V300H480C480 240 530 206 594 200V180H606V200C670 206 720 240 720 300H770V520Z" />
		<path class="claro" d="M430 300H770V312H430Z" />
		<path class="tirante grueso" d={serie(8).map((i) => `M${462 + i * 39} 330V440`).join('')} />
		<path class="cerca" d="M0 520V330H140V290H290V360H360V520ZM860 520V350H930V300H1060V270H1200V520Z" />
		{#each [30, 80, 180, 236, 960, 1010, 1100, 1150] as x, i (x)}
			<rect class={i % 3 === 1 ? 'hueco' : 'ventana'} {x} y={360 + (i % 2) * 40} width="22" height="34" rx="2" />
		{/each}
		<path class="anden" d="M0 460H1200V520H0Z" />
		{#each [330, 890] as x (x)}
			<path class="hierro" d="M{x - 3} 250H{x + 3}V460H{x - 3}ZM{x - 12} 236H{x + 12}L{x + 7} 262H{x - 7}Z" />
			{@render farola(x, 248, 150)}
		{/each}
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
	.acero {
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
