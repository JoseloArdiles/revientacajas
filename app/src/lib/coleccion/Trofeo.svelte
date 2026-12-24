<script lang="ts">
	// Un trofeo de los que deja cada distrito al terminarlo, de pie en su estante. Es un dibujo: su nombre va debajo.
	// Los que aún no tienen el suyo son una copa con su dial, hasta que se abra su parada.
	import '#lib/caja/materiales.css';
	import './madera.css';
	import { ESMALTES } from './pinturas.ts';

	let { cual }: { cual: string } = $props();

	const id = $props.id();
</script>

<svg viewBox="0 0 120 120" aria-hidden="true" focusable="false" style:--lacre={ESMALTES.esmalte_lacre?.color}>
	<defs>
		<linearGradient id="{id}-laton">
			<stop offset="0" stop-color="var(--metal-medio)" /><stop offset=".24" stop-color="var(--metal-luz)" />
			<stop offset=".5" stop-color="var(--metal)" /><stop offset="1" stop-color="var(--metal-sombra)" />
		</linearGradient>
		<linearGradient id="{id}-luz" x2=".6" y2="1">
			<stop offset="0" stop-color="#fff" stop-opacity=".3" /><stop offset=".5" stop-color="#fff" stop-opacity="0" />
			<stop offset="1" stop-color="#000" stop-opacity=".26" />
		</linearGradient>
	</defs>
	<ellipse class="sombra" cx="62" cy="114.5" rx="44" ry="4.5" />

	{#if cual === 'trofeo_carne_de_la_banda'}
		<!-- El carné, abierto en su atril: la foto con pañuelo, tres renglones y el sello del Jefe. -->
		<path class="canto" d="M52 104H68L72 115H48Z" fill="url(#{id}-laton)" />
		<g transform="rotate(-4 60 60)">
			<rect x="12" y="19" width="97" height="80" rx="5" fill="var(--granate-canto)" />
			<rect x="12" y="16" width="97" height="80" rx="5" fill="var(--granate)" />
			<path class="hoja" d="M17 21H58V91H17ZM63 21H104V91H63Z" />
			<path d="M58 21H63V91H58Z" fill="#000" fill-opacity=".28" />
			<rect x="22" y="27" width="31" height="36" fill="var(--cardenillo)" />
			<path class="tinta" d="M24 63C25 52 31 50 37.5 50S50 52 51 63ZM37.5 32A8 8 0 1 1 37.5 48 8 8 0 0 1 37.5 32Z" />
			<path d="M30.5 50C35 54 40 54 44.5 50L46 54C40 58.5 35 58.5 29 54Z" fill="var(--placa)" />
			<path class="renglon" d="M22 71H53M22 77.5H47M22 84H51M69 29H98M69 36H92M69 43H96" />
			<g transform="rotate(-14 84 69)" fill="none" stroke="var(--lacre)">
				<circle cx="84" cy="69" r="14.5" stroke-width="2.4" /><circle cx="84" cy="69" r="10.5" />
				<path d="M84 62.5V75.5M77.5 69H90.5" stroke-width="2.2" />
			</g>
			<rect x="12" y="16" width="97" height="80" rx="5" fill="url(#{id}-luz)" />
		</g>
	{:else if cual === 'trofeo_lacre_de_apartados'}
		<!-- La puerta de un apartado de correos, con su mirilla, su número y el lacre roto colgando de la cinta. -->
		<path class="canto" d="M20 104H100L104 115H16Z" fill="var(--baquelita)" />
		<rect class="canto" x="27" y="12" width="66" height="93" rx="4" fill="url(#{id}-laton)" />
		<rect x="33" y="18" width="54" height="81" rx="2" fill="var(--chapa)" />
		<rect x="33" y="18" width="54" height="81" rx="2" fill="url(#{id}-luz)" />
		<rect class="canto" x="41" y="25" width="38" height="17" rx="2" fill="url(#{id}-laton)" />
		<text x="60" y="38">114</text>
		<path d="M57 42H63V62H57Z" fill="var(--granate-texto)" fill-opacity=".9" />
		<path
			d="M60 51C66 48 72 51 75 56S83 64 80 71 75 83 68 86 53 90 48 85 38 77 40 69 44 57 49 55 55 52 60 51Z"
			fill="var(--lacre-sombra)"
		/>
		<path
			d="M60 49C66 46 72 49 75 54S83 62 80 69 75 81 68 84 53 88 48 83 38 75 40 67 44 55 49 53 55 50 60 49Z"
			fill="var(--lacre)"
		/>
		<circle cx="60" cy="67" r="12" fill="none" stroke="var(--lacre-sombra)" stroke-width="2" />
		<path d="M60 60A4 4 0 1 1 60 68 4 4 0 0 1 60 60ZM60 68V76M60 72H64" fill="none" stroke="var(--lacre-sombra)" stroke-width="2.4" />
		<path d="M46 60Q50 54 58 53" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="2.2" stroke-linecap="round" />
	{:else if cual === 'trofeo_lupa_de_tasador'}
		<!-- La lupa de pie sobre un joyero, con la pesa de una onza al lado. -->
		<path class="canto" d="M24 101H96L100 115H20Z" fill="var(--terciopelo)" />
		<path d="M24 101H96L97 105H23Z" fill="#fff" fill-opacity=".14" />
		<rect class="canto" x="55" y="78" width="10" height="25" rx="4" fill="var(--baquelita)" />
		<rect class="canto" x="53" y="71" width="14" height="9" rx="2" fill="url(#{id}-laton)" />
		<circle cx="60" cy="41" r="33" fill="var(--metal-sombra)" />
		<circle cx="60" cy="40" r="32.5" fill="url(#{id}-laton)" />
		<circle cx="60" cy="40" r="26" fill="#dfeee8" stroke="var(--metal-sombra)" />
		<!-- Dentro, muy grande, la aguja de una balanza en su sitio. -->
		<g fill="none" stroke="var(--tinta-esfera)" stroke-width="2.2">
			<path d="M42 54A20 20 0 0 1 78 54" /><path d="M45 47 48 49M52 41.5 54 44.5M60 39V43M68 41.5 66 44.5M75 47 72 49" />
			<path d="M60 58V34" stroke="var(--granate)" stroke-width="2.6" />
		</g>
		<path d="M39 36A22 22 0 0 1 56 19" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" />
		<path class="canto" d="M78 101V91H82V88H88V91H92V101Z" fill="url(#{id}-laton)" />
	{:else if cual === 'trofeo_banco_de_trabajo'}
		<!-- El banco: la llave recién limada en el tornillo, la rueda que ya está lista y el martillo en la balda. -->
		<path class="canto" d="M20 74H34V115H20ZM86 74H100V115H86Z" fill="var(--tabla)" />
		<path class="canto" d="M16 99H104V106H16Z" fill="var(--tabla)" />
		<path d="M45 93H76V96.5H45Z" fill="var(--placa)" />
		<path class="canto" d="M70 88H76L82 90V96L76 99H70Z" fill="var(--hierro-claro)" />
		<path class="canto" d="M34 74H86V88H34Z" fill="var(--tabla-sombra)" />
		<path class="canto" d="M39 77H81V85H39Z" fill="var(--tabla)" />
		<circle class="canto" cx="60" cy="81" r="3" fill="url(#{id}-laton)" />
		<g fill="none" stroke="var(--metal-sombra)">
			<circle cx="84" cy="44" r="15" stroke-width="7" stroke-dasharray="5.2 2.654" />
			<circle cx="84" cy="44" r="15" stroke="var(--metal)" stroke-width="5" stroke-dasharray="3.4 4.454" stroke-dashoffset="-.9" />
			<circle cx="84" cy="44" r="13.5" fill="url(#{id}-laton)" />
			<circle cx="84" cy="44" r="8" stroke-width="5" stroke-dasharray="8.57 4" />
			<circle cx="84" cy="44" r="1" stroke-width="2" />
		</g>
		<g fill="none" stroke-linecap="round">
			<path d="M35 23V7M35 9H42M35 15H40" stroke="var(--metal-sombra)" stroke-width="7" />
			<circle cx="35" cy="31" r="7" stroke="var(--metal-sombra)" stroke-width="6.5" />
			<path d="M35 23V7M35 9H42M35 15H40" stroke="var(--metal-claro)" stroke-width="4.5" />
			<circle cx="35" cy="31" r="7" stroke="var(--metal-claro)" stroke-width="4" />
			<path d="M59 40V56" stroke="var(--hierro-sombra)" stroke-width="5" />
			<path d="M59 40V56" stroke="var(--hierro-luz)" stroke-width="3" />
		</g>
		<path class="canto" d="M48 45H62V51H48Z" fill="var(--hierro-claro)" />
		<path class="canto" d="M20 36H32.5V54H37.5V36H50V54L46 63H24L20 54Z" fill="var(--hierro-claro)" />
		<path d="M22 38H30.5V41H22ZM39.5 38H48V41H39.5Z" fill="var(--hierro-luz)" />
		<path d="M20 36H32.5V54H37.5V36H50V54L46 63H24L20 54Z" fill="url(#{id}-luz)" />
		<path class="canto" d="M10 62H110V74H10Z" fill="var(--tabla)" />
		<path d="M10.5 62.5H109.5V65.5H10.5Z" fill="#fff" fill-opacity=".2" />
	{:else if cual === 'trofeo_billete_de_tranvia'}
		<!-- El billete, capicúa y picado, que alguien dejó cogido en el gatillo de la palanca de freno. -->
		<path class="canto" d="M14 104H106L110 115H10Z" fill="var(--baquelita)" />
		<path class="canto" d="M29 96A35 35 0 0 1 99 96H88A24 24 0 0 0 40 96Z" fill="var(--hierro-claro)" />
		<path d="M32.5 96A31.5 31.5 0 0 1 95.5 96" fill="none" stroke="var(--hierro-sombra)" stroke-width="5" stroke-dasharray="2.4 6.6" />
		<g transform="rotate(-9 44 44)">
			<path
				class="canto"
				fill-rule="evenodd"
				d="M22 5H66A4 4 0 0 0 70 9V75A4 4 0 0 0 66 79H22A4 4 0 0 0 18 75V9A4 4 0 0 0 22 5ZM29 64A4.5 4.5 0 1 1 29 73 4.5 4.5 0 0 1 29 64ZM57 52A4.5 4.5 0 1 1 57 61 4.5 4.5 0 0 1 57 52Z"
				fill="var(--marfil-esfera)"
			/>
			<path d="M22 10H66V30H22Z" fill="var(--chapa)" />
			<path
				fill-rule="evenodd"
				fill="var(--marfil-esfera)"
				d="M31 15H57Q60 15 60 18V25H28V18Q28 15 31 15ZM31 17.500V21H36V17.500ZM38.5 17.500V21H43.500V17.500ZM46 17.500V21H51V17.500ZM53.5 17.500V21H57.500V17.500ZM35 23.500A2.5 2.5 0 1 1 35 28.5 2.5 2.5 0 0 1 35 23.500ZM53 23.500A2.5 2.5 0 1 1 53 28.5 2.5 2.5 0 0 1 53 23.500Z"
			/>
			<path d="M40 16 51 11.5M47 11.5H56" stroke="var(--marfil-esfera)" stroke-width="1.6" />
			<text x="44" y="45">4114</text>
			<path class="renglon" d="M23 51H47M23 57H49M38 68.500H65M38 74H58" />
			<path d="M22 5H66A4 4 0 0 0 70 9V75A4 4 0 0 0 66 79H22A4 4 0 0 0 18 75V9A4 4 0 0 0 22 5Z" fill="url(#{id}-luz)" />
		</g>
		<g fill="none" stroke-linecap="round">
			<path d="M64 95 88 24" stroke="var(--metal-sombra)" stroke-width="9.5" />
			<path d="M64 95 88 24" stroke="var(--metal)" stroke-width="7" />
			<path d="M62.5 94 86.5 23.5" stroke="var(--metal-luz)" stroke-width="2" />
			<path d="M66 66 76 36 79 33" stroke="var(--hierro-sombra)" stroke-width="5" />
			<path d="M66 66 76 36 79 33" stroke="var(--hierro-luz)" stroke-width="2.6" />
		</g>
		<circle class="canto" cx="90" cy="18" r="11.5" fill="var(--baquelita)" />
		<path d="M82.5 17A8 8 0 0 1 90 10" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="2.6" stroke-linecap="round" />
		<path class="canto" d="M22 95H102V105H22Z" fill="url(#{id}-laton)" />
		<circle class="canto" cx="64" cy="94" r="7.5" fill="url(#{id}-laton)" />
		<circle cx="64" cy="94" r="2.4" fill="var(--metal-sombra)" />
	{:else if cual === 'trofeo_llave_patentada'}
		<!-- La llave, puesta en un trozo de su taquilla, con la chapa colgando: el número, lo que hay y lo que cabe. -->
		<path class="canto" d="M14 104H106L110 115H10Z" fill="var(--baquelita)" />
		<path d="M66 30C78 25 93 28 97 43" fill="none" stroke="var(--metal-medio)" stroke-width="4" stroke-linecap="round" stroke-dasharray="1.5 5" />
		<g transform="translate(2 -4) rotate(7 95 50)">
			<path
				class="canto"
				fill-rule="evenodd"
				d="M88 42H102L110 50V80A4 4 0 0 1 106 84H84A4 4 0 0 1 80 80V50ZM95 45.5A3.5 3.5 0 1 0 95 52.5 3.5 3.5 0 0 0 95 45.5Z"
				fill="var(--marfil-esfera)"
			/>
			<text class="grande" x="95" y="69">08</text>
			<path class="renglon" d="M85 74.5H105M85 79H98" />
			<path d="M88 42H102L110 50V80A4 4 0 0 1 106 84H84A4 4 0 0 1 80 80V50Z" fill="url(#{id}-luz)" />
		</g>
		<path class="canto" d="M50 62H73V68H66V72H73V86H67V80H62V86H56V77H50Z" fill="url(#{id}-laton)" />
		<path class="canto" d="M39 48H51V98H39Z" fill="url(#{id}-laton)" />
		<path class="canto" d="M34 47H56V53H34ZM36.5 56H53.5V60H36.5Z" fill="url(#{id}-laton)" />
		<g fill="none" stroke-linejoin="round">
			<path d="M34.5 17A10.5 10.5 0 0 1 55.5 17 10.5 10.5 0 0 1 55.5 38 10.5 10.5 0 0 1 34.5 38 10.5 10.5 0 0 1 34.5 17Z" stroke="var(--metal-sombra)" stroke-width="10" />
			<path d="M34.5 17A10.5 10.5 0 0 1 55.5 17 10.5 10.5 0 0 1 55.5 38 10.5 10.5 0 0 1 34.5 38 10.5 10.5 0 0 1 34.5 17Z" stroke="url(#{id}-laton)" stroke-width="8" />
			<path d="M37 14A8 8 0 0 1 47 9M27 32A8 8 0 0 1 28 22" stroke="#fff" stroke-opacity=".6" stroke-width="2.4" stroke-linecap="round" />
		</g>
		<path class="canto" d="M19 90H36V98H54V90H87L91 105H15Z" fill="var(--chapa)" />
		<path d="M19 90H36V98H54V90H87L91 105H15Z" fill="url(#{id}-luz)" />
		<path d="M61 94.5H83M61 100H84" stroke="var(--chapa-sombra)" stroke-width="2.6" />
	{:else if cual === 'trofeo_pase_de_visita'}
		<!-- El pase, con su ojo y su contorno discontinuo, detrás de un cristal: se mira, pero ya no se lo lleva nadie. -->
		<path class="canto" d="M14 104H106L110 115H10Z" fill="var(--baquelita)" />
		<path class="canto" d="M32 92H42L46 105H28ZM78 92H88L92 105H74Z" fill="url(#{id}-laton)" />
		<path class="canto" fill-rule="evenodd" d="M15 9H105V98H15ZM23 17V90H97V17Z" fill="var(--tabla)" />
		<path d="M15 9 23 17V90L15 98ZM15 98 23 90H97L105 98Z" fill="#000" fill-opacity=".22" />
		<path d="M15.500 9.500H104.500L102 12H18Z" fill="#fff" fill-opacity=".25" />
		<path d="M23.500 17.500H96.500V89.500H23.500Z" fill="var(--granate)" stroke="url(#{id}-laton)" stroke-width="2.4" />
		<path d="M60 18V24L45 33M60 24 75 33" fill="none" stroke="var(--placa)" stroke-width="2.4" />
		<circle cx="60" cy="24" r="2.600" fill="url(#{id}-laton)" />
		<path class="canto" d="M33 31H87A4 4 0 0 1 91 35V80A4 4 0 0 1 87 84H33A4 4 0 0 1 29 80V35A4 4 0 0 1 33 31Z" fill="var(--marfil-esfera)" />
		<path d="M32.500 34.500H87.500V80.500H32.500Z" fill="none" stroke="var(--cardenillo)" stroke-width="2" stroke-dasharray="4.200 3" />
		<text x="60" y="48.500">Visita</text>
		<path d="M41 62C49 51.500 71 51.500 79 62 71 72.500 49 72.500 41 62Z" fill="#fff" stroke="var(--tinta-esfera)" stroke-width="2.4" />
		<circle cx="60" cy="62" r="6.800" fill="var(--cardenillo)" />
		<circle cx="60" cy="62" r="3" fill="var(--tinta-esfera)" />
		<path class="renglon" d="M45 76H75" />
		<path d="M25 19H50L25 58ZM58 19H64L25 80V70Z" fill="#fff" fill-opacity=".13" />
		<path class="canto" d="M15 9H28L15 22ZM92 9H105V22ZM15 85 28 98H15ZM105 85V98H92Z" fill="url(#{id}-laton)" />
	{:else}
		<path class="canto" d="M34 100H86L92 115H28Z" fill="var(--baquelita)" />
		<path class="canto" d="M55 74H65V90L74 100H46L55 90Z" fill="url(#{id}-laton)" />
		<path d="M32 26C12 24 14 52 40 58M88 26C108 24 106 52 80 58" fill="none" stroke="var(--metal-medio)" stroke-width="5" />
		<path class="canto" d="M30 16H90C90 52 82 74 60 76 38 74 30 52 30 16Z" fill="url(#{id}-laton)" />
		<circle class="canto" cx="60" cy="41" r="15" fill="var(--marfil-esfera)" />
		<circle cx="60" cy="41" r="11.5" fill="none" stroke="var(--tinta-esfera)" stroke-width="3" stroke-dasharray="1.2 6.020" />
		<path d="M60 31 63.5 42H56.5Z" fill="var(--bronce)" />
	{/if}
</svg>

<style>
	svg {
		--lacre-sombra: color-mix(in oklab, var(--lacre), black 24%);
		/* Más clara que la del estante: si no, el banco se perdería. */
		--tabla: color-mix(in oklab, var(--madera), var(--placa) 42%);
		--tabla-sombra: color-mix(in oklab, var(--madera), var(--placa) 18%);
		display: block;
		width: 100%;
		height: auto;
	}
	.sombra {
		fill: rgb(0 0 0 / 0.45);
	}
	.canto {
		stroke: var(--metal-sombra);
	}
	.hoja {
		fill: var(--marfil-esfera);
	}
	.tinta {
		fill: var(--tinta-esfera);
	}
	.renglon {
		fill: none;
		stroke: var(--tinta-esfera);
		stroke-width: 2.4;
		stroke-opacity: 0.55;
	}
	text {
		fill: var(--tinta-esfera);
		font: 700 14px var(--fuente-titulos);
		text-anchor: middle;
	}
	.grande {
		font-size: 17px;
	}
</style>
