// El mensaje de `rustc` con sus notas (plan 4.7.2): qué trozo traduce cada una y de qué línea del programa habla.
import { expect, test } from '@playwright/test';
import { paraCopiar } from '../../src/lib/cerradura/huecos.ts';
import { leerMensaje } from '../../src/lib/cerradura/notas.ts';
import { flecha } from '../../src/lib/cerradura/senales.ts';
import { nombresDe } from '../../src/lib/codigo/palabras.ts';

const TEXTO = `error[E0382]: borrow of moved value: \`plano\`
 --> src/main.rs:4:16
  |
2 |     let plano = String::from("planta 2");
  |         ----- move occurs because \`plano\` has type \`String\`
3 |     let copia = plano;
  |                 ----- value moved here
4 |     println!("{plano}");
  |                ^^^^^ value borrowed here after move
  |
help: consider cloning the value
`;

test('cada nota va con su trozo del mensaje y con su línea del programa', () => {
	const parte = (clase: string, original: string, linea?: number) => ({
		clase,
		original,
		traduccion: `En español: ${original}`,
		en: TEXTO.indexOf(original),
		...(linea && { linea })
	});
	const { lineas, notas } = leerMensaje({
		codigo: 'E0382',
		linea: 4,
		texto: TEXTO,
		partes: [
			parte('Mensaje', 'borrow of moved value: `plano`'),
			parte('Principal', 'value borrowed here after move', 4),
			parte('Etiqueta', 'value moved here', 3),
			parte('Ayuda', 'consider cloning the value')
		]
	} as never);
	// De arriba abajo, como se lee, aunque la principal llegue antes.
	expect(notas.map((n) => n.donde)).toEqual([
		{ archivo: 'src/main.rs', linea: 4 },
		{ archivo: 'src/main.rs', linea: 3 },
		{ archivo: 'src/main.rs', linea: 4 },
		undefined
	]);
	// La marca y la línea del programa que tiene encima.
	expect(notas.map((n) => n.lineas)).toEqual([[0], [5, 6], [7, 8], [10]]);
	expect(lineas.map((l) => l.notas)).toEqual([[0], [], [], [], [], [], [1], [], [2], [], [3], []]);
	expect(lineas[1]?.flecha).toEqual({ archivo: 'src/main.rs', linea: 4 });
	expect([lineas[0]?.clase, lineas[8]?.clase, lineas[10]?.clase]).toEqual(['grave', 'marca', 'ayuda']);
	// Sin texto no hay nada que anotar.
	expect(leerMensaje({ codigo: 'E0382', linea: 4 }).notas).toEqual([]);
});

test('la flecha dice el archivo y la línea', () => {
	expect(flecha('  --> tests/sacas.rs:12:9')).toEqual({ archivo: 'tests/sacas.rs', linea: 12 });
	expect(flecha('  --> src\\tienda.rs:3:1')).toEqual({ archivo: 'src/tienda.rs', linea: 3 });
	expect(flecha('2 |     let a = b --> 3;')).toBeUndefined();
});

test('el código se copia con lo que hay en sus huecos', () => {
	const marcado = 'let @@h0@@x = @@h1@@;\nx@@h2: += 1@@;';
	expect(paraCopiar(marcado, { h0: 'mut ' })).toBe('let mut x = ____;\nx += 1;');
});

test('el autocompletado sugiere los nombres del archivo, y no lo que hay en textos y comentarios', () => {
	const programa = `// la banda
fn repartir(botin: u32) -> u32 {
    let mitad = botin / 2; // ganancia
    println!("para la banda: {mitad}");
    let letra = 'a';
    rep
}`;
	expect(nombresDe(programa, programa.indexOf('rep\n') + 3)).toEqual([
		'botin',
		'letra',
		'mitad',
		'println',
		'repartir',
		'u32'
	]);
	expect(nombresDe("fn largo<'a>(uno: &'a str, otro: &'a str) {}")).toEqual(['largo', 'otro', 'str', 'uno']);
});
