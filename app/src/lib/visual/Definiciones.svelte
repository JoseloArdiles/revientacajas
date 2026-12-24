<script lang="ts">
	// Lo que se dibuja una vez y se reutiliza: la trama rayada de lo movido, las puntas de flecha
	// y los iconos (llave patentada, ojo, llave inglesa, gancho vacío y fotocopia). Cada estado tiene color,
	// forma **e icono**: la lámina se entiende en escala de grises (canon d.13, plan 6.9.9).
	let { prefijo }: { prefijo: string } = $props();
</script>

<defs>
	<pattern
		id="{prefijo}-rayado"
		width="9"
		height="9"
		patternUnits="userSpaceOnUse"
		patternTransform="rotate(45)"
	>
		<rect width="9" height="9" fill="var(--pizarra)" />
		<line x1="0" y1="0" x2="0" y2="9" stroke="var(--mem-movido)" stroke-width="2.5" />
	</pattern>
	<marker
		id="{prefijo}-punta-llave"
		viewBox="0 0 10 10"
		refX="9"
		refY="5"
		markerWidth="7"
		markerHeight="7"
		orient="auto-start-reverse"
	>
		<path d="M0 0 L10 5 L0 10 z" fill="var(--mem-dueno)" />
	</marker>
	<marker
		id="{prefijo}-punta-visita"
		viewBox="0 0 10 10"
		refX="9"
		refY="5"
		markerWidth="7"
		markerHeight="7"
		orient="auto-start-reverse"
	>
		<path d="M0 0 L10 5 L0 10 z" fill="var(--mem-compartido)" />
	</marker>
	<marker
		id="{prefijo}-punta-rotulo"
		viewBox="0 0 10 10"
		refX="9"
		refY="5"
		markerWidth="7"
		markerHeight="7"
		orient="auto-start-reverse"
	>
		<path d="M0 0 L10 5 L0 10 z" fill="var(--mem-compartido)" />
	</marker>
	<!-- De dónde sale la línea de un texto: en su casillero no hay más icono que este. -->
	<marker
		id="{prefijo}-ancla"
		viewBox="0 0 10 10"
		refX="5"
		refY="5"
		markerWidth="6"
		markerHeight="6"
	>
		<circle cx="5" cy="5" r="5" fill="var(--mem-compartido)" />
	</marker>
	<marker
		id="{prefijo}-punta-obra"
		viewBox="0 0 10 10"
		refX="9"
		refY="5"
		markerWidth="6"
		markerHeight="6"
		orient="auto-start-reverse"
	>
		<path d="M0 0 L10 5 L0 10 z" fill="var(--mem-mutable)" />
	</marker>
	<marker
		id="{prefijo}-punta-viaje"
		viewBox="0 0 10 10"
		refX="9"
		refY="5"
		markerUnits="userSpaceOnUse"
		markerWidth="13"
		markerHeight="13"
		orient="auto-start-reverse"
	>
		<path d="M0 0 L10 5 L0 10 z" fill="var(--texto)" />
	</marker>
	<symbol id="{prefijo}-llave" viewBox="0 0 24 24">
		<circle cx="7" cy="12" r="4.5" />
		<path d="M11.5 12H22M18 12v4M21 12v3" />
	</symbol>
	<symbol id="{prefijo}-ojo" viewBox="0 0 24 24">
		<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z" />
		<circle cx="12" cy="12" r="3" />
	</symbol>
	<symbol id="{prefijo}-llave-inglesa" viewBox="0 0 24 24">
		<path
			d="M14.7 6.3a4.2 4.2 0 0 0-5.5 5.5L3 18l3 3 6.2-6.2a4.2 4.2 0 0 0 5.5-5.5l-2.6 2.6-2.4-.6-.6-2.4z"
		/>
	</symbol>
	<symbol id="{prefijo}-fotocopia" viewBox="0 0 24 24">
		<path d="M4 3h11v14H4z" />
		<path d="M9 7h11v14H9z" fill="var(--pizarra)" />
	</symbol>
	<symbol id="{prefijo}-gancho" viewBox="0 0 24 24">
		<path d="M12 2v9a5 5 0 1 1-5 5" />
	</symbol>
</defs>
