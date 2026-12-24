<script lang="ts">
	// Los bustos de la banda (ART-P01 a P06): «retrato de rotulista». Formas planas, una sola línea de contorno en
	// tinta y luz en dos tonos: a la izquierda la farola (o la ventana, de día) y a la derecha, la sombra.
	//
	// Es un adorno: quien lo usa escribe al lado el nombre.
	import type { Personaje } from '#lib/nucleo/motor.ts';
	import type { Gesto } from './gestos.ts';
	import Rasgos from './Rasgos.svelte';

	interface Props {
		quien: Personaje;
		gesto?: Gesto;
		/** Solo la cabeza, para un medallón. */
		cabeza?: boolean;
	}

	let { quien, gesto = 'neutral', cabeza = false }: Props = $props();
</script>

<svg viewBox={cabeza ? '38 26 124 124' : '0 0 200 240'} aria-hidden="true" focusable="false">
	{#if quien === 'Jefe'}
		<!-- El abrigo verde botella, con sus solapas, y el pañuelo de latón. -->
		<path class="t" fill="#1F4A3E" d="M14 240C16 196 34 178 70 168L100 176 130 168C166 178 184 196 186 240Z" />
		<path class="t" fill="#F0E6CF" d="M80 164 100 200 120 164 112 156H88Z" />
		<path class="t" fill="#D9A93F" d="M88 170 100 178 112 170 108 196 100 204 92 196Z" />
		<path class="t" fill="#2B6354" d="M78 162 60 178 78 194 66 202 96 238 98 206Z" />
		<path class="t" fill="#2B6354" d="M122 162 140 178 122 194 134 202 104 238 102 206Z" />
		<path class="t" fill="#C98F6B" d="M84 138H116V162Q100 176 84 162Z" />
		<!-- La cara. -->
		<path class="t" fill="#DDA57E" d="M66 88C66 62 80 52 100 52S134 62 134 88C134 122 120 150 100 150S66 122 66 88Z" />
		<path class="s" d="M100 52C120 52 134 62 134 88 134 122 120 150 100 150 116 130 120 108 118 84 116 66 110 56 100 52Z" />
		<path class="t" fill="#DDA57E" d="M66 92C56 88 56 108 67 110M134 92C144 88 144 108 133 110" />
		<!-- Las patillas y el pelo gris. -->
		<path class="t" fill="#D8D3C4" d="M64 74C62 88 64 104 70 116L74 98 72 76ZM136 74C138 88 136 104 130 116L126 98 128 76Z" />
		<Rasgos {gesto} y={100} ceja="#EFEADC" grosor={5.5} sinBoca={gesto !== 'contento' && gesto !== 'sorprendido'} boca={32} />
		<path class="l" d="M78 111Q83 114 88 112M112 112Q117 114 122 111" />
		<!-- El bigote sigue el gesto: con pena, cae. -->
		<path
			class="t"
			fill="#E4DFD1"
			d={gesto === 'contento'
				? 'M100 119C90 112 76 116 70 108 74 126 90 130 100 125 110 130 126 126 130 108 124 116 110 112 100 119Z'
				: gesto === 'preocupado' || gesto === 'serio'
					? 'M100 118C90 113 80 120 73 132 84 134 94 131 100 126 106 131 116 134 127 132 120 120 110 113 100 118Z'
					: 'M100 118C90 112 78 118 70 124 82 132 94 130 100 125 106 130 118 132 130 124 122 118 110 112 100 118Z'}
		/>
		<!-- El sombrero, con su cinta. -->
		<path class="t" fill="#173C32" d="M66 62C62 26 80 20 100 28 120 20 138 26 134 62Z" />
		<path fill="#D9A93F" d="M66 52Q100 62 134 52V63Q100 72 66 63Z" />
		<path class="s" d="M112 24C130 22 137 34 134 62 128 65 120 66 114 67Z" />
		<path class="t" fill="#1F4A3E" d="M44 66C60 60 80 66 100 66S140 60 156 66C150 78 126 80 100 80S50 78 44 66Z" />
		<!-- El bastón, con el puño en forma de llave, y el guante. -->
		<path class="t" fill="#5A3A22" d="M160 178H168V240H160Z" />
		<path class="t" fill="#D9A93F" fill-rule="evenodd" d="M164 134A17 17 0 1 0 164 168 17 17 0 0 0 164 134ZM164 143A8 8 0 1 1 164 159 8 8 0 0 1 164 143Z" />
		<path class="t" fill="#D9A93F" d="M160 167H168V180H178V186H160Z" />
		<path class="t" fill="#3A2A22" d="M148 198C148 188 178 186 180 198L180 214C178 224 150 224 148 214Z" />
		<path class="l" d="M156 192V206M164 191V207M172 192V206" />
	{:else if quien === 'Reme'}
		<!-- El moño y el pelo, detrás. -->
		<circle class="t" cx="118" cy="38" r="17" fill="#4A2A1E" />
		<path class="t" fill="#4A2A1E" d="M60 96C54 58 72 40 102 40S148 60 140 98C144 118 138 134 128 142H72C60 132 56 116 60 96Z" />
		<!-- El mono azul telégrafo, sobre la camisa. -->
		<path class="t" fill="#F0E6CF" d="M22 240C24 200 42 182 74 172H126C158 182 176 200 178 240Z" />
		<path class="t" fill="#2F6C93" d="M66 240V206H134V240ZM62 178 76 174 80 208H68ZM138 178 124 174 120 208H132Z" />
		<circle class="t" cx="74" cy="212" r="4.5" fill="#D9A93F" />
		<circle class="t" cx="126" cy="212" r="4.5" fill="#D9A93F" />
		<path class="t" fill="#265A7B" d="M84 220H116V240H84Z" />
		<path class="t" fill="#B97F5C" d="M86 138H114V164Q100 178 86 164Z" />
		<path class="t" fill="#F0E6CF" d="M84 162 100 180 88 192 72 172ZM116 162 100 180 112 192 128 172Z" />
		<!-- Los auriculares de telegrafista, al cuello. -->
		<path class="g" d="M66 176C74 200 126 200 134 176" stroke="#0C1F1A" stroke-width="10" />
		<path class="g" d="M66 176C74 200 126 200 134 176" stroke="#D9A93F" stroke-width="5" />
		<rect class="t" x="54" y="160" width="20" height="28" rx="8" fill="#2B2622" />
		<rect class="t" x="126" y="160" width="20" height="28" rx="8" fill="#2B2622" />
		<!-- La cara. -->
		<path class="t" fill="#CE946F" d="M68 90C68 66 80 54 100 54S132 66 132 90C132 122 118 148 100 148S68 122 68 90Z" />
		<path class="s" d="M100 54C122 54 132 66 132 90 132 122 118 148 100 148 114 130 119 108 117 86 115 68 110 58 100 54Z" />
		<path class="c" d="M75 112a7 5 0 1 0 14 0a7 5 0 1 0-14 0ZM111 112a7 5 0 1 0 14 0a7 5 0 1 0-14 0Z" />
		<Rasgos {gesto} y={97} ceja="#3A2016" grosor={3.6} boca={32} />
		<!-- El flequillo. -->
		<path class="t" fill="#5B3526" d="M64 92C62 62 78 46 102 46 126 46 140 62 137 92 130 82 126 74 122 66 108 78 84 80 70 78 67 82 65 87 64 92Z" />
		<path class="g" d="M78 66C88 66 104 62 114 54" stroke="#8A5A42" stroke-width="2.4" />
		<!-- Las gafas y el lápiz en la oreja. -->
		<circle class="v" cx="84" cy="97" r="14" />
		<circle class="v" cx="116" cy="97" r="14" />
		<path class="g" d="M98 95Q100 92 102 95M70 94 63 90M130 94 137 90" stroke="#D9A93F" stroke-width="3.4" />
		<path class="t" fill="#E3B341" d="M128 84 158 62 162 67 132 90Z" />
		<path class="t" fill="#F0E6CF" d="M158 62 168 58 162 67Z" />
	{:else if quien === 'Tuerto'}
		<!-- La camisa y el chaleco de los mil bolsillos. -->
		<path class="t" fill="#CFC3A4" d="M20 240C22 200 40 182 74 172H126C160 182 178 200 180 240Z" />
		<path class="t" fill="#8B2A36" d="M50 240C46 210 52 188 72 174L96 214V240ZM150 240C154 210 148 188 128 174L104 214V240Z" />
		<path class="t" fill="#6E1F2A" d="M58 214H84V232H58ZM116 214H142V232H116ZM62 194H78V206H62ZM122 194H138V206H122Z" />
		<path class="l" d="M58 220H84M116 220H142M62 199H78M122 199H138" />
		<path class="t" fill="#C08B63" d="M84 140H116V164Q100 184 84 164Z" />
		<!-- La cara, flaca, y el pelo revuelto a los lados. -->
		<path class="t" fill="#6B5B4B" d="M62 100C50 98 48 84 56 78 48 70 58 60 66 62L74 104ZM138 100C150 98 152 84 144 78 152 70 142 60 134 62L126 104Z" />
		<path class="t" fill="#D9A277" d="M68 84C68 58 82 46 100 46S132 58 132 84C132 116 118 152 100 152S68 116 68 84Z" />
		<path class="s" d="M100 46C120 46 132 58 132 84 132 116 118 152 100 152 113 132 118 108 116 82 114 62 110 50 100 46Z" />
		<path class="g" d="M84 56C92 52 104 52 112 56M88 63C95 60 104 60 110 63" stroke="#9A6A48" stroke-width="2" />
		<path fill="#6B5B4B" opacity=".55" d="M72 114C76 134 88 150 100 151 112 150 124 134 128 114 120 124 112 124 100 121 88 124 80 124 72 114Z" />
		<Rasgos {gesto} y={94} ceja="#4F4236" grosor={5} boca={36} tapado="izquierdo" />
		<path class="t" fill="#6B5B4B" d="M94 142Q100 146 106 142L100 160Z" />
		<!-- El parche y la lupa de joyero. -->
		<path class="g" d="M66 70 134 104" stroke="#0C1F1A" stroke-width="4" />
		<path class="t" fill="#241A17" d="M72 86C80 82 92 86 97 92 95 104 88 110 82 109 75 107 72 98 72 86Z" />
		<circle cx="116" cy="94" r="14.5" fill="none" stroke="#0C1F1A" stroke-width="7.5" />
		<circle cx="116" cy="94" r="14.5" fill="none" stroke="#D9A93F" stroke-width="3.6" />
		<path class="g" d="M130 90 140 84" stroke="#0C1F1A" stroke-width="7" />
		<path class="g" d="M130 90 139 85" stroke="#D9A93F" stroke-width="3" />
	{:else if quien === 'Palanca'}
		<!-- La palanqueta, al hombro y con sus manchas de óxido. -->
		<path class="g" d="M176 232 158 92C156 78 172 72 180 82" stroke="#0C1F1A" stroke-width="15" />
		<path class="g" d="M176 232 158 92C156 78 172 72 180 82" stroke="#7C8785" stroke-width="9.5" />
		<path class="g" d="M174 214 170 184M163 128 161 112" stroke="#B5562E" stroke-width="9.5" />
		<!-- La chaqueta de cuadros y los tirantes. -->
		<path class="t" fill="#A65230" d="M4 240C6 196 28 176 70 166H130C172 176 194 196 196 240Z" />
		<path class="g" d="M34 188V240M52 178V240M148 178V240M166 188V240M10 214H78M122 214H190M22 194H70M130 194H178" stroke="#7A3820" stroke-width="3.4" />
		<path class="t" fill="#E9DDC2" d="M72 166 100 176 128 166 118 240H82Z" />
		<path class="t" fill="#2B2622" d="M80 172 90 175 94 240H82ZM120 172 110 175 106 240H118Z" />
		<path class="t" fill="#B47A58" d="M76 136H124V166Q100 184 76 166Z" />
		<!-- La cara, con mandíbula para repartir. -->
		<path class="t" fill="#D59B76" d="M62 86C62 60 78 50 100 50S138 60 138 86L140 118C138 142 120 154 100 154S62 142 60 118Z" />
		<path class="s" d="M100 50C124 50 138 60 138 86L140 118C138 142 120 154 100 154 118 138 122 112 120 86 118 66 112 54 100 50Z" />
		<path class="t" fill="#D59B76" d="M61 92C50 88 50 110 61 112M139 92C150 88 150 110 139 112" />
		<path fill="#6A3B22" opacity=".4" d="M61 118C64 142 82 154 100 154S136 142 139 118C130 132 118 128 100 128S70 132 61 118Z" />
		<Rasgos {gesto} y={104} abre={17} ceja="#4A2A18" grosor={6.5} boca={33} />
		<path class="g" d="M120 112 129 106M122 117 131 111" stroke="#F0E6CF" stroke-width="2.6" />
		<!-- La gorra. -->
		<path class="t" fill="#5F5146" d="M56 74C50 44 74 34 104 36 136 34 150 50 146 72 120 62 82 62 56 74Z" />
		<path class="s" d="M112 36C138 36 150 50 146 72 138 68 128 66 118 65Z" />
		<path class="t" fill="#4B4037" d="M52 78C74 62 124 62 142 74 122 84 80 86 52 78Z" />
		<circle class="t" cx="102" cy="37" r="4" fill="#4B4037" />
	{:else if quien === 'Montero'}
		<!-- La gabardina, con las solapas levantadas. -->
		<path class="t" fill="#5E7486" d="M18 240C20 198 38 180 72 170H128C162 180 180 198 182 240Z" />
		<path class="t" fill="#F0E6CF" d="M84 168 100 188 116 168 112 240H88Z" />
		<path class="t" fill="#25303A" d="M94 184H106L110 230 100 240 90 230Z" />
		<path class="t" fill="#73899B" d="M80 150 60 164 70 206 94 232 90 190ZM120 150 140 164 130 206 106 232 110 190Z" />
		<!-- La placa. -->
		<path class="t" fill="#D9A93F" d="M142 200 150 196 158 200V210Q156 218 150 221 144 218 142 210Z" />
		<path class="l" d="M150 202V213M145 207H155" />
		<path class="t" fill="#A8714F" d="M86 138H114V166Q100 180 86 166Z" />
		<!-- La melena corta y la cara. -->
		<path class="t" fill="#1F1B1E" d="M62 72C56 96 60 122 70 136H84V80ZM138 72C144 96 140 122 130 136H116V80Z" />
		<path class="t" fill="#C48D68" d="M70 86C70 64 82 54 100 54S130 64 130 86C130 120 116 150 100 150S70 120 70 86Z" />
		<path class="s" d="M100 54C120 54 130 64 130 86 130 120 116 150 100 150 113 130 117 106 115 84 113 66 109 56 100 54Z" />
		<Rasgos {gesto} y={103} ceja="#1F1B1E" grosor={3.8} boca={29} />
		<!-- El sombrero. -->
		<path class="t" fill="#4C6070" d="M66 66C62 34 78 24 98 32 118 22 138 32 134 66Z" />
		<path fill="#25303A" d="M66 56Q100 66 134 56V67Q100 76 66 67Z" />
		<path class="s" d="M112 27C130 26 137 38 134 66 128 69 120 70 114 71Z" />
		<path class="t" fill="#5E7486" d="M40 72C58 62 80 70 100 70S142 62 160 72C150 86 126 84 100 84S50 86 40 72Z" />
		<!-- La linterna. -->
		<path class="haz" d="M46 206 0 176V232Z" />
		<path class="t" fill="#2B2622" d="M58 198H84V214H58Z" />
		<path class="t" fill="#D9A93F" d="M46 194 58 198V214L46 218Z" />
		<path class="t" fill="#C48D68" d="M66 194Q74 190 82 194V218Q74 222 66 218Z" />
	{:else}
		<!-- El ventanuco: en el medallón no cabe. -->
		<path class="t ventanuco" fill="#D9A93F" d="M18 240V88C18 40 54 12 100 12S182 40 182 88V240Z" />
		<path class="t ventanuco" fill="#0F2722" d="M32 240V90C32 50 62 26 100 26S168 50 168 90V240Z" />
		<!-- El cuerpo de latón y el cuello de anillos. -->
		<path class="t" fill="#C08F2E" d="M40 240C42 206 58 190 82 182H118C142 190 158 206 160 240Z" />
		<path class="s" d="M100 182H118C142 190 158 206 160 240H124C126 214 118 194 100 182Z" />
		<path class="l" d="M58 214Q100 198 142 214M52 230Q100 214 148 230" />
		<path class="t" fill="#D9A93F" d="M84 150H116V160H84ZM81 160H119V171H81ZM78 171H122V183H78Z" />
		<!-- La cara de porcelana, con su grieta y sus chapetas. -->
		<path class="t" fill="#F6EFDD" d="M66 92C66 64 80 52 100 52S134 64 134 92C134 126 120 154 100 154S66 126 66 92Z" />
		<path class="s" d="M100 52C122 52 134 64 134 92 134 126 120 154 100 154 116 134 121 112 119 88 117 68 111 56 100 52Z" />
		<path class="c" d="M73 116a8 6 0 1 0 16 0a8 6 0 1 0-16 0ZM111 116a8 6 0 1 0 16 0a8 6 0 1 0-16 0Z" />
		<path class="g" d="M124 70 118 78 122 84 116 91" stroke="#A89F88" stroke-width="1.8" />
		<path class="l" d="M88 136V154M112 136V154" />
		<Rasgos {gesto} y={97} ceja="#7A5A10" grosor={3.2} iris="#2F6C93" boca={35} />
		<!-- El pelo pintado, la visera de latón y la pluma. -->
		<path class="t" fill="#7A5A10" d="M64 88C60 56 78 42 100 42S140 56 136 88C132 74 122 66 100 66S68 74 64 88Z" />
		<path class="t" fill="#D9A93F" d="M72 62C82 46 118 46 128 62 118 58 82 58 72 62Z" />
		<circle class="t" cx="65" cy="100" r="7" fill="#D9A93F" />
		<circle class="t" cx="135" cy="100" r="7" fill="#D9A93F" />
		<path class="g" d="M134 236 158 166" stroke="#0C1F1A" stroke-width="7" />
		<path class="g" d="M134 236 158 166" stroke="#D9A93F" stroke-width="3" />
		<path class="t" fill="#F6EFDD" d="M154 178C150 150 160 126 176 114 180 140 174 164 160 180Z" />
		<path class="l" d="M158 174Q162 146 174 120" />
	{/if}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
		height: 100%;
		/* La luz sale de la farola de noche y de la ventana de día. */
		--sombra-de-retrato: rgb(9 45 38 / 0.26);
	}
	:global(:root[data-tema='dia']) svg {
		--sombra-de-retrato: rgb(38 62 84 / 0.18);
	}
	.t {
		stroke: #0c1f1a;
		stroke-width: 2.8;
		stroke-linejoin: round;
	}
	.l {
		fill: none;
		stroke: #0c1f1a;
		stroke-width: 2;
		stroke-linecap: round;
	}
	.g {
		fill: none;
		stroke-linecap: round;
		stroke-linejoin: round;
	}
	.s {
		fill: var(--sombra-de-retrato);
	}
	.c {
		fill: #c4553f;
		opacity: 0.28;
	}
	.v {
		fill: rgb(255 255 255 / 0.16);
		stroke: #d9a93f;
		stroke-width: 3.6;
	}
	.haz {
		fill: var(--luz-sodio);
		opacity: 0.75;
	}
</style>
