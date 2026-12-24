<script lang="ts">
	// El sitio donde pasa una escena (F00 a F03), dibujado como un decorado: el cielo, lo de lejos, lo de en medio y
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
			<stop class={['halo', { escaparate: parada === 3 }]} offset="0" />
			<stop class="halo-fin" offset="1" />
		</radialGradient>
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
