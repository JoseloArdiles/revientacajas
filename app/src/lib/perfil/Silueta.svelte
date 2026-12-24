<script lang="ts">
	// La silueta de quien juega, con su pañuelo. Es solo un dibujo: el nombre va siempre al lado.
	import Estampado from '#lib/coleccion/Estampado.svelte';
	import { telaDe } from '#lib/coleccion/puesto.svelte.ts';
	import type { Perfil } from '#lib/nucleo/motor.ts';

	interface Props {
		silueta?: Perfil['silueta'];
		/** El liso del perfil o un estampado de los que se compran: `panuelo_lunares`. */
		panuelo?: string;
		/** El lado, en `rem`. Con `null`, lo que mida su sitio. */
		tam?: number | null;
	}

	let { silueta, panuelo, tam = 4 }: Props = $props();

	const id = $props.id();
	const lado = $derived(tam === null ? '100%' : `${tam}rem`);
	const DIBUJOS: Record<Perfil['silueta'], string> = {
		a: 'M8 60C9 46 18 42 32 42s23 4 24 18ZM32 14a12 12 0 1 1 0 24 12 12 0 0 1 0-24Z',
		b: 'M6 60C8 47 16 41 32 41s24 6 26 19ZM20 30c0-20 24-20 24 0 0 14-24 14-24 0ZM18 20h28v4H18Z',
		c: 'M12 60c0-13 8-18 20-18s20 5 20 18ZM21 27c0-18 22-18 22 0 5 8 1 15-3 13-4 3-12 3-16 0-4 2-8-5-3-13Z'
	};
</script>

<svg viewBox="0 0 64 64" style:width={lado} aria-hidden="true" focusable="false">
	<path d={DIBUJOS[silueta ?? 'a']} />
	{#if panuelo}
		<defs><Estampado id="{id}-tela" tela={telaDe(panuelo)} escala={0.36} /></defs>
		<g fill="url(#{id}-tela)">
			<path d="M19.5 40c7 5.5 18 5.5 25 0l2.5 5.5c-9 7-21 7-30 0Z" />
			<path d="m38 48 8.5 9.5-9-1.5-4-6Z" />
		</g>
	{/if}
</svg>

<style>
	svg {
		display: block;
		flex: none;
		aspect-ratio: 1;
		fill: currentColor;
	}
</style>
