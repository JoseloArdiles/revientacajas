// Las piezas que hacen sonar el dial (plan 3.11.2), en un lienzo de 100 × 100. Un sonido no se ve: lo que se cuelga en
// el puesto es lo que lo hace. Es SVG nuestro, con los metales de `caja/materiales.css`.

const SOMBRA = 'var(--metal-sombra)';

/** Una rueda de trinquete: los dientes, derechos por un lado y en rampa por el otro. */
function trinquete(dientes: number, fuera: number, dentro: number): string {
	const punto = (radio: number, paso: number) => {
		const a = (2 * Math.PI * paso) / dientes;
		return `${(radio * Math.sin(a)).toFixed(1)} ${(-radio * Math.cos(a)).toFixed(1)}`;
	};
	return `M${Array.from({ length: dientes }, (_, i) => `${punto(fuera, i)}L${punto(dentro, i + 0.1)}`).join('L')}Z`;
}

/** Un muelle de reloj: una espiral de medias vueltas. */
const ESPIRAL = `M50 50${[4, 7, 10, 13, 16, 19, 22].map((r, i) => `a${r} ${r} 0 0 1 ${i % 2 ? -2 * r : 2 * r} 0`).join('')}`;

export const MECANISMOS: Record<string, string> = {
	sonido_trinquete: `<g transform="translate(45 56)"><path fill="var(--metal)" stroke="${SOMBRA}" stroke-width="1.6" stroke-linejoin="round" d="${trinquete(14, 38, 29)}"/>
		<circle r="24" fill="var(--metal-claro)" stroke="${SOMBRA}"/><g fill="var(--hueco)"><circle cy="-15" r="5"/><circle cx="14.3" cy="-4.6" r="5"/><circle cx="8.8" cy="12.1" r="5"/><circle cx="-8.8" cy="12.1" r="5"/><circle cx="-14.3" cy="-4.6" r="5"/></g>
		<circle r="6" fill="var(--metal-medio)" stroke="${SOMBRA}"/><path d="M-3.5 2.5 3.5-2.5" stroke="${SOMBRA}" stroke-width="2"/><path d="M-19-11A22 22 0 0 1-3-21.8" fill="none" stroke="var(--metal-luz)" stroke-width="2.5" stroke-linecap="round"/></g>
		<path fill="var(--hierro-claro)" stroke="var(--hierro-sombra)" stroke-width="1.6" stroke-linejoin="round" d="M90 12a8 8 0 0 0-13-3L58 17l-6 8 10-1 20-3a8 8 0 0 0 8-9Z"/><circle cx="82.5" cy="13.5" r="3" fill="var(--metal)" stroke="${SOMBRA}"/>
		<path d="M88 24c3 4-4 5-1 9s-4 5-1 9-3 5-1 8" fill="none" stroke="var(--hierro-claro)" stroke-width="2.4" stroke-linecap="round"/>`,

	sonido_cuerda_de_reloj: `<circle cx="50" cy="58" r="36" fill="var(--metal)" stroke="${SOMBRA}" stroke-width="1.6"/><circle cx="50" cy="58" r="30" fill="var(--hueco)" stroke="${SOMBRA}"/>
		<path transform="translate(0 8)" d="${ESPIRAL}" fill="none" stroke="#7fb2e0" stroke-width="2.2"/><path d="M23 41A32.5 32.5 0 0 1 44 26" fill="none" stroke="var(--metal-luz)" stroke-width="3" stroke-linecap="round"/>
		<path fill="var(--metal-claro)" stroke="${SOMBRA}" stroke-width="1.6" stroke-linejoin="round" d="M46 60V34H54V60ZM50 35C38 36 26 30 28 18 30 7 46 6 50 18 54 6 70 7 72 18 74 30 62 36 50 35Z"/>
		<g fill="var(--hueco)" stroke="${SOMBRA}"><ellipse cx="37.5" cy="20" rx="4.6" ry="5.6"/><ellipse cx="62.5" cy="20" rx="4.6" ry="5.6"/></g><path d="M31 17c1-5 6-7 10-5" fill="none" stroke="var(--metal-luz)" stroke-width="2" stroke-linecap="round"/>`,

	sonido_candado: `<path d="M31 48V29a19 19 0 0 1 38 0V48" fill="none" stroke="var(--hierro-sombra)" stroke-width="11"/><path d="M31 48V29a19 19 0 0 1 38 0V48" fill="none" stroke="var(--hierro-claro)" stroke-width="7.5"/><path d="M29.5 46V29A20.5 20.5 0 0 1 44 9.5" fill="none" stroke="var(--hierro-luz)" stroke-width="2"/>
		<rect x="17" y="42" width="66" height="50" rx="9" fill="var(--metal)" stroke="${SOMBRA}" stroke-width="1.6"/><path d="M25 44.5H75" stroke="var(--metal-luz)" stroke-width="2.5" stroke-linecap="round"/>
		<circle cx="50" cy="67" r="19" fill="var(--tinta-esfera)" stroke="${SOMBRA}"/><g fill="none" stroke="var(--marfil-esfera)"><circle cx="50" cy="67" r="15.5" stroke-width="4" stroke-dasharray="1.2 6.914"/></g>
		<circle cx="50" cy="67" r="7.5" fill="var(--metal-claro)" stroke="${SOMBRA}"/><path d="M50 61.5V67" stroke="${SOMBRA}" stroke-width="2.2" stroke-linecap="round"/><path d="m46 45.5h8l-4 4.5Z" fill="var(--granate)"/>`,

	sonido_abaco: `<rect x="8" y="12" width="84" height="78" rx="5" fill="#8a4a28" stroke="#3a1d10" stroke-width="1.6"/><rect x="16" y="20" width="68" height="62" rx="2" fill="var(--marfil-esfera)" stroke="#3a1d10"/><path d="M11 15H88" stroke="#c98a5c" stroke-width="2" stroke-linecap="round"/>
		${[31, 51, 71].map((y) => `<path d="M16 ${y}H84" stroke="var(--hierro-sombra)" stroke-width="2.2"/>`).join('')}
		${[
			[31, [23, 33, 70, 78], '#b8291f'],
			[51, [23, 55, 66, 77], 'var(--metal)'],
			[71, [24, 34, 44, 77], '#2f6b57']
		]
			.map(([y, xs, color]) =>
				(xs as number[])
					.map((x) => `<ellipse cx="${x}" cy="${y}" rx="5" ry="8" fill="${color}" stroke="#2b1a10"/><path d="M${x - 2} ${Number(y) - 4.5}v4" stroke="#fff" stroke-opacity=".6" stroke-width="1.6" stroke-linecap="round"/>`)
					.join('')
			)
			.join('')}`,

	sonido_telegrafo: `<rect x="6" y="74" width="88" height="16" rx="3" fill="#7a4022" stroke="#3a1d10" stroke-width="1.6"/><path d="M9 77H90" stroke="#c98a5c" stroke-width="2" stroke-linecap="round"/>
		<g fill="var(--metal)" stroke="${SOMBRA}" stroke-width="1.4"><path d="M46 74V52h12V74ZM20 74v-8h10v8ZM74 74V60h8V74Z"/><path stroke-linejoin="round" d="M12 47 88 42V49L12 54Z"/><circle cx="52" cy="48" r="5"/><path d="M73 60 78 49 83 60Z"/></g>
		<path d="M14 48.5 86 43.8" stroke="var(--metal-luz)" stroke-width="1.6" stroke-linecap="round"/><path d="M25 54v12" stroke="var(--hierro-claro)" stroke-width="4"/>
		<path fill="var(--baquelita)" stroke="#000" d="M19 47V40H15a4 4 0 0 1-4-4c0-4 5-7 14-7s14 3 14 7a4 4 0 0 1-4 4H31v7Z"/><path d="M16 33.5c3-2 7-2 10-2" stroke="#fff" stroke-opacity=".55" stroke-width="2" fill="none" stroke-linecap="round"/>
		<g fill="none" stroke="var(--marfil-esfera)" stroke-width="2.6" stroke-linecap="round"><path d="M44 16h12M64 16h.1M72 16h12M52 25h.1M60 25h12"/></g>`
};
