// Qué enlaces se mandan al navegador del sistema en el escritorio (spike S9, plan 6.10.3).
// Funciones puras: no abren navegador.

import { expect, test } from '@playwright/test';
import { enlaceExterno } from '../../src/lib/plataforma.ts';

const APP = 'http://tauri.localhost';

test('los enlaces internos se quedan en la app', () => {
	for (const interno of ['/', '/taller', 'ajustes/aspecto', '#arriba', `${APP}/taller`]) {
		expect(enlaceExterno(interno, APP), interno).toBeNull();
	}
});

test('los externos salen completos y normalizados', () => {
	expect(enlaceExterno('https://book.rustlang-es.org/', APP)).toBe('https://book.rustlang-es.org/');
	// Sin la barra final, el patrón `https://rustup.rs/*` de la capacidad no encajaría.
	expect(enlaceExterno('https://rustup.rs', APP)).toBe('https://rustup.rs/');
	expect(enlaceExterno('HTTPS://Doc.Rust-Lang.org/book/', APP)).toBe(
		'https://doc.rust-lang.org/book/'
	);
	// Un subdominio que se parece al de la app sigue siendo otro sitio.
	expect(enlaceExterno('http://tauri.localhost.malo.com/', APP)).toBe(
		'http://tauri.localhost.malo.com/'
	);
});

test('lo que no es http ni https no se toca', () => {
	for (const raro of ['mailto:alguien@example.com', 'javascript:alert(1)', 'file:///C:/x', '']) {
		expect(enlaceExterno(raro, APP), raro).toBeNull();
	}
});
