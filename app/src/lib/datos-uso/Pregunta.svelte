<script lang="ts">
	// «¿Quieres compartir datos de uso?» (plan 4.11.8): lo que se comparte, la casilla de la edad y dos botones con el
	// mismo peso. Va en el plano y, desde Ajustes, dentro de un diálogo; el título lo pone cada sitio.
	import { avisos } from '#lib/interfaz/avisos.svelte.ts';
	import type { DatosDeUso } from './compartir.ts';

	let { datos, alContestar }: { datos: DatosDeUso; alContestar?: () => void } = $props();

	const id = $props.id();
	let edad = $state(false);
	let falta = $state('');
	let casilla: HTMLInputElement;

	async function compartir() {
		if (!edad) {
			falta = 'Para compartir, marca antes «Tengo 16 años o más».';
			casilla.focus();
			return;
		}
		if (!(await datos.compartir(true))) {
			falta = 'Este navegador no deja guardar nada, así que no podrías ver lo enviado. No se comparte nada.';
			return;
		}
		avisos.poner({
			tipo: 'exito',
			titulo: 'Datos de uso: compartiendo',
			texto: 'Puedes apagarlo en Ajustes, Tus datos.'
		});
		alContestar?.();
	}

	function ahoraNo() {
		datos.ahoraNo();
		avisos.poner({
			tipo: 'informacion',
			titulo: 'No se comparte nada',
			texto: 'Si cambias de idea, está en Ajustes, Tus datos.'
		});
		alContestar?.();
	}
</script>

<p>
	Puedes ayudar a mejorar los retos compartiendo datos de uso: qué ruedas aciertas o fallas, cuánto tardas, qué
	pistas pides y en qué caja paras. Van sin tu nombre, con un número de sesión al azar.
</p>
<p>
	No se comparte tu alias, nada de lo que escribes ni tu código. Tu partida sigue guardada solo en este equipo.
</p>
<p>Puedes cambiarlo cuando quieras en Ajustes, Tus datos, y ver allí todo lo que se haya enviado.</p>
<p>Solo si tienes 16 años o más.</p>

<label class="casilla">
	<input
		bind:this={casilla}
		type="checkbox"
		bind:checked={edad}
		aria-describedby={falta ? id : undefined}
		onchange={() => (falta = '')}
	/>
	Tengo 16 años o más
</label>
<p {id} class="falta" role="alert">{falta}</p>

<p><a href="/privacidad">Qué se comparte y por qué (privacidad)</a></p>

<div class="botones">
	<button class="boton boton--secundario" onclick={() => void compartir()}>Compartir datos de uso</button>
	<button class="boton boton--secundario" onclick={ahoraNo}>Ahora no</button>
</div>

<style>
	p {
		margin: 0 0 var(--esp-3);
	}
	.casilla {
		display: inline-flex;
		align-items: center;
		gap: var(--esp-3);
		min-height: var(--zona-pulsable);
		font-weight: 600;
	}
	.casilla input {
		width: 1.5rem;
		height: 1.5rem;
		accent-color: var(--laton);
	}
	.falta {
		color: var(--error);
		font-weight: 600;
	}
	.falta:empty {
		margin: 0;
	}
	/* Los dos igual de anchos: ninguno pesa más que el otro. */
	.botones {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 1fr));
		gap: var(--esp-3);
		max-width: 34rem;
	}
</style>
