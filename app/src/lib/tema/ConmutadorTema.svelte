<script lang="ts">
	// El conmutador rápido de Noche y Día de las cabeceras (maquetas, §2.2).
	//
	// Marca el modo que se ve ahora, aunque venga de «Como el sistema» o «Según la hora». Elegir
	// uno lo fija: el ajuste «Modo de color» pasa a Noche o Día. Para volver a «Como el sistema»
	// está Ajustes, Aspecto.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';

	const visto = $derived(ajustes.resuelto?.tema);
</script>

<div class="teclas" role="radiogroup" aria-label="Noche o día">
	<label>
		<input
			type="radio"
			name="tema-rapido"
			value="noche"
			checked={visto === 'noche'}
			onchange={() => ajustes.cambiar({ modoColor: 'noche' })}
		/>
		<span class="bola" aria-hidden="true"></span>Noche
	</label>
	<label>
		<input
			type="radio"
			name="tema-rapido"
			value="dia"
			checked={visto === 'dia'}
			onchange={() => ajustes.cambiar({ modoColor: 'dia' })}
		/>
		<span class="bola" aria-hidden="true"></span>Día
	</label>
</div>
