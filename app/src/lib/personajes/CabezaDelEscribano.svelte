<script lang="ts">
	// La cabeza del Escribano, con su cuello de anillos, en las medidas del busto. Va dentro de un `<svg class="retrato">`.
	import type { Gesto } from './gestos.ts';
	import Rasgos from './Rasgos.svelte';

	interface Props {
		gesto?: Gesto;
		/** Hacia dónde mira, si no es hacia donde manda el gesto. */
		mira?: { x: number; y: number };
	}

	let { gesto = 'neutral', mira }: Props = $props();
</script>

<path class="t" fill="#D9A93F" d="M84 150H116V160H84ZM81 160H119V171H81ZM78 171H122V183H78Z" />
<!-- La cara de porcelana, con su grieta y sus chapetas. -->
<path class="t" fill="#F6EFDD" d="M66 92C66 64 80 52 100 52S134 64 134 92C134 126 120 154 100 154S66 126 66 92Z" />
<path class="s" d="M100 52C122 52 134 64 134 92 134 126 120 154 100 154 116 134 121 112 119 88 117 68 111 56 100 52Z" />
<path class="c" d="M73 116a8 6 0 1 0 16 0a8 6 0 1 0-16 0ZM111 116a8 6 0 1 0 16 0a8 6 0 1 0-16 0Z" />
<path class="g" d="M124 70 118 78 122 84 116 91" stroke="#A89F88" stroke-width="1.8" />
<path class="l" d="M88 136V154M112 136V154" />
<Rasgos {gesto} {mira} y={97} ceja="#7A5A10" grosor={3.2} iris="#2F6C93" boca={35} />
<!-- El pelo pintado, la visera de latón y las orejas. -->
<path class="t" fill="#7A5A10" d="M64 88C60 56 78 42 100 42S140 56 136 88C132 74 122 66 100 66S68 74 64 88Z" />
<path class="t" fill="#D9A93F" d="M72 62C82 46 118 46 128 62 118 58 82 58 72 62Z" />
<circle class="t" cx="65" cy="100" r="7" fill="#D9A93F" />
<circle class="t" cx="135" cy="100" r="7" fill="#D9A93F" />
