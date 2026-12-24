<script lang="ts">
	// La vista previa de Aspecto y de Lectura: una frase, una línea de código, los tres estados y dos botones. Cambia
	// a la vez que los ajustes, como todo lo demás.
	import '#lib/codigo/codigo.css';
	import { seParten } from '#lib/codigo/partir.ts';
	import Icono from '#lib/interfaz/Icono.svelte';
</script>

<section class="muestra" aria-labelledby="titulo-muestra">
	<h3 id="titulo-muestra">Vista previa</h3>
	<p>
		Mover es entregar la llave: después de <code>let maleta = botin;</code>, la taquilla es de
		<code>maleta</code>. Il1 O0 rn m.
	</p>
	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<pre class={['codigo', { partida: seParten() }]} tabindex={seParten() ? undefined : 0}><code
			><span class="n" aria-hidden="true">6</span>    <span class="cr-macro">println!</span>(<span
				class="cr-cadena">"{'{}'}"</span
			>, botin.len()); <span class="cr-comentario">// 8 bytes</span></code
		></pre>
	<ul>
		<li class="exito"><Icono nombre="exito" />Conforme</li>
		<li class="error"><Icono nombre="error" />No compila</li>
		<li class="aviso"><Icono nombre="aviso" />Nota al margen</li>
	</ul>
</section>

<style>
	.muestra {
		display: grid;
		gap: var(--esp-3);
		margin-top: var(--esp-2);
		padding: var(--esp-4);
		border-radius: var(--radio-ventanilla);
		background: var(--pizarra);
		box-shadow: var(--grabado);
	}
	h3 {
		margin: 0;
		font-size: 1.125rem;
	}
	p {
		margin: 0;
	}
	.codigo {
		margin: 0;
		padding: var(--esp-2) 0;
		overflow-x: auto;
		background: var(--linea-actual);
		font-size: calc(1rem * var(--escala-codigo, 1));
		white-space: pre;
	}
	.partida {
		white-space: pre-wrap;
	}
	.n {
		display: inline-block;
		width: 3ch;
		color: var(--laton);
		font-weight: 700;
		text-align: right;
	}
	ul {
		display: flex;
		flex-wrap: wrap;
		gap: var(--esp-3);
		margin: 0;
		padding: 0;
		font-size: 1rem;
		font-weight: 600;
		list-style: none;
	}
	li {
		display: flex;
		align-items: center;
		gap: var(--esp-2);
		padding: 4px 12px;
		border-radius: var(--radio-ficha);
	}
	.exito {
		background: var(--exito-fondo);
		color: var(--exito);
	}
	.error {
		background: var(--error-fondo);
		color: var(--error);
	}
	.aviso {
		background: var(--aviso-fondo);
		color: var(--aviso);
	}
</style>
