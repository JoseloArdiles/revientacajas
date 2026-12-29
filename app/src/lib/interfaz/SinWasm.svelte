<script lang="ts" module>
	/** Las reglas del juego van en WebAssembly. Falta en navegadores antiguos y en algunos modos de protección. */
	export const hayWasm = () => typeof WebAssembly === 'object';
</script>

<script lang="ts">
	// El navegador no puede con el juego (P28-1, plan 4.11.6).
	import { MODO_CLASICO } from '#lib/enlaces.ts';
	import Problema from './Problema.svelte';

	let { solo }: { solo?: boolean } = $props();
</script>

<Problema {solo} titulo="Este navegador no puede abrir el juego">
	<p>
		Revientacajas necesita WebAssembly, que traen Edge, Chrome, Firefox y Safari actuales. Actualiza tu navegador o
		prueba con otro. Si está al día, puede tenerlo apagado: en un iPhone, por ejemplo, lo apaga el modo de aislamiento.
	</p>
	{#snippet botones()}
		<a class="boton boton--principal" href={MODO_CLASICO} rel="external" target="_blank">
			Jugar al modo clásico (terminal)
		</a>
	{/snippet}
</Problema>
