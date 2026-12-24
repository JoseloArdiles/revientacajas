<script lang="ts">
	// Una lámina dentro de otra pantalla. Su motor se descarga la primera vez que hace falta una: mientras
	// llega, el resto de la página ya se puede leer.
	import { leido } from '#lib/estado/lecturas.ts';
	import { abrirLaminas, type MotorLaminas } from '#lib/nucleo/laminas.ts';
	import Lamina from '#lib/visual/Lamina.svelte';
	import { anchoDeLamina } from '#lib/visual/lamina.ts';

	/** `desdeCuaderno`: se vuelve a mirar, y eso se cuenta aparte. */
	let { id, desdeCuaderno = false }: { id: string; desdeCuaderno?: boolean } = $props();

	let motor = $state.raw<MotorLaminas>();
	let fallo = $state(false);
	let ancho = $state(0);

	const guion = $derived(motor && ancho > 0 ? motor.guion(id, anchoDeLamina(ancho)) : undefined);

	async function cargar() {
		fallo = false;
		try {
			motor = await abrirLaminas();
		} catch (e) {
			console.error(e);
			fallo = true;
		}
	}
	$effect(() => void cargar());

	// Mirar una lámina entera cuenta, y volver atrás para fijarse mejor, también. Se apunta al ver el último paso
	// que faltaba y, lo que venga después, al irse.
	let vistos = new Set<number>();
	let pasosAtras = 0;
	let entera = false;

	function apuntar(guion: string, entera: boolean) {
		leido({ tipo: 'Lamina', guion, entera, pasos_atras: pasosAtras, desde_cuaderno: desdeCuaderno });
		pasosAtras = 0;
	}
	function alIr(paso: number, haciaAtras: boolean) {
		vistos.add(paso);
		if (haciaAtras) pasosAtras++;
		if (entera || vistos.size < (guion?.pasos.length ?? Infinity)) return;
		entera = true;
		apuntar(id, true);
	}
	/** Apuntar algo cambia la partida, y con ella lo que nos pasan: lo que cuenta es si la lámina es otra. */
	const cual = $derived(id);
	$effect(() => {
		const esta = cual;
		vistos = new Set([1]);
		entera = false;
		return () => {
			if (pasosAtras > 0 || (desdeCuaderno && !entera)) apuntar(esta, false);
		};
	});
</script>

<div bind:clientWidth={ancho}>
	{#if guion}
		<Lamina {guion} {alIr} />
	{:else if fallo}
		<p role="alert">
			La lámina no se ha podido cargar. El texto de la página dice lo mismo.
			<button class="boton boton--secundario" onclick={() => void cargar()}>Volver a intentarlo</button>
		</p>
	{:else}
		<p>Cargando la lámina…</p>
	{/if}
</div>

<style>
	div {
		min-width: 0;
	}
</style>
