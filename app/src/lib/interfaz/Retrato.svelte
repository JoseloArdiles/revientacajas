<script lang="ts">
	// El retrato de quien habla. ARTE PROVISIONAL (H1a, «caja gris»): el Escribano es el de la maqueta y los
	// demás, una silueta con lo que los distingue. Los de verdad llegan con su ficha de arte (ART-P).
	import type { Personaje } from '#lib/nucleo/motor.ts';

	let { quien, tam = 72 }: { quien: Personaje; tam?: number } = $props();
	const id = $props.id();
</script>

<svg
	viewBox="0 0 64 64"
	style:width={`${tam / 16}rem`}
	style:height={`${tam / 16}rem`}
	aria-hidden="true"
	focusable="false"
>
	<clipPath {id}><circle cx="32" cy="32" r="26" /></clipPath>
	<circle cx="32" cy="32" r="31" fill="var(--placa)" />
	<circle cx="32" cy="32" r="26.5" fill="var(--tinta-esfera)" />
	<g clip-path="url(#{id})">
		{#if quien === 'Escribano'}
			<path d="M10 64C12 49 21 44 32 44s20 5 22 20Z" fill="var(--pan-de-oro)" />
			<path d="M21 25C20 12 44 12 43 25c-2-5-20-5-22 0Z" fill="#7A5A10" />
			<ellipse cx="32" cy="29" rx="9.5" ry="12" fill="var(--marfil-esfera)" />
			<circle cx="28.2" cy="28" r="1.9" fill="var(--tinta-esfera)" />
			<circle cx="35.8" cy="28" r="1.9" fill="var(--tinta-esfera)" />
			<path d="M30 35.2h4" stroke="#8B2A36" stroke-width="1.3" stroke-linecap="round" />
			<path d="M44 60 55 38" stroke="var(--placa)" stroke-width="1.6" />
			<path d="M55 38c4-6 6-11 4-16-3.5 4.5-6 9-7 16.5Z" fill="var(--marfil-esfera)" />
		{:else}
			<g fill="var(--hierro)">
				<path d="M8 66C10 50 20 45 32 45s22 5 24 21Z" />
				<ellipse cx="32" cy="29" rx="10" ry="12.5" />
			</g>
			<g fill="none" stroke="var(--marfil-esfera)" stroke-width="2.2" stroke-linecap="round">
				{#if quien === 'Jefe'}
					<!-- El sombrero y el bigote. -->
					<path d="M16 21h32M22 21c0-10 20-10 20 0" />
					<path d="M26 34c3-2.5 9-2.5 12 0" />
				{:else if quien === 'Reme'}
					<!-- El moño y las gafas. -->
					<circle cx="32" cy="12" r="4.5" />
					<circle cx="27.5" cy="28" r="3.5" />
					<circle cx="36.5" cy="28" r="3.5" />
				{:else if quien === 'Tuerto'}
					<!-- El parche. -->
					<path d="M21 22 43 31" />
					<circle cx="36.5" cy="28.5" r="3" fill="var(--marfil-esfera)" />
				{:else if quien === 'Palanca'}
					<!-- La gorra y la palanca al hombro. -->
					<path d="M22 20c2-7 18-7 20 0h6M46 58 54 34l4 2" />
				{:else}
					<!-- La gorra de plato y la linterna. -->
					<path d="M20 20h24l-2-6H22ZM18 23h28" />
					<path d="M44 52l12-6v12Z" fill="var(--luz-sodio)" stroke="none" />
				{/if}
			</g>
		{/if}
	</g>
</svg>

<style>
	svg {
		flex: none;
	}
</style>
