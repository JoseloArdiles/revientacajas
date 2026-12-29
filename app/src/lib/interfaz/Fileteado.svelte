<script lang="ts">
	// El marco fileteado (ART-U18, plan 5.6.2): dos filetes de pan de oro, uno grueso y otro fino, que en las
	// esquinas se recogen en volutas. Se usa solo en tres sitios: la portada, el estuche y la apertura.
	//
	// Es de adorno y va dentro de una caja con `position: relative`: ocupa su borde y no estorba al ratón. Las
	// cuatro esquinas son la misma, girada; `--lado-del-filete` dice lo que miden, si no son los 6rem de siempre.
	const ESQUINAS = ['', 'scaleX(-1)', 'scale(-1)', 'scaleY(-1)'];
</script>

<div class="fileteado" aria-hidden="true">
	{#each ESQUINAS as giro, i (i)}
		<svg class="esquina e{i}" style:transform={giro} viewBox="0 0 96 96" focusable="false">
			<path class="grueso" d="M96 1H35A34 34 0 0 1 1 35V96" />
			<path class="fino" d="M96 6.5H40A34 34 0 0 1 6.5 40V96" />
			<path class="fino" d="M44 6.5C44 24 58 35 69 26C78 18 70 8 62 12C56 16 60 23 65 20M6.5 44C24 44 35 58 26 69C18 78 8 70 12 62C16 56 23 60 20 65" />
			<path class="hoja" d="M27 27C38 28 47 36 50 50C36 47 28 38 27 27ZM8 14L14 8L20 14L14 20ZM76 14C82 9 90 9 95 12C90 17 82 18 76 14ZM14 76C9 82 9 90 12 95C17 90 18 82 14 76Z" />
		</svg>
	{/each}
</div>

<style>
	.fileteado {
		--lado: var(--lado-del-filete, 6rem);
		position: absolute;
		inset: 0;
		pointer-events: none;
	}
	/* Los cuatro lados, entre esquina y esquina. */
	.fileteado::before,
	.fileteado::after {
		content: '';
		position: absolute;
		--fino: linear-gradient(var(--pan-de-oro), var(--pan-de-oro)) no-repeat;
	}
	.fileteado::before {
		inset: 0 var(--lado);
		border-block: 2px solid var(--pan-de-oro);
		background:
			var(--fino) 0 calc(var(--lado) * 0.0573) / 100% 1px,
			var(--fino) 0 calc(100% - var(--lado) * 0.0573) / 100% 1px;
		background-origin: border-box;
	}
	.fileteado::after {
		inset: var(--lado) 0;
		border-inline: 2px solid var(--pan-de-oro);
		background:
			var(--fino) calc(var(--lado) * 0.0573) 0 / 1px 100%,
			var(--fino) calc(100% - var(--lado) * 0.0573) 0 / 1px 100%;
		background-origin: border-box;
	}
	.esquina {
		position: absolute;
		width: var(--lado);
		height: var(--lado);
	}
	.e0,
	.e3 {
		left: 0;
	}
	.e1,
	.e2 {
		right: 0;
	}
	.e0,
	.e1 {
		top: 0;
	}
	.e2,
	.e3 {
		bottom: 0;
	}
	.grueso,
	.fino {
		fill: none;
		stroke: var(--pan-de-oro);
		stroke-width: 2;
	}
	.fino {
		stroke-width: 1.2;
		stroke-linecap: round;
	}
	.hoja {
		fill: var(--pan-de-oro);
	}
	:global(:root[data-contraste='alto']) .fileteado {
		display: none;
	}
</style>
