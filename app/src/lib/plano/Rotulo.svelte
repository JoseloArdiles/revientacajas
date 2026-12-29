<script lang="ts">
	// Lo que dice una parada: su nombre y cómo va. En las dos vistas son las mismas palabras y en el mismo orden, que es
	// lo que oye quien no ve el dibujo. En la vista Ciudad (`breve`) se ven solo el nombre y el cartel.
	import { pidenRepaso, type ParadaDelPlano } from './paradas.ts';

	let { parada, breve = false }: { parada: ParadaDelPlano; breve?: boolean } = $props();
</script>

<strong
	><span class="solo-lector">{parada.parada === 'banco' ? '' : `Parada ${parada.parada}: `}</span>{parada.nombre}</strong
>
<small class={{ 'solo-lector': breve || !parada.seLee, pide: parada.repaso > 0 && parada.estado === 'terminada' }}>
	<span class="va"
		>{parada.parada === 0 ? 'Prólogo. ' : ''}{parada.comoVa}{parada.repaso > 0 || parada.cartel ? '.' : ''}</span
	>{#if parada.promesa}<span class="promesa">. El tranvía llegará hasta aquí en una próxima versión.</span>{/if}
	{#if parada.repaso > 0}
		<span class="repaso">{pidenRepaso(parada.repaso)}{parada.cartel ? '.' : ''}</span>
	{/if}
</small>
{#if parada.cartel}<b>{parada.cartel}</b>{/if}

<style>
	strong {
		display: block;
	}
	small {
		display: block;
		color: var(--texto-tenue);
	}
	/* Lo que pide repaso, con su mancha de óxido delante: la misma que sale en el tejado. */
	.repaso {
		display: block;
		color: var(--texto);
		font-weight: 600;
	}
	.repaso::before {
		content: '';
		display: inline-block;
		width: 0.7em;
		height: 0.55em;
		margin-right: 0.35em;
		border-radius: 50% 60% 45% 55%;
		background: var(--herrumbre);
	}
	/* El cartel de la parada en la que se está: una chapita de latón. */
	b {
		display: inline-block;
		padding: 0 var(--esp-2);
		border-radius: var(--radio-ficha);
		background: var(--laton);
		color: var(--sobre-laton);
		font-size: 0.9375rem;
		text-shadow: none;
		white-space: nowrap;
	}
</style>
