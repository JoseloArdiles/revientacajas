<script lang="ts">
	// El sitio donde pasa una escena (F00 a F02), dibujado como un decorado: el cielo, lo de lejos, lo de en medio y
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
			<stop class="halo" offset="0" />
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
	.halo {
		stop-color: light-dark(rgb(255 255 255 / 0.35), rgb(246 198 107 / 0.55));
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
