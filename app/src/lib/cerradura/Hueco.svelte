<script lang="ts" module>
	/** Lo que hay puesto en los huecos, que están dentro del código. Lo guarda la mesa de trabajo. */
	export interface EnLosHuecos {
		valores: Record<string, string>;
		/** El último en el que se ha entrado: ahí va la ficha que se pulse. */
		activo?: string;
		/** Se rellenan con fichas. */
		conFichas?: boolean;
		poner: (id: string, texto: string) => void;
	}
</script>

<script lang="ts">
	// T04, rellenar el hueco, y T09, completar el `match`: en ese, los huecos son los patrones de los brazos. Los
	// huecos son campos de verdad dentro del código. En el nivel 1 se rellenan con fichas; en los demás se teclean, y
	// quien lo prefiera (o juegue en una pantalla táctil) también tiene fichas, con las trampas de siempre.
	import { enOrden, huecosDe, idDeHueco } from './huecos.ts';
	import type { PropsDeReto } from './tipos.ts';

	let {
		cuerpo,
		resuelto,
		alCambiar,
		huecos
	}: PropsDeReto<'Hueco' | 'CompletarMatch'> & { huecos: EnLosHuecos } = $props();

	const suyos = $derived(huecosDe(cuerpo) ?? []);
	const puestos = $derived(enOrden(suyos, huecos.valores));
	const eligiendo = $derived(!!huecos.conFichas);
	const cuantos = $derived(suyos.length);
	const esMatch = $derived(cuerpo.tipo === 'CompletarMatch');
	const fichas = $derived(cuerpo.tipo === 'CompletarMatch' ? cuerpo.paleta : cuerpo.fichas);

	$effect(() => {
		const vacios = puestos.filter((p) => p.trim() === '').length;
		alCambiar({
			respuesta:
				vacios > 0
					? undefined
					: esMatch
						? { tipo: 'Brazos', patrones: puestos }
						: { tipo: 'Huecos', valores: puestos },
			falta:
				cuantos === 1
					? 'Rellena el hueco'
					: vacios === cuantos
						? `Rellena los ${cuantos} huecos`
						: vacios === 1
							? 'Rellena el hueco que falta'
							: `Rellena los ${vacios} huecos que faltan`,
			empezada: vacios < cuantos
		});
	});

	/** La ficha va al hueco en el que se estaba o, si ya tiene algo, al primero que siga vacío. */
	function poner(ficha: string) {
		const vacio = puestos.findIndex((p) => p === '');
		const donde =
			huecos.activo && (vacio === -1 || !huecos.valores[huecos.activo])
				? huecos.activo
				: idDeHueco(Math.max(0, vacio));
		huecos.poner(donde, ficha);
	}
</script>

{#if !resuelto}
	{#if eligiendo}
		<p class="ayuda" id="ayuda-fichas">
			{#if esMatch}
				{cuantos === 1
					? 'Pulsa el patrón que va en el brazo vacío.'
					: 'Entra en un brazo vacío del código y pulsa el patrón que va en él.'} Supr lo quita.
			{:else}
				{cuantos === 1
					? 'Pulsa la ficha que va en el hueco.'
					: 'Entra en un hueco del código y pulsa la ficha que va en él.'} Supr la quita.
			{/if}
		</p>
		<div class="fichas" role="group" aria-label={esMatch ? 'Patrones' : 'Fichas'} aria-describedby="ayuda-fichas" translate="no">
			{#each fichas as ficha (ficha)}
				<button class="boton boton--secundario" onclick={() => poner(ficha)}><code>{ficha}</code></button>
			{/each}
		</div>
	{:else}
		<p class="ayuda">
			{cuantos === 1 ? 'El hueco está' : `Los ${cuantos} huecos están`} dentro del código, con el borde a
			trazos. Escribe ahí lo que falta, tal cual: cada signo cuenta. Ctrl + Intro prueba la combinación.
		</p>
	{/if}
{/if}

<style>
	.ayuda {
		margin: 0 0 var(--esp-3);
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.fichas {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-2);
	}
</style>
