<script lang="ts">
	// «Compartir datos de uso», en Ajustes, Tus datos (plan 4.11.8). Encenderlo abre la misma pregunta que sale en el
	// plano: solo «Compartir datos de uso» lo enciende de verdad. Apagarlo no pregunta nada.
	import { goto } from '$app/navigation';
	import { avisos } from '#lib/interfaz/avisos.svelte.ts';
	import Dialogo from '#lib/interfaz/Dialogo.svelte';
	import Interruptor from '#lib/interfaz/Interruptor.svelte';
	import type { DatosDeUso } from './compartir.ts';
	import Pregunta from './Pregunta.svelte';
	import { usoDe } from './uso.svelte.ts';

	let { datos }: { datos: DatosDeUso } = $props();

	const id = $props.id();
	const estado = $derived(usoDe(datos).estado);
	let preguntando = $state(false);

	async function apagar() {
		await datos.apagar();
		const queda = (await datos.enviado()).some((e) => e.estado !== 'borrada');
		avisos.poner({
			tipo: 'informacion',
			titulo: 'Ya no se comparte nada',
			texto: 'Lo pendiente de enviar se ha borrado.',
			// Lleva a su página: el aviso puede seguir a la vista cuando ya no se está en Ajustes.
			accion: queda
				? {
						texto: 'Borrar también lo enviado',
						hacer: () => void goto('/ajustes/datos/enviados?borrar=si')
					}
				: undefined
		});
	}
</script>

{#if estado.cerrada}
	<p>La recogida de datos de uso está cerrada. No se envía nada.</p>
{:else}
	<div class="fila">
		<div class="texto">
			<span class="titulo" {id}>Compartir datos de uso</span>
			<span class="ayuda" id="{id}-ayuda">
				Qué ruedas aciertas o fallas, cuánto tardas y qué pistas pides, sin tu nombre. Nunca tu alias ni lo que
				escribes. Desde los 16 años.
			</span>
		</div>
		<Interruptor
			aria-labelledby={id}
			aria-describedby="{id}-ayuda"
			bind:activo={
				() => estado.comparte,
				(si) => {
					if (si) preguntando = true;
					else void apagar();
				}
			}
		/>
	</div>
{/if}
<p class="enlaces">
	<a href="/ajustes/datos/enviados">Ver lo que se ha enviado</a>
	<a href="/privacidad">Privacidad</a>
</p>

<Dialogo bind:abierto={preguntando} titulo="¿Quieres compartir datos de uso?" ancho="medio">
	<Pregunta {datos} alContestar={() => (preguntando = false)} />
</Dialogo>

<style>
	p {
		margin: 0;
	}
	.fila {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: var(--esp-3) var(--esp-6);
	}
	.texto {
		display: grid;
		gap: 2px;
		flex: 1 1 16rem;
		min-width: 0;
	}
	.titulo {
		font-weight: 600;
		font-size: 1.125rem;
	}
	.ayuda {
		max-width: 56ch;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.enlaces {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-2) var(--esp-5);
	}
	.enlaces a {
		display: inline-flex;
		align-items: center;
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
</style>
