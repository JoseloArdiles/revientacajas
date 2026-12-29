<script lang="ts">
	// Los tres ajustes que más falta hacen para leer bien: modo de color, tamaño del texto y animaciones. Salen
	// en la pausa y antes de subir al tren, y se aplican al momento. Los demás están en Ajustes.
	import { ajustes } from '#lib/estado/ajustes.svelte.ts';
	import { PASOS_TEXTO, type Animaciones, type ModoColor } from '#lib/estado/catalogo.ts';

	const id = $props.id();

	const MODOS: [ModoColor, string][] = [
		['sistema', 'Como el sistema'],
		['hora', 'Según la hora'],
		['noche', 'Noche'],
		['dia', 'Día']
	];
	const ANIMACIONES: [Animaciones, string][] = [
		['sistema', 'Como el sistema'],
		['completo', 'Completas'],
		['reducido', 'Reducidas'],
		['ninguno', 'Mínimas']
	];
	const MOVIMIENTO = { completo: 'completas', reducido: 'reducidas', ninguno: 'mínimas' };

	const ahora = $derived(ajustes.resuelto);
</script>

<div class="ajustes">
	<div>
		<label for="{id}-modo">Modo de color</label>
		<select
			id="{id}-modo"
			class="campo"
			value={ajustes.valores.modoColor}
			onchange={(e) => ajustes.cambiar({ modoColor: e.currentTarget.value as ModoColor })}
		>
			{#each MODOS as [valor, nombre] (valor)}<option value={valor}>{nombre}</option>{/each}
		</select>
		{#if ajustes.valores.modoColor === 'sistema' || ajustes.valores.modoColor === 'hora'}
			<small>Ahora, {ahora?.tema === 'dia' ? 'día' : 'noche'}.</small>
		{/if}
	</div>
	<div>
		<label for="{id}-tamano">Tamaño del texto</label>
		<select
			id="{id}-tamano"
			class="campo"
			value={ajustes.valores.tamano}
			onchange={(e) => ajustes.cambiar({ tamano: Number(e.currentTarget.value) })}
		>
			{#each PASOS_TEXTO as paso (paso)}<option value={paso}>{Math.round(paso * 100)} %</option>{/each}
		</select>
	</div>
	<div>
		<label for="{id}-animaciones">Animaciones</label>
		<select
			id="{id}-animaciones"
			class="campo"
			value={ajustes.valores.animaciones}
			onchange={(e) => ajustes.cambiar({ animaciones: e.currentTarget.value as Animaciones })}
		>
			{#each ANIMACIONES as [valor, nombre] (valor)}<option value={valor}>{nombre}</option>{/each}
		</select>
		{#if ajustes.valores.animaciones === 'sistema' && ahora}
			<small>Ahora, {MOVIMIENTO[ahora.movimiento]}.</small>
		{/if}
	</div>
</div>

<style>
	.ajustes {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr));
		gap: var(--esp-4);
	}
	label {
		display: block;
		margin-bottom: var(--esp-1);
		font-weight: 600;
	}
	select {
		width: 100%;
	}
	small {
		display: block;
		margin-top: var(--esp-1);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
</style>
