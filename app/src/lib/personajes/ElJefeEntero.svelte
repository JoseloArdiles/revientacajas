<script lang="ts">
	// El Jefe, de cuerpo entero (ART-P01, plan 5.6.2): unas seis cabezas y media, con el trazo y las medidas del busto, así
	// que la cabeza es la misma. Se le puede quitar el bastón, y también los guantes.
	//
	// Es un adorno: quien lo usa escribe al lado el nombre.
	import CabezaDelJefe from './CabezaDelJefe.svelte';
	import type { Gesto } from './gestos.ts';
	import './retrato.css';

	interface Props {
		gesto?: Gesto;
		baston?: boolean;
		guantes?: boolean;
	}

	let { gesto = 'neutral', baston = true, guantes = true }: Props = $props();

	const mano = $derived(guantes ? '#3A2A22' : '#DDA57E');
</script>

<svg class="retrato" viewBox="0 0 360 720" aria-hidden="true" focusable="false">
	<ellipse class="s" cx="188" cy="704" rx="140" ry="12" />
	<!-- Los pantalones, con su raya, y los zapatos. -->
	<path class="t" fill="#2C3733" d="M130 560 134 686H174L180 600 186 686H226L230 560Z" />
	<path class="s" d="M180 560H230L226 686H186Z" />
	<path class="l" d="M153 606 154 676M207 606 206 676" />
	<path class="t" fill="#2B2622" d="M134 682H174V706H104C102 694 118 690 134 682ZM226 682H186V706H256C258 694 242 690 226 682Z" />
	<path class="l" d="M104 700H174M186 700H256" />
	<!-- El abrigo, largo hasta media pierna y abierto por abajo. -->
	<path class="t" fill="#143229" d="M150 400H210L218 616H142Z" />
	<path class="t" fill="#1F4A3E" d="M150 182C130 187 118 192 110 202 116 300 104 440 88 612Q134 632 172 620L182 398 190 620Q228 632 272 612C256 440 244 300 250 202 242 192 230 187 210 182L180 192Z" />
	<path class="s" d="M210 182C230 187 242 192 250 202 244 300 256 440 272 612Q228 632 190 620L182 398 196 250Z" />
	<path class="l" d="M182 300V398M100 594Q136 610 172 602M190 602Q226 610 262 594M112 470C108 510 104 550 101 580M248 470C252 510 256 550 259 580" />
	<!-- Los bolsillos, los botones y la cadena del reloj. -->
	<path class="t" fill="#2B6354" d="M112 420 158 426 157 440 110 434ZM248 420 202 426 203 440 250 434Z" />
	<path class="g" d="M196 330Q214 356 236 334" stroke="#0C1F1A" stroke-width="6" />
	<path class="g" d="M196 330Q214 356 236 334" stroke="#D9A93F" stroke-width="2.8" />
	<g fill="#D9A93F">
		<circle class="t" cx="168" cy="318" r="5.5" /><circle class="t" cx="196" cy="318" r="5.5" />
		<circle class="t" cx="168" cy="362" r="5.5" /><circle class="t" cx="196" cy="362" r="5.5" />
	</g>
	<!-- El cuello: la camisa, el pañuelo de latón y las solapas, como en el busto. -->
	<path class="t" fill="#F0E6CF" d="M158 178 180 300 202 178 192 170H168Z" />
	<path class="t" fill="#D9A93F" d="M168 184 180 192 192 184 188 212 180 222 172 212Z" />
	<path class="t" fill="#2B6354" d="M157 176 134 192 154 214 138 224 178 306 180 236Z" />
	<path class="t" fill="#2B6354" d="M203 176 226 192 206 214 222 224 182 306 180 236Z" />
	{#if baston}
		<!-- El bastón, de la mano al suelo, con el puño en forma de llave. -->
		<path class="t" fill="#5A3A22" d="M310 392H319L317 700H312Z" />
		<path class="t" fill="#8A929A" d="M311 688H318V704H311Z" />
		<path class="t" fill="#D9A93F" fill-rule="evenodd" d="M314 326A17 17 0 1 0 314 360 17 17 0 0 0 314 326ZM314 335A8 8 0 1 1 314 351 8 8 0 0 1 314 335Z" />
		<path class="t" fill="#D9A93F" d="M310 359H318V372H328V379H318V392H310Z" />
	{/if}
	<!-- Las manos, por debajo de las bocamangas. -->
	<path class="t" fill={mano} d="M80 398C74 414 74 432 80 444 86 452 96 452 101 444 108 436 112 424 108 416L106 398Z" />
	<path class="l" d="M85 428 87 445M94 430 95 447" />
	{#if baston}
		<path class="t" fill={mano} d="M280 392C288 382 322 382 330 390 336 398 334 416 326 420 312 424 292 420 282 412Z" />
		<path class="l" d="M307 390V406M317 390V406M326 393V405" />
	{:else}
		<path class="t" fill={mano} d="M280 398C286 414 286 432 280 444 274 452 264 452 259 444 252 436 248 424 252 416L254 398Z" />
		<path class="l" d="M275 428 273 445M266 430 265 447" />
	{/if}
	{#if !guantes}
		<path class="c quemadura" d="M84 416a4 3 0 1 0 8 0a4 3 0 1 0-8 0ZM96 424a3 2.5 0 1 0 6 0a3 2.5 0 1 0-6 0ZM270 414a4 3 0 1 0 8 0a4 3 0 1 0-8 0ZM258 426a3 2.5 0 1 0 6 0a3 2.5 0 1 0-6 0Z" />
	{/if}
	<!-- Las mangas. -->
	<path class="t" fill="#1F4A3E" d="M114 198C96 206 88 228 86 256L76 396Q92 408 110 400L124 282C128 250 126 218 114 198Z" />
	<path class="t" fill="#2B6354" d="M77 380 76 398Q92 410 110 402L112 384Q94 392 77 380Z" />
	<path class="l" d="M110 262C104 280 106 300 112 312" />
	{#if baston}
		<path class="t" fill="#1F4A3E" d="M246 198C264 206 274 226 279 250L302 384Q290 402 270 402L238 286C232 250 234 218 246 198Z" />
		<path class="s" d="M246 198C264 206 274 226 279 250L302 384Q290 402 270 402L264 372 260 262Z" />
		<path class="t" fill="#2B6354" d="M299 368 303 386Q290 405 269 404L265 387Q285 386 299 368Z" />
	{:else}
		<path class="t" fill="#1F4A3E" d="M246 198C264 206 272 228 274 256L284 396Q268 408 250 400L236 282C232 250 234 218 246 198Z" />
		<path class="s" d="M246 198C264 206 272 228 274 256L284 396Q276 404 266 404L258 270Z" />
		<path class="t" fill="#2B6354" d="M283 380 284 398Q268 410 250 402L248 384Q266 392 283 380Z" />
	{/if}
	<path class="l" d="M250 262C256 280 254 300 248 312" />
	<g transform="translate(80 14)"><CabezaDelJefe {gesto} /></g>
</svg>

<style>
	.quemadura {
		opacity: 0.55;
	}
</style>
