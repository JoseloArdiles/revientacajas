// Cómo se hace cada encargo del taller: lo que se busca en la copia de su etapa y lo que se pone en su lugar.
//
// Los comprueba todos la app de verdad (`encargos.spec.ts`), con el `rustc` del equipo. `unidad/encargos.spec.ts` mira que
// no falte ninguno y que lo que se busca siga estando en la etapa.

export const SOLUCIONES: Record<string, [buscar: string, poner: string][]> = {
	// etapa01_hola
	'R01.51': [['let nombre = "El Gato";', 'let nombre = "Medianoche";']],
	'R01.52': [['let mut dinero: u32 = 60;', 'let dinero: u32 = 60;']],
	'R01.53': [
		[`    println!("Edad: {edad} años");
`, `    println!("Edad: {edad} años");
    let herramientas = 3;
    println!("Herramientas: {herramientas}");
`]
	],
	// etapa02_primera_caja
	'R02.81': [
		[`    if numero == codigo_secreto {
        println!("¡CLIC! La hucha se abre. Te llevas 50 monedas.");`, `    let botin: u32 = 90;
    if numero == codigo_secreto {
        println!("¡CLIC! La hucha se abre. Te llevas {botin} monedas.");`]
	],
	'R02.82': [['let numero: u32 = texto.parse().expect("¡Eso no es un número!");', 'let numero: u32 = texto;']],
	'R04.81': [
		['    } else if numero > codigo_secreto {', `    } else if numero + 1 == codigo_secreto || numero == codigo_secreto + 1 {
        println!("¡Casi! El código era {codigo_secreto}.");
    } else if numero > codigo_secreto {`]
	],
	// etapa03_alarma
	'R04.82': [['let mut intentos_restantes: u32 = 7;', 'let mut intentos_restantes: u32 = 3;']],
	'R04.83': [['if numero == codigo_secreto {', 'if numero = codigo_secreto {']],
	'R04.84': [
		[`    let mut intentos_restantes: u32 = 7;
`, `    let mut intentos_restantes: u32 = 7;
    let mut probados = String::new();
`],
		[`        intentos_restantes -= 1;
`, `        intentos_restantes -= 1;
        probados.push_str(texto.trim());
        probados.push_str(" ");
`],
		['    println!("Fin del golpe.");', `    println!("Números probados: {probados}");
    println!("Fin del golpe.");`]
	],
	// etapa04_pistas
	'R03.81': [
		['push_str("# ")', 'push_str("O ")'],
		['push_str("~ ")', 'push_str("? ")'],
		['push_str(". ")', 'push_str("X ")'],
		['# = correcto   ~ = en otro sitio   . = no está', 'O = correcto   ? = en otro sitio   X = no está']
	],
	'R03.82': [
		[`fn main() {
`, `fn mostrar_titulo() {
    println!("*** La hucha de la esquina ***");
}

fn main() {
    mostrar_titulo();
`]
	],
	'R03.83': [
		[`    texto.trim().to_string()
`, `    texto.trim().to_string();
`]
	],
	// etapa05_azar
	'R01.54': [['const LONGITUD: usize = 4;', 'const LONGITUD: usize = 3;']],
	'R01.55': [
		[`fn main() {
`, `fn main() {
    LONGITUD = 5;
`]
	],
	'R08.81': [
		[`    let codigo = generar_codigo(LONGITUD);
`, `    let codigo = generar_codigo(LONGITUD);
    println!("(chivato) {codigo:?}");
`]
	],
	// etapa06_entrada_segura
	'R04.85': [
		[`    for caracter in texto.chars() {
`, `    for caracter in texto.chars() {
        if caracter == ' ' {
            continue;
        }
`]
	],
	'R04.86': [
		[`        let texto = leer_linea();
`, `        let texto = leer_linea();
        if texto == "salir" {
            println!("Te vas sin hacer ruido.");
            break;
        }
`]
	],
	'R09.81': [
		[`            None => {
                return Err(format!("'{caracter}' no es un dígito."));
            }
`, '']
	],
	// etapa07_struct_caja
	'R05.81': [['fn mostrar(&self) {', 'fn mostrar(self) {']],
	'R06.81': [['let mut caja = Caja::nueva(4, 7);', 'let caja = Caja::nueva(4, 7);']],
	'R08.82': [
		['    fn esta_bloqueada(&self) -> bool {', `    fn pista_gratis(&self) -> u32 {
        self.codigo[0]
    }

    fn esta_bloqueada(&self) -> bool {`],
		[`    let mut caja = Caja::nueva(4, 7);
`, `    let mut caja = Caja::nueva(4, 7);
    println!("El primer dígito es un {}.", caja.pista_gratis());
`]
	],
	// etapa08_enums
	'R09.82': [
		[`    Banco,
}`, `    Banco,
    Joyeria,
}`]
	],
	'R09.83': [
		[`    Banco,
}`, `    Banco,
    Joyeria,
}`],
		[`TipoCaja::Banco => "cámara del banco",
`, `TipoCaja::Banco => "cámara del banco",
            TipoCaja::Joyeria => "joyería",
`],
		[`TipoCaja::Banco => 5,
`, `TipoCaja::Banco => 5,
            TipoCaja::Joyeria => 4,
`],
		[`TipoCaja::Banco => 8,
`, `TipoCaja::Banco => 8,
            TipoCaja::Joyeria => 5,
`],
		[`TipoCaja::Banco => rng.random_range(400..=600),
`, `TipoCaja::Banco => rng.random_range(400..=600),
            TipoCaja::Joyeria => rng.random_range(700..=900),
`],
		['TipoCaja::Fuerte, TipoCaja::Banco]', 'TipoCaja::Fuerte, TipoCaja::Banco, TipoCaja::Joyeria]']
	],
	'R09.84': [
		[`    Huir,
    Ayuda,
`, `    Huir,
    Ayuda,
    Rendirse,
`],
		[`        "?" | "ayuda" => return Ok(Comando::Ayuda),
`, `        "?" | "ayuda" => return Ok(Comando::Ayuda),
        "r" => return Ok(Comando::Rendirse),
`],
		[`            Ok(Comando::Huir) => return Resultado::Huida,
`, `            Ok(Comando::Huir) => return Resultado::Huida,
            Ok(Comando::Rendirse) => {
                println!("El código era {codigo:?}");
                return Resultado::Alarma;
            }
`]
	],
	// etapa09_modulos
	'R10.81': [
		['DINERO_INICIAL: u32 = 60;', 'DINERO_INICIAL: u32 = 100;'],
		['PRECIO_ESTETOSCOPIO: u32 = 40;', 'PRECIO_ESTETOSCOPIO: u32 = 25;']
	],
	'R10.82': [
		[`    let mut caja = Caja::nueva(tipo);
`, `    let mut caja = Caja::nueva(tipo);
    println!("{:?}", caja.codigo);
`]
	],
	'R10.83': [
		[`mod ajustes {
`, `mod pantalla {
    pub fn titulo() {
        println!("*** La noche de Herrumbre ***");
    }
}

mod ajustes {
`],
		[`fn main() {
`, `fn main() {
    pantalla::titulo();
`]
	],
	// etapa10_traits
	'R13.81': [
		[`    fn precio(&self) -> u32 {
        25
    }

`, '']
	],
	'R13.82': [
		[`    fn precio(&self) -> u32 {
        25
    }

`, `    fn precio(&self) -> u32 {
        25
    }

    fn ficha(&self) -> String {
        format!(
            "[{}] {} ..... {} monedas  ({}) ¡OFERTA!",
            self.tecla(),
            self.nombre(),
            self.precio(),
            self.descripcion()
        )
    }

`]
	],
	'R13.83': [
		['fn catalogo() -> Vec<Box<dyn Herramienta>> {', `struct Lupa;

impl Herramienta for Lupa {
    fn nombre(&self) -> &str {
        "lupa"
    }

    fn tecla(&self) -> char {
        'l'
    }

    fn precio(&self) -> u32 {
        15
    }

    fn descripcion(&self) -> &str {
        "cuenta los dígitos pares"
    }

    fn usar(&self, caja: &mut Caja) {
        let mut pares = 0;
        for digito in &caja.codigo {
            if digito % 2 == 0 {
                pares += 1;
            }
        }
        println!("  Dígitos pares: {pares}");
    }
}

fn catalogo() -> Vec<Box<dyn Herramienta>> {`],
		['Box::new(RayosX)]', 'Box::new(RayosX), Box::new(Lupa)]']
	],
	// etapa11_pruebas
	'R15.81': [
		[`    use super::*;
`, `    use super::*;

    #[test]
    fn simbolos_correctos() {
        assert_eq!(Pista::Exacta.simbolo(), '#');
        assert_eq!(Pista::Presente.simbolo(), '~');
        assert_eq!(Pista::Ausente.simbolo(), '.');
    }
`]
	],
	'R15.82': [
		[`#[derive(Debug, Clone, Copy, PartialEq)]
enum Pista`, `#[derive(Debug, Clone, Copy)]
enum Pista`]
	],
	'R15.83': [
		[`    use super::*;
`, `    use super::*;

    #[test]
    fn bonus_a_la_primera() {
        assert_eq!(calcular_bonus_total(6, 7), 160);
    }

    #[test]
    fn bonus_a_la_segunda() {
        assert_eq!(calcular_bonus_total(5, 7), 50);
    }

    #[test]
    fn bonus_a_la_ultima() {
        assert_eq!(calcular_bonus_total(0, 7), 0);
    }
`],
		['fn calcular_bonus(intentos_restantes: u32) -> u32 {', `fn calcular_bonus_total(intentos_restantes: u32, intentos_totales: u32) -> u32 {
    let bonus = calcular_bonus(intentos_restantes);
    if intentos_restantes + 1 == intentos_totales { bonus + 100 } else { bonus }
}

fn calcular_bonus(intentos_restantes: u32) -> u32 {`]
	],
	// etapa12_iteradores
	'R16.81': [
		[`            }
        })
        .collect()
}

fn pistas_texto`, `            }
        })
}

fn pistas_texto`]
	],
	'R16.82': [
		['                println!("            seguros:', `                let estan: Vec<String> = (0..10)
                    .filter(|d| intentos.concat().contains(d) && codigo.contains(d))
                    .map(|d: u32| d.to_string())
                    .collect();
                println!("            en el código: [{}]", estan.join(" "));
                println!("            seguros:`]
	],
	'R16.83': [
		[`    println!("  Cajas abiertas: {abiertas} de {cajas_de_la_noche}");
`, `    println!("  Cajas abiertas: {abiertas} de {cajas_de_la_noche}");
    let ganado: u32 = golpes.iter().filter(|g| g.abierta).map(|g| g.monedas).sum();
    let media = if abiertas > 0 { ganado / abiertas as u32 } else { 0 };
    println!("  Media por caja abierta: {media} monedas");
`]
	],
	// etapa13_archivos
	'R11.81': [
		[`    } else {
        nombre
    };`, `    } else {
        nombre.replace(';', ",")
    };`]
	],
	'R12.81': [
		[`    let texto = fs::read_to_string(ruta)
        .map_err(|error| format!("no pude leer '{ruta}': {error}"))?;`, '    let texto = fs::read_to_string(ruta)?;']
	],
	'R12.82': [
		[`    use super::*;
`, `    use super::*;

    #[test]
    fn sin_nombre_es_un_error() {
        assert!(interpretar_record(";640").is_err());
    }
`],
		[`    Ok(Record {
        nombre: nombre.to_string(),`, `    if nombre.trim().is_empty() {
        return Err(String::from("falta el nombre"));
    }

    Ok(Record {
        nombre: nombre.to_string(),`]
	],
	// etapa14_hashmap
	'R11.82': [
		[`use std::collections::HashMap;
`, '']
	],
	'R11.83': [['ranking.entry(nombre.to_string())', 'ranking.entry(nombre)']],
	'R11.84': [
		[`    use super::*;
`, `    use super::*;

    #[test]
    fn en_un_empate_gana_quien_lleva_menos_noches() {
        let mut ranking = Ranking::new();
        apuntar_noche(&mut ranking, "Ana", 500);
        apuntar_noche(&mut ranking, "Ana", 10);
        apuntar_noche(&mut ranking, "Zoe", 500);
        let lista = clasificacion(&ranking);
        assert_eq!(lista[0].0, "Zoe");
    }
`],
		['            .then_with(|| a.0.cmp(b.0))', `            .then_with(|| a.1.noches.cmp(&b.1.noches))
            .then_with(|| a.0.cmp(b.0))`]
	]
};

/** La etapa con el encargo hecho. */
export function resolver(encargo: string, copia: string): string {
	const cambios = SOLUCIONES[encargo];
	if (!cambios) throw new Error(`No hay solución para ${encargo}`);
	return cambios.reduce((codigo, [buscar, poner]) => {
		if (!codigo.includes(buscar)) throw new Error(`${encargo}: «${buscar}» ya no está en su etapa`);
		// Con una función, los `$` del código no significan nada.
		return codigo.replace(buscar, () => poner);
	}, copia);
}
