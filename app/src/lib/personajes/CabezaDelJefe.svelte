<script lang="ts">
	// La cabeza del Jefe, con el cuello y el sombrero, en las medidas del busto. Va dentro de un `<svg class="retrato">`.
	import type { Gesto } from './gestos.ts';
	import Rasgos from './Rasgos.svelte';

	let { gesto = 'neutral' }: { gesto?: Gesto } = $props();
</script>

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
