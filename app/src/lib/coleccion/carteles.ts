// Los dibujos de los carteles del mercado y de la trastienda, de 24 × 24 y a trazo, como los iconos. Aparte de
// `interfaz/iconos.ts` porque solo hacen falta aquí. Es SVG nuestro.
import type { SeVe } from './secciones.ts';

export type NombreCartel = SeVe | 'aspecto' | 'trofeos';

export const CARTELES: Record<NombreCartel, string> = {
	esmalte_dial: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="5.4"/><path d="M12 12 9.6 7.4M12 3v2M21 12h-2M12 21v-2M3 12h2"/>',
	placa: '<rect x="2.5" y="6.5" width="19" height="11" rx="1.5"/><path d="M8 10.5h8M9.5 13.8h5M5.2 12h.1M18.8 12h.1" stroke-linecap="round"/>',
	marco: '<path d="M3 3h18v18H3ZM7.5 7.5h9v9h-9ZM3 3l4.5 4.5M21 3l-4.5 4.5M3 21l4.5-4.5M21 21l-4.5-4.5"/>',
	panuelo: '<path d="M3 6.5c3 2 6-1 9 0s6 1.5 9 0L12 20.5Z"/><path d="M7.6 10.8h.1M12 10.5h.1M16.4 10.8h.1M12 14.8h.1" stroke-linecap="round" stroke-width="2.2"/>',
	sonido_dial: '<path d="M4 10v4h3.5L12 17.8V6.2L7.5 10Z"/><path d="M15 9.2a4 4 0 0 1 0 5.6M17.6 6.6a7.6 7.6 0 0 1 0 10.8"/>',
	ferro: '<path d="M6.5 14.6c0-2.3 2.4-3.9 5.5-3.9s5.5 1.6 5.5 3.9-2.4 3.6-5.5 3.6-5.5-1.3-5.5-3.6ZM7 13l-2.4-2.4M17 13l2.4-2.4M10.3 10.8V8.5M13.7 10.8V8.5M7.5 17l-2.7 2.7M16.5 17l2.7 2.7"/><path d="M4.6 10.6a3 3 0 1 1 2.6-4.5L4.8 7.3M19.4 10.6a3 3 0 1 0-2.6-4.5l2.4 1.2"/>',
	terciopelo: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M6.5 9l2.5-1 2.5 1v3c0 1.8-1 3-2.5 3.8C7.5 15 6.5 13.8 6.5 12Z"/><circle cx="16.5" cy="12" r="2.2"/>',
	esmalte_interfaz: '<rect x="3" y="4.5" width="18" height="15" rx="2"/><path d="M3 9h18M12 9v10.5"/><path d="M12 9h9v8.5a2 2 0 0 1-2 2h-7Z" fill="currentColor" fill-opacity=".35"/><path d="M5.8 6.8h.1M8.6 6.8h.1" stroke-linecap="round" stroke-width="2"/>',
	portada: '<rect x="5" y="3" width="14" height="18" rx="1.5"/><path d="M9 3v18M12 8h4M12 11.5h4"/>',
	anilla: '<circle cx="12" cy="9" r="6"/><path d="M12 13v8.5M12 17.5h2.8M12 20.5h2.8"/>',
	aspecto: '<circle cx="12" cy="8.5" r="4"/><path d="M4.5 20.5c.6-4.5 3.4-6.5 7.5-6.5s6.9 2 7.5 6.5ZM8.8 14.4 12 18l3.2-3.6"/>',
	trofeos: '<path d="M7.5 3.5h9v5.5a4.5 4.5 0 0 1-9 0ZM7.5 5.5H4c0 3 1.2 4.8 3.7 5.2M16.5 5.5H20c0 3-1.2 4.8-3.7 5.2M12 13.5V17M8 20.5h8M9.5 20.5c0-2 1-3.5 2.5-3.5s2.5 1.5 2.5 3.5"/>'
};
