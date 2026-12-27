<script lang="ts">
	// Un cosmético dibujado, sea de la clase que sea: en pequeño, colgado en el puesto; en grande (`puesta`), en su sitio
	// de verdad, con el alias y el retrato de quien juega. Lo que es se dice siempre al lado.
	import Dial from '#lib/cerradura/Dial.svelte';
	import { juego } from '#lib/estado/juego.svelte.ts';
	import Silueta from '#lib/perfil/Silueta.svelte';
	import { rango } from '#lib/textos.ts';
	import Anilla from './Anilla.svelte';
	import Esfera from './Esfera.svelte';
	import EstucheDeMuestra from './EstucheDeMuestra.svelte';
	import FerroVestido from './FerroVestido.svelte';
	import MarcoDeRetrato from './MarcoDeRetrato.svelte';
	import Mecanismo from './Mecanismo.svelte';
	import PantallaDeMuestra from './PantallaDeMuestra.svelte';
	import Panuelo from './Panuelo.svelte';
	import PlacaDeNombre from './PlacaDeNombre.svelte';
	import Portada from './Portada.svelte';
	import { puesto } from './puesto.svelte.ts';
	import type { SeVe } from './secciones.ts';

	interface Props {
		que: SeVe;
		/** Vacío: sin ninguno, como se ve un retrato sin marco. */
		cual: string;
		puesta?: boolean;
	}

	let { que, cual, puesta = false }: Props = $props();

	/** En reposo, con cuatro opciones, como en casi todas las ruedas. */
	const DIAL = { posiciones: 4, elegida: 1 };

	const vista = $derived(juego.vista);
	/** Ferro enseña lo que se prueba junto a lo que ya lleva. */
	const enFerro = $derived(puesta && cual ? [...puesto.ferro, cual] : cual ? [cual] : puesto.ferro);
</script>

{#if que === 'esmalte_dial'}
	{#if puesta}<Dial dial={DIAL} esmalte={cual} />{:else}<Esfera esmalte={cual} />{/if}
{:else if que === 'panuelo'}
	{#if puesta}
		<Silueta silueta={vista?.perfil.silueta} panuelo={cual} tam={null} />
	{:else}
		<Panuelo {cual} />
	{/if}
{:else if que === 'placa'}
	{#if puesta && vista}
		<PlacaDeNombre id={cual} alias={vista.perfil.alias || 'Sin alias'}>
			{rango(vista.oficio.rango, vista.perfil.trato)}
		</PlacaDeNombre>
	{:else}
		<PlacaDeNombre id={cual} talCual />
	{/if}
{:else if que === 'marco'}
	<MarcoDeRetrato id={cual || undefined}>
		<Silueta silueta={vista?.perfil.silueta} panuelo={puesto.panuelo} tam={null} />
	</MarcoDeRetrato>
{:else if que === 'sonido_dial'}
	<Mecanismo id={cual} />
{:else if que === 'ferro'}
	<FerroVestido ids={enFerro} />
{:else if que === 'terciopelo'}
	<EstucheDeMuestra id={cual} talCual={!puesta} />
{:else if que === 'esmalte_interfaz'}
	<PantallaDeMuestra id={cual} enSuModo={!puesta} />
{:else if que === 'portada'}
	<Portada id={cual} />
{:else}
	<Anilla id={cual} />
{/if}
