<script lang="ts">
	// El carrito del Tuerto (ART-P03, plan 5.6.2): de granate, como su chaleco, y se despliega como una caja de herramientas,
	// con dos bandejas a cada lado. En ellas va lo que vende: el estetoscopio, las gafas de rayos X, las chuletas y, si
	// lleva, el silenciador. Lo que ya se ha comprado deja su hueco.
	//
	// Es un adorno: lo que hay y lo que cuesta está escrito al lado.
	import './retrato.css';

	interface Props {
		/** Cuántas pistas se han usado ya, por su orden. */
		usadas?: number;
		silenciador?: boolean;
	}

	let { usadas = 0, silenciador = true }: Props = $props();

	/** Las bandejas: dónde se queda cada una, y por dónde la sujetan sus brazos. */
	const BANDEJAS = [
		{ x: 8, y: 34, sale: 'translate(46px, 44px)' },
		{ x: 24, y: 64, sale: 'translate(30px, 14px)' },
		{ x: 160, y: 34, sale: 'translate(-46px, 44px)' },
		{ x: 144, y: 64, sale: 'translate(-30px, 14px)' }
	];
</script>

<svg class="retrato carrito" viewBox="0 0 240 168" aria-hidden="true" focusable="false">
	<!-- El mango y las patas. -->
	<path class="g" d="M186 104 226 82" stroke="#0C1F1A" stroke-width="11" />
	<path class="g" d="M186 104 226 82" stroke="#5A3A22" stroke-width="6.5" />
	<path class="g" d="M70 128V154M170 128V154" stroke="#0C1F1A" stroke-width="9" />
	<!-- Los brazos de las bandejas. -->
	<g class="brazos">
		<path class="g" d="M62 96 44 72M98 96 80 72M36 72 20 42M84 72 68 42M178 96 196 72M142 96 160 72M204 72 220 42M156 72 172 42" stroke="#0C1F1A" stroke-width="6" />
		<path class="g" d="M62 96 44 72M98 96 80 72M36 72 20 42M84 72 68 42M178 96 196 72M142 96 160 72M204 72 220 42M156 72 172 42" stroke="#D9A93F" stroke-width="2.6" />
	</g>
	{#each BANDEJAS as { x, y, sale }, i (i)}
		<g class="bandeja" style:--sale={sale}>
			<!-- Lo que lleva asoma por detrás del borde. -->
			{#if i === 0 && usadas < 1}
				<path class="g" d="M20 30C18 14 34 10 36 22 38 32 50 32 50 20" stroke="#0C1F1A" stroke-width="7" />
				<path class="g" d="M20 30C18 14 34 10 36 22 38 32 50 32 50 20" stroke="#5E7486" stroke-width="3" />
				<circle class="t" cx="51" cy="17" r="8" fill="#D9A93F" /><circle class="t" cx="51" cy="17" r="3.4" fill="#F6EFDD" />
			{:else if i === 2 && usadas < 2}
				<circle class="t" cx="180" cy="24" r="10" fill="#D9A93F" /><circle class="t" cx="180" cy="24" r="5.6" fill="#9FD0DC" />
				<circle class="t" cx="206" cy="24" r="10" fill="#D9A93F" /><circle class="t" cx="206" cy="24" r="5.6" fill="#9FD0DC" />
				<path class="l" d="M190 22Q193 19 196 22" />
			{:else if i === 1 && usadas < 3}
				<path class="t" fill="#F6EFDD" d="M36 66 32 42 56 38 60 66Z" />
				<path class="t" fill="#F0E6CF" d="M54 66 58 44 80 48 76 66Z" />
				<path class="l" d="M38 47 51 45M39 53 52 51M62 52 74 54M61 58 72 60" />
			{:else if i === 3 && silenciador}
				<path class="t" fill="#7C8785" d="M160 52H196V64H160Z" />
				<path class="t" fill="#2B2622" d="M196 50H203V66H196ZM155 54H160V62H155Z" />
				<path class="l" d="M168 52V64M176 52V64M184 52V64" />
			{/if}
			<path class="t" fill="#6E1F2A" d="M{x} {y}h72v16h-72z" />
			<path class="g" d="M{x + 6} {y + 5}h60" stroke="#D9A93F" stroke-width="2.4" />
			<circle cx={x + 36} cy={y + 11} r="2.4" fill="#D9A93F" />
		</g>
	{/each}
	<!-- La caja, con sus cantoneras y su cierre. -->
	<path class="t" fill="#8B2A36" d="M50 92H190V134H50Z" />
	<path class="s" d="M128 92H190V134H128Z" />
	<path class="t" fill="#D9A93F" d="M50 92H66L50 108ZM190 92H174L190 108ZM50 134H66L50 118ZM190 134H174L190 118Z" />
	<path class="t" fill="#D9A93F" d="M108 86H132V104H108Z" />
	<path class="l" d="M120 93V98M70 120H170" />
	<path class="t" fill="#F0E6CF" d="M80 108H100V116H80ZM140 108H160V116H140Z" />
	<!-- Las ruedas. -->
	{#each [84, 156] as x (x)}
		<circle class="t" cx={x} cy="146" r="18" fill="#2B2622" />
		<circle class="t" cx={x} cy="146" r="12" fill="#D9A93F" />
		<path class="l" d="M{x} 134V158M{x - 12} 146H{x + 12}M{x - 8.5} 137.5L{x + 8.5} 154.5M{x + 8.5} 137.5L{x - 8.5} 154.5" />
		<circle class="t" cx={x} cy="146" r="4" fill="#8B2A36" />
	{/each}
</svg>

<style>
	/* Al abrirse, las bandejas salen de la caja; los brazos, detrás. */
	.bandeja {
		animation: desplegar var(--dur-lenta) var(--curva-salida) backwards;
	}
	@keyframes desplegar {
		from {
			transform: var(--sale);
		}
	}
	.brazos {
		animation: aparecer var(--dur-lenta) linear backwards;
	}
	@keyframes aparecer {
		from {
			opacity: 0;
		}
	}
	:global(:root:is([data-movimiento='reducido'], [data-movimiento='ninguno'])) :is(.bandeja, .brazos) {
		animation: none;
	}
</style>
