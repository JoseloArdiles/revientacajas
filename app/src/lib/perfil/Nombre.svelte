<script lang="ts">
	// El alias y cómo se habla a quien juega.
	import type { Perfil } from '#lib/nucleo/motor.ts';
	import { LETRAS, SIN_NOMBRE, TRATOS } from './perfil.ts';

	interface Props {
		perfil: Perfil;
		/** Las preguntas: «¿Cómo te llaman en Herrumbre?» y «¿Cómo te hablamos?». */
		alias?: string;
		trato?: string;
		alCambiar?: () => void;
	}

	let {
		perfil = $bindable(),
		alias = '¿Cómo te llaman en Herrumbre?',
		trato = '¿Cómo te hablamos?',
		alCambiar
	}: Props = $props();

	const id = $props.id();
	const quedan = $derived(LETRAS - perfil.alias.length);
</script>

<div>
	<label class="pregunta" for="{id}-alias">{alias}</label>
	<input
		id="{id}-alias"
		class="campo"
		type="text"
		bind:value={perfil.alias}
		maxlength={LETRAS}
		autocomplete="nickname"
		aria-describedby="{id}-ayuda"
		onchange={() => alCambiar?.()}
	/>
	<p id="{id}-ayuda" class="ayuda">Hasta {LETRAS} letras. Se guarda solo en este equipo.</p>
	<p class="ayuda" role="status">
		{quedan <= 5 ? (quedan === 1 ? 'Queda 1 letra.' : `Quedan ${quedan} letras.`) : ''}
	</p>
</div>

<fieldset>
	<legend class="pregunta">{trato}</legend>
	{#each TRATOS as [valor, nombre, saludo] (valor)}
		<label class="opcion">
			<input
				type="radio"
				name="{id}-trato"
				value={valor}
				bind:group={perfil.trato}
				onchange={() => alCambiar?.()}
			/>
			<span>
				{nombre}: «{saludo}{valor === 'neutro' ? '' : `, ${perfil.alias.trim() || SIN_NOMBRE}`}»
			</span>
		</label>
	{/each}
</fieldset>

<style>
	.pregunta {
		display: block;
		margin: 0 0 var(--esp-2);
		padding: 0;
		font-family: var(--fuente-titulos);
		font-size: 1.1875rem;
		font-weight: 600;
		line-height: 1.3;
	}
	fieldset {
		min-width: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}
	.campo {
		width: min(100%, 22rem);
	}
	.ayuda {
		margin: var(--esp-1) 0 0;
		color: var(--texto-tenue);
		font-size: 1rem;
	}
	.opcion {
		display: flex;
		align-items: center;
		gap: var(--esp-3);
		min-height: var(--zona-pulsable);
	}
	.opcion input {
		flex: none;
		width: 1.25rem;
		height: 1.25rem;
		accent-color: var(--laton);
	}
</style>
