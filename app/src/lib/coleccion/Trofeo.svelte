<script lang="ts">
	// Un trofeo de los que deja cada distrito al terminarlo, de pie en su estante. Es un dibujo: su nombre va debajo.
	// Los que aún no tienen el suyo son una copa con su dial, hasta que se abra su parada.
	import '#lib/caja/materiales.css';
	import './madera.css';
	import { ESMALTES } from './pinturas.ts';

	let { cual }: { cual: string } = $props();

	const id = $props.id();
	/** Un piñón de trece dientes gordos, con el centro ahí: 46 de radio hasta la punta y 37 hasta el fondo. */
	const dentada = (x: number, y: number) => {
		const en = (vueltas: number, radio: number) =>
			`${(x + radio * Math.sin(2 * Math.PI * vueltas)).toFixed(1)} ${(y - radio * Math.cos(2 * Math.PI * vueltas)).toFixed(1)}`;
		const diente = (i: number) => [[-0.29, 37], [-0.17, 46], [0.17, 46], [0.29, 37]].map(([parte, radio]) => en((i + parte!) / 13, radio!)).join(' ');
		return `M${Array.from({ length: 13 }, (_, i) => diente(i)).join('L')}Z`;
	};
</script>

<svg viewBox="0 0 120 120" aria-hidden="true" focusable="false" style:--lacre={ESMALTES.esmalte_lacre?.color} style:--telegrafo={ESMALTES.esmalte_azul_telegrafo?.color}>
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
	{:else if cual === 'trofeo_ficha_de_la_jefatura'}
		<!-- Tu ficha, asomando de su cajón: las dos fotos con pañuelo, todos los renglones escritos y el lacre sin romper. -->
		<g transform="rotate(-3 60 60)">
			<path class="canto" d="M21 13H57L61 6H93L97 13H99A3 3 0 0 1 102 16V92H18V16A3 3 0 0 1 21 13Z" fill="var(--marfil-esfera)" />
			<path d="M64.500 8.500H89.500V13H64.500Z" fill="var(--granate)" />
			<path d="M23.500 19H57.500V55H23.500ZM62.500 19H96.500V55H62.500Z" fill="var(--cardenillo)" />
			<path d="M23.500 25H57.500M23.500 32H57.500M23.500 39H57.500M23.500 46H57.500M62.500 25H96.500M62.500 32H96.500M62.500 39H96.500M62.500 46H96.500" stroke="#fff" stroke-opacity=".3" />
			<path
				class="tinta"
				d="M26 55C27 45 33 43.500 40.500 43.500S54 45 55 55ZM40.500 24A8 9 0 1 1 40.500 42 8 9 0 0 1 40.500 24ZM65.500 55C66 47 72 44 79 43.500 88 44 94 46 94.500 55ZM74 43 73.500 39.500 70.500 39 70.500 36 68.500 34.500 71 31.500C71 21 88 21 88 32.500 88 38 86 40 85.500 43Z"
			/>
			<path d="M33 43C38 47.500 43 47.500 48 43L49.500 47.500C43.500 52 37.500 52 31.500 47.500ZM72 43C77 46 82 45.500 86.500 41.500L88.500 45.500 95 44 92 49 86 47.500C81 50.500 76 50 71 47Z" fill="var(--placa)" />
			<path class="renglon" d="M24 61.500H31M35 61.500H66M24 68H31M35 68H60M24 74.500H31M35 74.500H64" />
			<path d="M21 13H57L61 6H93L97 13H99A3 3 0 0 1 102 16V92H18V16A3 3 0 0 1 21 13Z" fill="url(#{id}-luz)" />
			<path d="M84 58C89 56 95 59 96.500 64S98 74 94 78 84 82.500 79 80 72 73 73 67 78 59 84 58Z" fill="var(--lacre-sombra)" />
			<path d="M84 56.500C89 54.500 95 57.500 96.500 62.500S98 72.500 94 76.500 84 81 79 78.500 72 71.500 73 65.500 78 57.500 84 56.500Z" fill="var(--lacre)" />
			<circle cx="85" cy="68" r="7.500" fill="none" stroke="var(--lacre-sombra)" stroke-width="1.8" />
			<path d="M81.500 68 84.500 71 89 65" fill="none" stroke="var(--lacre-sombra)" stroke-width="2.4" />
			<path d="M76.500 64Q78.500 59.500 83.500 59" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="1.8" stroke-linecap="round" />
		</g>
		<path class="canto" d="M9 83H111V89H9Z" fill="var(--hierro-luz)" />
		<path class="canto" d="M11 87H109V115H11Z" fill="var(--hierro-claro)" />
		<path d="M11 87H109V115H11Z" fill="url(#{id}-luz)" />
		<path class="canto" d="M41 90H79V106H41Z" fill="url(#{id}-laton)" />
		<path d="M44 92.500H76V103.500H44Z" fill="var(--marfil-esfera)" />
		<text x="60" y="103">Tú</text>
		<path class="canto" d="M46 108.500H74V112H46Z" fill="url(#{id}-laton)" />
		<path class="canto" d="M20 95A3 3 0 1 1 20 101 3 3 0 0 1 20 95ZM100 95A3 3 0 1 1 100 101 3 3 0 0 1 100 95Z" fill="var(--hierro-luz)" />
	{:else if cual === 'trofeo_ficha_del_casino'}
		<!-- Una ficha de la ruleta, de canto en su pie de latón, y otras tres que se han quedado encima de la peana. -->
		<path class="canto" d="M14 104H106L110 115H10Z" fill="var(--baquelita)" />
		<path d="M14.500 104.500H105.500L106.500 107H13.500Z" fill="#fff" fill-opacity=".16" />
		<path class="canto" d="M36 88H46L50 105H28ZM70 88H80L88 105H66Z" fill="url(#{id}-laton)" />
		<g transform="rotate(-9 57 55)">
			<circle class="canto" cx="64" cy="56" r="46" fill="var(--lacre-sombra)" />
			<circle cx="64" cy="56" r="42.500" fill="none" stroke="var(--marfil-sombra)" stroke-width="6" stroke-dasharray="13 20.379" stroke-dashoffset="6.5" />
			<circle class="canto" cx="57" cy="55" r="46" fill="var(--lacre)" />
			<circle cx="57" cy="55" r="39.500" fill="none" stroke="var(--marfil-esfera)" stroke-width="12" stroke-dasharray="13 18.023" stroke-dashoffset="6.5" />
			<circle cx="57" cy="55" r="33" fill="var(--lacre)" stroke="var(--lacre-sombra)" stroke-width="1.6" />
			<circle cx="57" cy="55" r="29" fill="none" stroke="var(--marfil-esfera)" stroke-width="2.4" stroke-linecap="round" stroke-dasharray="0 6.074" />
			<circle class="canto" cx="57" cy="55" r="24.500" fill="var(--marfil-esfera)" />
			<path class="canto" d="M57 38 61.2 49.2 73.2 49.7 63.8 57.2 67 68.8 57 62.2 47 68.8 50.2 57.2 40.8 49.7 52.8 49.2Z" fill="url(#{id}-laton)" />
			<circle cx="57" cy="55" r="46" fill="url(#{id}-luz)" />
			<path d="M20 40A40 40 0 0 1 40 19" fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="3" stroke-linecap="round" />
		</g>
		<path class="canto" d="M32 97H82L85 105H29Z" fill="url(#{id}-laton)" />
		<path class="canto" d="M82 98V104.500A13 4.500 0 0 0 108 104.500V98Z" fill="var(--chapa)" />
		<path class="canto" d="M80 91V98A13 4.500 0 0 0 106 98V91Z" fill="var(--lacre)" />
		<path class="canto" d="M83 84V91A13 4.500 0 0 0 109 91V84Z" fill="var(--tinta-esfera)" />
		<path d="M82 103A13 4.500 0 0 0 108 103M80 96.500A13 4.500 0 0 0 106 96.500M83 89.500A13 4.500 0 0 0 109 89.500" fill="none" stroke="var(--marfil-esfera)" stroke-width="3.600" stroke-dasharray="4 5.200" stroke-dashoffset="-4" />
		<ellipse class="canto" cx="96" cy="84" rx="13" ry="4.500" fill="var(--tinta-esfera)" />
		<ellipse cx="96" cy="84" rx="8" ry="2.600" fill="var(--marfil-esfera)" />
	{:else if cual === 'trofeo_sello_del_ayuntamiento'}
		<!-- El sello de goma en su tampón, con el mango gastado, y detrás la instancia que acaba de sellar. -->
		<path class="canto" d="M12 104H109L112 115H8Z" fill="var(--baquelita)" />
		<path d="M12.500 104.500H108.500L109.500 107H11.500Z" fill="#fff" fill-opacity=".16" />
		<g transform="rotate(-6 40 104)">
			<path class="canto" d="M14 12H56L68 24V104H14Z" fill="var(--marfil-esfera)" />
			<path class="canto" d="M56 12V24H68Z" fill="var(--marfil-sombra)" />
			<path class="renglon" d="M21 23H48M21 31H60M21 39H60M21 47H52M21 88H50M21 96H44" />
			<g transform="rotate(-9 38 67)" fill="none" stroke="var(--lacre)">
				<rect x="16.500" y="56" width="45" height="21" rx="3" stroke-width="2.600" />
				<rect x="19.500" y="59" width="39" height="15" rx="1.500" stroke-width="1" />
				<text class="sellado" x="39" y="69.700" stroke="none">Público</text>
			</g>
			<path d="M14 12H56L68 24V104H14Z" fill="url(#{id}-luz)" />
		</g>
		<g transform="translate(-3)">
			<path class="canto" d="M46 94H112V105H46Z" fill="var(--chapa)" />
			<path d="M46 94H112V105H46Z" fill="url(#{id}-luz)" />
			<path class="canto" d="M50 90H108V95H50Z" fill="var(--lacre-sombra)" />
			<path class="canto" d="M54 86H104V91H54Z" fill="var(--lacre)" />
			<path class="canto" d="M54 72H104A3 3 0 0 1 107 75V87H51V75A3 3 0 0 1 54 72Z" fill="var(--tabla)" />
			<path d="M54 72.500H104A3 3 0 0 1 106.500 75H51.500A3 3 0 0 1 54 72.500Z" fill="#fff" fill-opacity=".28" />
			<path class="canto" d="M63 77H95V84H63Z" fill="url(#{id}-laton)" />
			<path class="canto" d="M73 58C73 50 64 45 62 32 60 15 68 6 79 6S98 15 96 32C94 45 85 50 85 58Z" fill="var(--tabla)" />
			<path d="M73 58C73 50 64 45 62 32 60 15 68 6 79 6S98 15 96 32C94 45 85 50 85 58Z" fill="url(#{id}-luz)" />
			<path d="M62.500 34Q79 41 95.500 34M64.500 40.500Q79 47 93.500 40.500" fill="none" stroke="var(--tabla-sombra)" stroke-width="2" />
			<path d="M67.500 26C67 18 70 12.500 76 11" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="3" stroke-linecap="round" />
			<path class="canto" d="M70 57H88V62H70ZM72 62H86L91 73H67Z" fill="url(#{id}-laton)" />
		</g>
	{:else if cual === 'trofeo_resguardo_numero_8'}
		<!-- La chapa del guardarropa, colgada de su gancho por el cordón, que acaba en una borla. -->
		<path class="canto" d="M8 104H109L113 115H4Z" fill="var(--baquelita)" />
		<path d="M8.500 104.500H108.500L109.500 107H7.500Z" fill="#fff" fill-opacity=".16" />
		<path d="M18 99V34C18 8 56 0 58 17" fill="none" stroke="var(--metal-sombra)" stroke-width="7" stroke-linecap="round" />
		<path d="M18 99V34C18 8 56 0 58 17" fill="none" stroke="var(--metal-medio)" stroke-width="5" stroke-linecap="round" />
		<path d="M17 100V34C17.500 20 30 11 42 9.500" fill="none" stroke="var(--metal-luz)" stroke-width="1.600" stroke-linecap="round" />
		<path class="canto" d="M10 98H26L29 104.500H7Z" fill="url(#{id}-laton)" />
		<!-- La borla cae por detrás de la chapa. -->
		<path class="cordon" d="M58 19C78 15 100 26 102 54" />
		<path class="canto" d="M97 62H107L110 88C105 91 99 91 94 88Z" fill="var(--lacre)" />
		<path d="M98.500 64 97 88M102 64V89M105.500 64 107 88" fill="none" stroke="var(--lacre-sombra)" stroke-width="1.400" />
		<path class="canto" d="M96 60H108V65H96Z" fill="url(#{id}-laton)" />
		<circle class="canto" cx="102" cy="56" r="5" fill="var(--lacre)" />
		<g transform="rotate(-5 58 17)">
			<circle cx="60.500" cy="68.500" r="35" fill="var(--metal-sombra)" />
			<circle class="canto" cx="58" cy="67" r="35" fill="url(#{id}-laton)" />
			<circle cx="58" cy="67" r="29.500" fill="none" stroke="var(--metal-luz)" stroke-opacity=".8" stroke-width="3" />
			<circle cx="58" cy="67" r="29.500" fill="none" stroke="var(--metal-sombra)" stroke-width="1.600" />
			<text class="ocho" x="59" y="86" style:fill="var(--metal-luz)">8</text>
			<text class="ocho" x="58" y="85">8</text>
			<circle cx="58" cy="67" r="35" fill="url(#{id}-luz)" />
			<path d="M30 57A30 30 0 0 1 43 41" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="3" stroke-linecap="round" />
			<circle cx="58" cy="40" r="4.500" fill="var(--terciopelo)" stroke="var(--metal-sombra)" stroke-width="1.500" />
			<path class="cordon" d="M57 40C48 32 50 22 58 18M59 40C68 32 66 22 58 18" />
		</g>
		<circle class="canto" cx="58" cy="19" r="4" fill="var(--lacre)" />
	{:else if cual === 'trofeo_telegrama_enmarcado'}
		<!-- El telegrama que volvió, enmarcado: la franja de aviso, el motivo en tiras pegadas y el sello. Delante, el cartucho en el que vino. -->
		<path class="canto" d="M4 9H116V113H4Z" fill="url(#{id}-laton)" />
		<path d="M4 9 13 18V104L4 113ZM4 113 13 104H107L116 113Z" fill="#000" fill-opacity=".2" />
		<path d="M4.500 9.500H115.500L112 13H8Z" fill="#fff" fill-opacity=".35" />
		<path class="canto" d="M13 18H107V104H13Z" fill="var(--telegrafo)" />
		<g transform="rotate(-2 60 58)">
			<path class="canto" d="M19 25H101V93H19Z" fill="var(--marfil-esfera)" />
			<path d="M19.500 25.500H100.500V40.500H19.500Z" fill="var(--lacre)" />
			<path d="M20.500 43.500H100" fill="none" stroke="var(--lacre)" stroke-width="3" stroke-dasharray="4 3.900" />
			<text class="telegrama" x="60" y="37">Telegrama</text>
			<!-- Lo que escribe el aparato sale en una tira, que se corta y se pega por renglones. -->
			<path d="M24 49.500H91V56.500H24ZM24 60.500H82V67.500H24ZM24 71.500H50V78.500H24Z" fill="#fff" stroke="var(--marfil-sombra)" stroke-width=".8" />
			<path class="renglon" d="M27 53H41M44 53H62M65 53H88M27 64H49M52 64H64M67 64H79M27 75H46" />
			<path d="M19 25H101V93H19Z" fill="url(#{id}-luz)" />
			<g transform="rotate(-11 68 76)" fill="none" stroke="var(--lacre)">
				<rect x="38.500" y="66" width="59" height="20" rx="3" fill="var(--marfil-esfera)" fill-opacity=".72" stroke-width="2.800" />
				<rect x="41.800" y="69.300" width="52.400" height="13.400" rx="1.500" stroke-width="1" />
				<text class="devuelto" x="68" y="79.700" stroke="none">Devuelto</text>
			</g>
		</g>
		<path d="M14 19H42L14 63ZM50 19H57L14 86.500V75.500Z" fill="#fff" fill-opacity=".14" />
		<path class="canto" d="M66 100H104V114H66Z" fill="var(--granate)" />
		<path d="M66.500 101.500H103.500V104H66.500Z" fill="#fff" fill-opacity=".28" />
		<path class="canto" d="M73 100H77V114H73ZM93 100H97V114H93Z" fill="url(#{id}-laton)" />
		<path class="canto" d="M60 98.500H67V115H60ZM103 98.500H110V115H103Z" fill="var(--baquelita)" />
	{:else if cual === 'trofeo_insignia_del_gremio'}
		<!-- El escudo de la puerta de los cerrajeros: chapa de latón, esmalte de dos colores, la llave y el martillo cruzados, y la cinta con el oficio. -->
		<path class="canto" d="M22 104H98L103 115H17Z" fill="var(--baquelita)" />
		<path d="M22.500 104.500H97.500L98.500 107H21.500Z" fill="#fff" fill-opacity=".16" />
		<path class="canto" d="M52 92H68L73 105H47Z" fill="url(#{id}-laton)" />
		<path d="M21 11C35 15 50 13 63 6 76 13 91 15 105 11V54C105 77 84 92 63 102 42 92 21 77 21 54Z" fill="var(--metal-sombra)" />
		<path class="canto" d="M18 8C32 12 47 10 60 3 73 10 88 12 102 8V51C102 75 81 90 60 100 39 90 18 75 18 51Z" fill="url(#{id}-laton)" />
		<path d="M60 12C49 18 37 19 26 17V51C26 69 42 82 60 91Z" fill="var(--chapa)" />
		<path d="M60 12C71 18 83 19 94 17V51C94 69 78 82 60 91Z" fill="var(--lacre)" />
		<path d="M60 12V91" fill="none" stroke="var(--metal)" stroke-width="2.400" />
		<path d="M60 12C71 18 83 19 94 17V51C94 69 78 82 60 91 42 82 26 69 26 51V17C37 19 49 18 60 12Z" fill="none" stroke="var(--metal-sombra)" stroke-width="1.600" />
		<!-- El martillo, por detrás; la llave, por delante. -->
		<g transform="translate(60 49) rotate(-45)">
			<path class="canto" d="M-3-24H3L4 34H-4Z" fill="var(--tabla)" />
			<path class="canto" d="M-9-36H6V-33H9A7.500 7.500 0 0 1 9-19H6V-16H-9Z" fill="var(--hierro-luz)" />
			<path d="M-8.500-35.500H5.500V-31H-8.500Z" fill="#fff" fill-opacity=".35" />
			<path class="canto" d="M-19-37H-10V-15H-19Z" fill="var(--hierro-claro)" />
			<path d="M-17-35V-17" fill="none" stroke="#fff" stroke-opacity=".5" stroke-width="1.600" stroke-linecap="round" />
		</g>
		<g transform="translate(60 49) rotate(45)">
			<path class="canto" d="M-3.200-17H3.200V34H-3.200ZM3.200 16H14V21H9V25H14V31H3.200Z" fill="var(--metal-claro)" />
			<path class="canto" d="M-7-18H7V-13H-7Z" fill="var(--metal-claro)" />
			<circle cy="-27" r="8.500" fill="none" stroke="var(--metal-sombra)" stroke-width="7.500" />
			<circle cy="-27" r="8.500" fill="none" stroke="var(--metal-claro)" stroke-width="5.500" />
			<path d="M-7-31A8.500 8.500 0 0 1 0-35.500M-1.500-12V32" fill="none" stroke="#fff" stroke-opacity=".55" stroke-width="1.600" stroke-linecap="round" />
		</g>
		<path d="M18 8C32 12 47 10 60 3 73 10 88 12 102 8V51C102 75 81 90 60 100 39 90 18 75 18 51Z" fill="url(#{id}-luz)" />
		<path d="M21.500 48V12.500C34 15.500 47 14 59 7.500" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="2" stroke-linecap="round" />
		<!-- La cinta, con las puntas dobladas por detrás. -->
		<path class="canto" d="M4 80 22 84V100L4 97 10 89ZM116 80 98 84V100L116 97 110 89Z" fill="var(--marfil-sombra)" />
		<path class="canto" d="M13 78Q60 92 107 78V94Q60 108 13 94Z" fill="var(--marfil-esfera)" />
		<path id="{id}-cinta" d="M13 90.500Q60 104.500 107 90.500" fill="none" />
		<text class="oficio"><textPath href="#{id}-cinta" startOffset="50%">Cerrajeros</textPath></text>
	{:else if cual === 'trofeo_engranaje_de_la_torre'}
		<!-- Un piñón macizo de la torre, de pie en su cuna, con el hilo de latón enrollado en el cubo. El cabo sale entre dos dientes y cae en la peana. -->
		<path class="canto" d="M14 104H106L110 115H10Z" fill="var(--baquelita)" />
		<path d="M14.500 104.500H105.500L106.500 107H13.500Z" fill="#fff" fill-opacity=".16" />
		<path class="canto" d="M34 93H46L50 105H26ZM70 93H82L90 105H66Z" fill="url(#{id}-laton)" />
		<!-- El canto, que es ancho: la misma silueta, corrida poco a poco. -->
		{#each [6, 4.500, 3, 1.500] as corre (corre)}<path d={dentada(57 + corre, 51 + corre * 0.25)} fill="var(--metal-sombra)" />{/each}
		<path class="canto" d={dentada(57, 51)} fill="url(#{id}-laton)" />
		<path d={dentada(57, 51)} fill="url(#{id}-luz)" />
		<path d="M23 38A36.500 36.500 0 0 1 41 18.200" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="2.600" stroke-linecap="round" />
		<!-- Las vueltas del hilo, cada una con su brillo, y el cubo que las sujeta, con el cuadradillo de su eje. -->
		<circle class="canto" cx="57" cy="51" r="31" fill="var(--bronce)" />
		<circle cx="57" cy="51" r="21" fill="none" stroke="#000" stroke-opacity=".42" stroke-width="19" />
		{#each [26.500, 22.400, 18.300, 14.200] as r (r)}
			<circle cx="57" cy="51" {r} fill="none" stroke="var(--metal-claro)" stroke-width="3" />
			<path d="M{(57 - r * 0.96).toFixed(1)} {(51 - r * 0.28).toFixed(1)}A{r} {r} 0 0 1 {(57 - r * 0.17).toFixed(1)} {(51 - r * 0.985).toFixed(1)}" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="1.400" stroke-linecap="round" />
		{/each}
		<circle class="canto" cx="57" cy="51" r="11" fill="url(#{id}-laton)" />
		<circle cx="57" cy="51" r="11" fill="url(#{id}-luz)" />
		<path class="canto" d="M53 47H61V55H53Z" fill="var(--baquelita)" />
		<path class="hilo borde" d="M57 24.500C76 23.500 92 32 103.500 44 112 53 104 63 101 72 98 82 108 88 107 97 106 105 92 107 90 100 88.500 94 97 93 99 98" />
		<path class="hilo" d="M57 24.500C76 23.500 92 32 103.500 44 112 53 104 63 101 72 98 82 108 88 107 97 106 105 92 107 90 100 88.500 94 97 93 99 98" />
	{:else if cual === 'trofeo_maqueta_del_banco'}
		<!-- La maqueta del Banco, en cartón y sobre su tablero, con las dos luces de los ensayos: la verde, con su ✓, y la roja, con su ✕. -->
		<path class="canto" d="M14 104H106L110 115H10Z" fill="var(--baquelita)" />
		<path d="M14.500 104.500H105.500L106.500 107H13.500Z" fill="#fff" fill-opacity=".16" />
		<path class="canto" d="M4 96.500H116V104.500H4Z" fill="var(--tabla)" />
		<path d="M4.500 97H115.500V99H4.500Z" fill="#fff" fill-opacity=".22" />
		<g transform="translate(4.600 14.900) scale(.68)">
			<path class="canto" d="M80 20V2H94L90 6.500 94 11H80" fill="var(--lacre)" />
			<path class="canto" d="M58 33A22 20 0 0 1 102 33Z" fill="var(--cardenillo)" />
			<path d="M80 13V30M69 16C66 20 64 25 63 31M91 16C94 20 96 25 97 31" fill="none" stroke="#000" stroke-opacity=".28" stroke-width="1.600" />
			<!-- El grueso, que se le ve por la derecha. -->
			<path class="canto" d="M142 58 150 53V103L142 108ZM80 22 88 17 156 43V53L148 58V48Z" fill="var(--marfil-sombra)" />
			<path class="canto" d="M18 58H142V108H18Z" fill="var(--carton)" />
			<path d="M36 68H42V81H36ZM36 88H42V101H36ZM118 68H124V81H118ZM118 88H124V101H118Z" fill="var(--tabla-sombra)" />
			<path class="canto" d="M22 58H31V108H22ZM46 58H55V108H46ZM105 58H114V108H105ZM129 58H138V108H129ZM11 108H149V114H11ZM4 114H156V120H4ZM12 48 80 22 148 48Z" fill="var(--marfil-esfera)" />
			<path class="canto" d="M12 48H148V58H12Z" fill="var(--cardenillo)" />
			<path d="M18 58.700H142V63H18Z" fill="#000" fill-opacity=".24" />
			<circle class="canto" cx="80" cy="86" r="22" fill="url(#{id}-laton)" />
			<circle class="canto" cx="80" cy="86" r="16.500" fill="var(--hierro-luz)" />
			<path d="M80 73V99M68.700 79.500 91.300 92.500M91.300 79.500 68.700 92.500" fill="none" stroke="var(--hierro)" stroke-width="3" stroke-linecap="round" />
			<circle class="canto" cx="80" cy="86" r="5.500" fill="url(#{id}-laton)" />
			<path d="M80 28 83 34.500 90 35.300 84.800 40 86.200 47 80 43.500 73.800 47 75.200 40 70 35.300 77 34.500Z" fill="var(--metal-medio)" />
		</g>
		{#each [[19, '#1f8a55', 'M-4.800.6-1.300 4.300 5-3.800'], [101, 'var(--lacre)', 'M-3.900-3.900 3.900 3.900M3.900-3.900-3.900 3.900']] as const as [x, fill, marca] (x)}
			<g transform="translate({x} 87)">
				<circle r="17" {fill} fill-opacity=".34" />
				<path class="canto" d="M-6 9H6L8 17.500H-8Z" fill="var(--baquelita)" />
				<circle class="canto" r="12" fill="url(#{id}-laton)" />
				<circle r="9.500" {fill} />
				<path d={marca} fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" />
			</g>
		{/each}
	{:else if cual === 'trofeo_lata_de_la_conservera'}
		<!-- Una lata de sardinas sin sardinas: la tapa, a medio enrollar en su llave, deja ver un plano; en la etiqueta, una barca sale del muelle. -->
		<path class="canto" d="M14 104H106L110 115H10Z" fill="var(--baquelita)" />
		<path d="M14.500 104.500H105.500L106.500 107H13.500Z" fill="#fff" fill-opacity=".16" />
		<path class="canto" d="M22 95H36L41 105H17ZM76 95H90L95 105H71Z" fill="url(#{id}-laton)" />
		<rect class="canto" x="12" y="13" width="94" height="87" rx="20" fill="var(--hierro-claro)" />
		<rect class="canto" x="7" y="10" width="94" height="87" rx="20" fill="var(--hojalata)" />
		<rect x="7" y="10" width="94" height="87" rx="20" fill="url(#{id}-luz)" />
		<path class="canto" d="M13 50V31A15 15 0 0 1 28 16H80A15 15 0 0 1 95 31V50Z" fill="var(--hueco)" />
		<!-- El plano: tres manzanas, y la ruta, que las rodea y acaba en una equis. -->
		<path class="canto" d="M22 50 19 26 86 20 90 50Z" fill="var(--telegrafo)" />
		<path d="M28 31 41 30 42 40 29 41ZM49 29 60 28 61 39 50 40ZM69 25 80 24V29L69 30Z" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="1.600" />
		<path d="M26 46C37 42 45 47 45 38 45 30 44 25 55 24 65 23 64 30 65 36 66 41 70 40 75 38" fill="none" stroke="var(--metal-claro)" stroke-width="2.600" stroke-linecap="round" stroke-dasharray="4 3.900" />
		<path d="M78 33 84 39M84 33 78 39" stroke="#ff8a6b" stroke-width="3" stroke-linecap="round" />
		<!-- Lo que queda de tapa, con su etiqueta. -->
		<path class="canto" d="M13 52H95V76A15 15 0 0 1 80 91H28A15 15 0 0 1 13 76Z" fill="var(--marfil-esfera)" />
		<path d="M60 71A12 12 0 0 1 84 71Z" fill="var(--metal-claro)" />
		<path d="M13.500 71H94.500V79H13.500Z" fill="var(--telegrafo)" />
		<path d="M13.500 67H36V70H33V79H30V70H22V79H19V70H13.500Z" fill="var(--tabla-sombra)" />
		<path d="M40 76H45M82 74H90M76 77H80" stroke="#fff" stroke-opacity=".7" stroke-width="1.500" stroke-linecap="round" />
		<path d="M59.500 57V68H49ZM62 59 70 68H62Z" fill="var(--cardenillo)" />
		<path d="M45 69H76L71 76H50Z" fill="var(--lacre)" />
		<path d="M13.500 79H94.500C93 86 87 90.500 80 90.500H28C21 90.500 15 86 13.500 79Z" fill="var(--lacre)" />
		<text class="ruta" x="54" y="87">La Ruta de Escape</text>
		<!-- La tapa enrollada y la llave que la lleva. -->
		<path d="M13.500 55H94.500V60H13.500Z" fill="#000" fill-opacity=".22" />
		<path class="hilo borde" d="M98 49H106" /><ellipse class="hilo borde" cx="110.500" cy="49" rx="5.500" ry="9" />
		<path class="hilo" d="M98 49H106" /><ellipse class="hilo" cx="110.500" cy="49" rx="5.500" ry="9" />
		<rect class="canto" x="8" y="42.500" width="92" height="13" rx="6.500" fill="var(--hojalata)" />
		<path d="M14 52.500H94" stroke="#000" stroke-opacity=".28" stroke-width="3.400" stroke-linecap="round" />
		<path d="M14 45.700H94" stroke="#fff" stroke-opacity=".8" stroke-width="2" stroke-linecap="round" />
	{:else if cual === 'trofeo_cerradura_a_medio_hacer'}
		<!-- Una cerradura que alguien dejó a medias: media tapa puesta, la rueda y dos pestillos en su sitio, y el tercero, solo a lápiz. -->
		<path class="canto" d="M14 104H106L110 115H10Z" fill="var(--baquelita)" />
		<path d="M14.500 104.500H105.500L106.500 107H13.500Z" fill="#fff" fill-opacity=".16" />
		<path class="canto" d="M22 95H36L41 105H17ZM70 95H84L89 105H65Z" fill="url(#{id}-laton)" />
		<rect class="canto" x="16" y="27" width="79" height="73" rx="6" fill="var(--hierro-claro)" />
		<rect class="canto" x="11" y="24" width="79" height="73" rx="6" fill="var(--hojalata)" />
		<rect x="11" y="24" width="79" height="73" rx="6" fill="url(#{id}-luz)" />
		<path class="canto" d="M40 33H75V31H80V88H75V90H40Z" fill="var(--hueco)" />
		<!-- El hueco del tercero, que ya está abierto en el canto. -->
		<path d="M80 73H90V85H80Z" fill="var(--hueco)" />
		<path d="M52 73H106V85H52Z" fill="none" stroke="var(--marfil-esfera)" stroke-width="1.800" stroke-dasharray="4 3" />
		{#each [35, 54] as y (y)}
			<path class="canto" d="M50 {y}H104L108 {y + 3}V{y + 9}L104 {y + 12}H50Z" fill="url(#{id}-laton)" />
			<path d="M52 {y + 2.500}H103" stroke="#fff" stroke-opacity=".6" stroke-width="1.800" stroke-linecap="round" />
		{/each}
		<g transform="translate(46 61) scale(.52)">
			<path d={dentada(3, 2)} fill="#000" fill-opacity=".5" />
			<path class="canto" d={dentada(0, 0)} fill="url(#{id}-laton)" /><path d={dentada(0, 0)} fill="url(#{id}-luz)" />
			<circle r="24" fill="none" stroke="#000" stroke-opacity=".3" stroke-width="4" />
		</g>
		<!-- La media tapa, con su ojo y sus dos tornillos. Los otros dos agujeros esperan. -->
		<path d="M46 28V93H50V28Z" fill="#000" fill-opacity=".34" />
		<path class="canto" d="M46 27H18A4 4 0 0 0 14 31V90A4 4 0 0 0 18 94H46Z" fill="var(--telegrafo)" />
		<path d="M46 27H18A4 4 0 0 0 14 31V90A4 4 0 0 0 18 94H46Z" fill="url(#{id}-luz)" />
		<circle class="canto" cx="30" cy="59" r="10" fill="url(#{id}-laton)" />
		<path d="M27.500 58.500A4 4 0 1 1 32.500 58.500L34 66H26Z" fill="var(--hueco)" />
		{#each [35, 86] as y (y)}
			<circle class="canto" cx="22" cy={y} r="4" fill="url(#{id}-laton)" />
			<path d="M19.500 {y + 1.500}L24.500 {y - 1.500}" stroke="var(--bronce)" stroke-width="1.600" />
			<circle cx="85" cy={y === 35 ? 29.500 : 91.500} r="2.600" fill="var(--hueco)" />
		{/each}
		<!-- Y el destornillador, donde lo dejó. -->
		<g transform="rotate(46 85 29)">
			<path class="canto" d="M83.500 29V16H86.500V29Z" fill="var(--hierro-luz)" />
			<path class="canto" d="M80.500 16V1A4.500 4.500 0 0 1 89.500 1V16Z" fill="var(--lacre)" />
			<path d="M83 13V2" stroke="#fff" stroke-opacity=".45" stroke-width="1.800" stroke-linecap="round" />
		</g>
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
		--marfil-sombra: color-mix(in oklab, var(--marfil-esfera), black 28%);
		/* Más clara que la del estante: si no, el banco se perdería. */
		--tabla: color-mix(in oklab, var(--madera), var(--placa) 42%);
		--tabla-sombra: color-mix(in oklab, var(--madera), var(--placa) 18%);
		--carton: color-mix(in oklab, var(--marfil-esfera), var(--tabla) 45%);
		--hojalata: color-mix(in oklab, var(--hierro-luz), white 38%);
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
	.sellado {
		fill: var(--lacre);
		font-size: 9px;
	}
	.telegrama {
		fill: var(--marfil-esfera);
		font-size: 10.5px;
	}
	.devuelto {
		fill: var(--lacre);
		font-size: 10px;
	}
	.oficio {
		font-size: 14px;
	}
	.ruta {
		fill: var(--marfil-esfera);
		font-size: 7.300px;
	}
	.ocho {
		font-size: 50px;
	}
	.hilo {
		fill: none;
		stroke: var(--metal-claro);
		stroke-width: 2.6;
		stroke-linecap: round;
	}
	.hilo.borde {
		stroke: var(--metal-sombra);
		stroke-width: 4.8;
	}
	.cordon {
		fill: none;
		stroke: var(--lacre);
		stroke-width: 3.4;
		stroke-linecap: round;
	}
</style>
