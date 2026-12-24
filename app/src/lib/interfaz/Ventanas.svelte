<script lang="ts">
	// Las ventanas que se abren desde cualquier pantalla (`paneles.svelte.ts`). El marco descarga este archivo la
	// primera vez que se pide una: casi nadie las abre al llegar, y lo que se descarga al llegar está contado
	// (presupuesto de la interfaz inicial, plan 6.12).
	import Atajos from './Atajos.svelte';
	import Recientes from './Recientes.svelte';
</script>

<Atajos />
<Recientes />
