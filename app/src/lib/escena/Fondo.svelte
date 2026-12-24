<script lang="ts">
	// El sitio donde pasa una escena (F00 a F05), dibujado como un decorado: el cielo, lo de lejos, lo de en medio y
	// lo de delante. De noche lo encienden las farolas; de día entra la luz por los cristales. Los que aún no tienen
	// el suyo enseñan la ciudad.
	//
	// Es un adorno: nada de lo que hay que saber está solo aquí.
	import type { Parada } from '#lib/nucleo/motor.ts';

	interface Propiedades {
		parada: Parada;
		/** En una franja se ve el centro del decorado; si no, se recorta por arriba y el suelo queda siempre a la vista. */
		franja?: boolean;
	}

	let { parada, franja = false }: Propiedades = $props();

	const id = $props.id();
	const serie = (n: number) => Array.from({ length: n }, (_, i) => i);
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
			<stop class={['halo', { escaparate: [3, 4, 5].includes(Number(parada)) }]} offset="0" />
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
