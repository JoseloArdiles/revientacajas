<script lang="ts">
	// Un sello de goma (plan 5.6.3): doble filete y un poco torcido, como lo deja quien lleva prisa. Es texto de
	// verdad. El tono repite lo que ya dice la palabra: «Conforme», «No compila», «Movido».
	let { texto, tono = 'granate' }: { texto: string; tono?: 'granate' | 'exito' } = $props();
</script>

<span class={['sello', tono]}>{texto}</span>

<style>
	.sello {
		display: inline-block;
		padding: 1px 10px 3px;
		border: 4px double;
		border-radius: var(--radio-ficha);
		font-family: var(--fuente-titulos);
		font-size: 1.125rem;
		font-weight: 700;
		line-height: 1.3;
		text-align: center;
		transform: rotate(-3deg);
	}
	.granate {
		color: var(--granate-texto);
	}
	.exito {
		color: var(--exito);
	}
</style>
