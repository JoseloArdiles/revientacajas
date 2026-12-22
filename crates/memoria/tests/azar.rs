//! Programas al azar contra el `rustc` de verdad (plan 6.9.4).
//!
//! Los casos escritos a mano prueban lo que a alguien se le ocurrió. Aquí un generador escribe
//! programas que respetan los tipos pero no la propiedad ni los préstamos, cada uno con su guion, y
//! se exige que el comprobador de juguete y `rustc` estén de acuerdo: si compila, para los dos; si
//! tiene un error, el mismo, en la misma línea y con las mismas relacionadas.
//!
//! El azar siempre es el mismo, para que un fallo se pueda repetir. `AZAR=5000` prueba más, y `SEMILLA=7`,
//! otros.

mod comun;

use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use comun::{Azar, rustc};
use memoria::verificar::veredicto_del_comprobador;
use memoria::{Guion, Veredicto, leer_toml, resolver};

/// Lo que hay delante de `main`: un tipo y cuatro funciones, cada una en su línea.
const CABECERA: [&str; 7] = [
    "struct Caja { a: String, b: String }",
    "fn mirar(_s: &String) {}",
    "fn cambiar(_s: &mut String) {}",
    "fn guardar(_s: String) {}",
    "fn elegir<'a>(a: &'a String, _b: &'a String) -> &'a String { a }",
    "fn prestada(s: &mut String) -> &mut String { s }",
    "fn main() {",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tipo {
    Numero,
    Texto,
    Visita,
    Obra,
    Caja,
    Estante,
    /// Un `Vec<&String>`.
    Pases,
}

impl Tipo {
    fn escrito(self) -> &'static str {
        match self {
            Tipo::Numero => "i32",
            Tipo::Texto => "String",
            Tipo::Visita => "&String",
            Tipo::Obra => "&mut String",
            Tipo::Caja => "Caja",
            Tipo::Estante => "Vec<String>",
            Tipo::Pases => "Vec<&String>",
        }
    }
    fn se_copia(self) -> bool {
        matches!(self, Tipo::Numero | Tipo::Visita)
    }
}

#[derive(Debug, Clone)]
struct Variable {
    nombre: String,
    tipo: Tipo,
    /// Cuántos elementos tiene, si es un estante.
    elementos: usize,
}

struct Programa<'a> {
    azar: &'a mut Azar,
    lineas: Vec<String>,
    /// La línea y sus operaciones, en TOML.
    pasos: Vec<(usize, String)>,
    bloques: Vec<Vec<Variable>>,
    creadas: usize,
}

impl Programa<'_> {
    fn linea(&mut self, codigo: &str, ops: &str) {
        self.lineas
            .push(format!("{}{codigo}", "    ".repeat(self.bloques.len())));
        self.pasos.push((self.lineas.len(), ops.into()));
    }

    fn paso(&mut self, linea: usize, ops: &str) {
        self.pasos.push((linea, ops.into()));
    }

    fn uno_de<T: Clone>(&mut self, cosas: &[T]) -> Option<T> {
        (!cosas.is_empty()).then(|| cosas[self.azar.hasta(cosas.len() as u64) as usize].clone())
    }

    fn a_veces(&mut self, de_cada: u64) -> bool {
        self.azar.hasta(de_cada) == 0
    }

    fn visibles(&self) -> Vec<Variable> {
        self.bloques.iter().flatten().cloned().collect()
    }

    /// Una variable de ese tipo.
    fn de(&mut self, tipos: &[Tipo]) -> Option<Variable> {
        let todas: Vec<Variable> = self.visibles();
        let sirven: Vec<_> = todas
            .into_iter()
            .filter(|v| tipos.contains(&v.tipo))
            .collect();
        self.uno_de(&sirven)
    }

    /// Un sitio con un `String` dentro: una variable o un campo de una caja.
    fn texto(&mut self) -> Option<String> {
        let mut sitios = Vec::new();
        for v in self.visibles() {
            match v.tipo {
                Tipo::Texto => sitios.push(v.nombre),
                Tipo::Caja => {
                    sitios.push(format!("{}.a", v.nombre));
                    sitios.push(format!("{}.b", v.nombre));
                }
                _ => {}
            }
        }
        self.uno_de(&sitios)
    }

    /// Un `&String` escrito como argumento, y su valor en el guion.
    fn una_visita(&mut self) -> Option<(String, String)> {
        if self.a_veces(2)
            && let Some(v) = self.de(&[Tipo::Visita, Tipo::Obra])
        {
            let valor = match v.tipo {
                Tipo::Visita => format!("{{ copiar = \"{}\" }}", v.nombre),
                _ => format!(
                    "{{ pase = {{ de = \"*{}\", tipo = \"visita\" }} }}",
                    v.nombre
                ),
            };
            return Some((v.nombre, valor));
        }
        let sitio = self.texto()?;
        let valor = format!("{{ pase = {{ de = \"{sitio}\", tipo = \"visita\" }} }}");
        Some((format!("&{sitio}"), valor))
    }

    /// Un `&mut String` escrito como argumento: el de una variable o un re-préstamo.
    fn una_obra(&mut self) -> Option<(String, String)> {
        let (escrito, de) = match self.de(&[Tipo::Obra]) {
            Some(v) if self.a_veces(2) => (v.nombre.clone(), format!("*{}", v.nombre)),
            _ => {
                let sitio = self.texto()?;
                (format!("&mut {sitio}"), sitio)
            }
        };
        let valor = format!("{{ pase = {{ de = \"{de}\", tipo = \"obra\" }} }}");
        Some((escrito, valor))
    }

    fn nueva(&mut self, tipo: Tipo, elementos: usize) -> (String, &'static str, &'static str) {
        self.creadas += 1;
        let nombre = format!("v{}", self.creadas);
        self.bloques.last_mut().unwrap().push(Variable {
            nombre: nombre.clone(),
            tipo,
            elementos,
        });
        if self.a_veces(3) {
            (nombre, "", "")
        } else {
            (nombre, "mut ", ", mutable = true")
        }
    }

    /// Una sentencia al azar. `None`: con lo que hay a la vista no se puede.
    fn sentencia(&mut self) -> Option<()> {
        match self.azar.hasta(34) {
            0..=2 => {
                let (v, m, mutable) = self.nueva(Tipo::Texto, 0);
                self.linea(
                    &format!("let {m}{v} = String::from(\"x\");"),
                    &format!("{{ op = \"declarar\", variable = \"{v}\", valor = {{ texto = \"x\" }}{mutable} }}"),
                );
            }
            3 => {
                let (v, m, mutable) = self.nueva(Tipo::Numero, 0);
                self.linea(
                    &format!("let {m}{v} = 5;"),
                    &format!("{{ op = \"declarar\", variable = \"{v}\", valor = {{ entero = 5 }}{mutable} }}"),
                );
            }
            4 => {
                let (v, m, mutable) = self.nueva(Tipo::Caja, 0);
                self.linea(
                    &format!("let {m}{v} = Caja {{ a: String::from(\"a\"), b: String::from(\"b\") }};"),
                    &format!("{{ op = \"declarar\", variable = \"{v}\", valor = {{ formulario = {{ tipo = \"Caja\", campos = [[\"a\", {{ texto = \"a\" }}], [\"b\", {{ texto = \"b\" }}]] }} }}{mutable} }}"),
                );
            }
            5 => {
                let (v, m, mutable) = self.nueva(Tipo::Estante, 1);
                self.linea(
                    &format!("let {m}{v} = vec![String::from(\"x\")];"),
                    &format!("{{ op = \"declarar\", variable = \"{v}\", valor = {{ estante = [{{ texto = \"x\" }}] }}{mutable} }}"),
                );
            }
            6 => {
                let (v, m, mutable) = self.nueva(Tipo::Pases, 0);
                self.linea(
                    &format!("let {m}{v}: Vec<&String> = Vec::new();"),
                    &format!("{{ op = \"declarar\", variable = \"{v}\", tipo = \"Vec<&String>\", valor = {{ estante = [] }}{mutable} }}"),
                );
            }
            // Sin valor todavía.
            7 | 8 => {
                let tipo = self.uno_de(&[Tipo::Texto, Tipo::Visita, Tipo::Obra, Tipo::Numero])?;
                let (v, m, mutable) = self.nueva(tipo, 0);
                let t = tipo.escrito();
                self.linea(
                    &format!("let {m}{v}: {t};"),
                    &format!(
                        "{{ op = \"declarar\", variable = \"{v}\", tipo = \"{t}\"{mutable} }}"
                    ),
                );
            }
            // Pases guardados.
            9..=11 => {
                let sitio = self.texto()?;
                let (v, m, mutable) = self.nueva(Tipo::Visita, 0);
                self.prestar_con_let(&format!("{m}{v}"), &v, "&", &sitio, "visita", mutable);
            }
            12..=14 => {
                let sitio = self.texto()?;
                let (v, m, mutable) = self.nueva(Tipo::Obra, 0);
                self.prestar_con_let(&format!("{m}{v}"), &v, "&mut ", &sitio, "obra", mutable);
            }
            // Re-préstamos.
            15 => {
                let p = self.de(&[Tipo::Obra])?;
                let obra = self.a_veces(2);
                let (v, m, mutable) = self.nueva(if obra { Tipo::Obra } else { Tipo::Visita }, 0);
                let (signo, tipo) = if obra {
                    ("&mut ", "obra")
                } else {
                    ("&", "visita")
                };
                self.prestar_con_let(
                    &format!("{m}{v}"),
                    &v,
                    signo,
                    &format!("*{}", p.nombre),
                    tipo,
                    mutable,
                );
            }
            // `let a = b;`
            16..=18 => {
                let b = self.uno_de(&self.visibles())?;
                let (v, m, mutable) = self.nueva(b.tipo, b.elementos);
                let op = if b.tipo.se_copia() { "copiar" } else { "mover" };
                self.linea(
                    &format!("let {m}{v} = {};", b.nombre),
                    &format!(
                        "{{ op = \"{op}\", de = \"{}\", a = \"{v}\"{mutable} }}",
                        b.nombre
                    ),
                );
            }
            19 => {
                let sitio = self.texto()?;
                let (v, m, mutable) = self.nueva(Tipo::Texto, 0);
                self.linea(
                    &format!("let {m}{v} = {sitio};"),
                    &format!("{{ op = \"mover\", de = \"{sitio}\", a = \"{v}\"{mutable} }}"),
                );
            }
            20 => {
                let sitio = self.texto()?;
                let (v, m, mutable) = self.nueva(Tipo::Texto, 0);
                self.linea(
                    &format!("let {m}{v} = {sitio}.clone();"),
                    &format!("{{ op = \"clonar\", de = \"{sitio}\", a = \"{v}\"{mutable} }}"),
                );
            }
            // Asignar.
            21 | 22 => {
                let v = self.de(&[
                    Tipo::Texto,
                    Tipo::Numero,
                    Tipo::Visita,
                    Tipo::Obra,
                    Tipo::Caja,
                ])?;
                let (sitio, codigo, valor) = match v.tipo {
                    Tipo::Numero => (v.nombre, "6".into(), "{ entero = 6 }".into()),
                    Tipo::Visita => {
                        let (escrito, valor) = self.una_visita()?;
                        (v.nombre, escrito, valor)
                    }
                    Tipo::Obra if self.a_veces(2) => {
                        let sitio = self.texto()?;
                        let valor = format!("{{ pase = {{ de = \"{sitio}\", tipo = \"obra\" }} }}");
                        (v.nombre, format!("&mut {sitio}"), valor)
                    }
                    _ => {
                        let sitio = match v.tipo {
                            Tipo::Obra => format!("*{}", v.nombre),
                            Tipo::Caja => format!("{}.a", v.nombre),
                            _ => v.nombre,
                        };
                        let nuevo = ("String::from(\"z\")".into(), "{ texto = \"z\" }".into());
                        let (codigo, valor) = match self.de(&[Tipo::Texto]) {
                            Some(otra) if self.a_veces(3) && otra.nombre != sitio => (
                                otra.nombre.clone(),
                                format!("{{ mover = \"{}\" }}", otra.nombre),
                            ),
                            _ => nuevo,
                        };
                        (sitio, codigo, valor)
                    }
                };
                self.linea(
                    &format!("{sitio} = {codigo};"),
                    &format!("{{ op = \"asignar\", variable = \"{sitio}\", valor = {valor} }}"),
                );
            }
            // Cambiar.
            23 | 24 => {
                let sitio = match self.de(&[Tipo::Obra]) {
                    Some(p) if self.a_veces(2) => p.nombre,
                    _ => self.texto()?,
                };
                self.linea(
                    &format!("{sitio}.push('y');"),
                    &format!("{{ op = \"modificar\", variable = \"{sitio}\", nuevo = {{ texto = \"xy\" }} }}"),
                );
            }
            // Mirar.
            25..=27 => {
                let v = self.de(&[Tipo::Texto, Tipo::Numero, Tipo::Visita, Tipo::Obra])?;
                self.linea(
                    &format!("println!(\"{{{}}}\");", v.nombre),
                    &format!("{{ op = \"usar\", variable = \"{}\" }}", v.nombre),
                );
            }
            // Llamar.
            28 => {
                let (escrito, valor) = self.una_visita()?;
                self.llamar("mirar", 2, &[("_s", escrito, valor)], None, "");
            }
            29 => {
                let (escrito, valor) = self.una_obra()?;
                if self.a_veces(2) {
                    self.llamar("cambiar", 3, &[("_s", escrito, valor)], None, "");
                } else {
                    let vuelve = "valor = { mover = \"s\" }";
                    self.llamar(
                        "prestada",
                        6,
                        &[("s", escrito, valor)],
                        Some(Tipo::Obra),
                        vuelve,
                    );
                }
            }
            30 => {
                let sitio = self.texto()?;
                let valor = format!("{{ mover = \"{sitio}\" }}");
                self.llamar("guardar", 4, &[("_s", sitio, valor)], None, "");
            }
            31 => {
                let (a, va) = self.una_visita()?;
                let (b, vb) = self.una_visita()?;
                let vuelve = "valor = { copiar = \"a\" }, hilos = [\"a\", \"_b\"]";
                let argumentos = [("a", a, va), ("_b", b, vb)];
                self.llamar("elegir", 5, &argumentos, Some(Tipo::Visita), vuelve);
            }
            // Estantes.
            32 => {
                let v = self.de(&[Tipo::Estante, Tipo::Pases])?;
                if v.tipo == Tipo::Pases {
                    let (escrito, valor) = self.una_visita()?;
                    self.empujar(&v.nombre, &escrito, &valor);
                } else if v.elementos > 0 && self.a_veces(2) {
                    let (p, m, mutable) = self.nueva(Tipo::Visita, 0);
                    self.linea(
                        &format!("let {m}{p} = &{}[0];", v.nombre),
                        &format!("{{ op = \"prestar\", de = \"{}\", a = \"{p}\", tipo = \"visita\", elemento = 0{mutable} }}", v.nombre).replace(", mutable = true", ""),
                    );
                    if m == "mut " {
                        // `prestar` siempre guarda el pase sin `mut`.
                        let ultima = self.lineas.last_mut().unwrap();
                        *ultima = ultima.replace("let mut ", "let ");
                    }
                } else {
                    let (escrito, valor) = match self.de(&[Tipo::Texto]) {
                        Some(t) => (t.nombre.clone(), format!("{{ mover = \"{}\" }}", t.nombre)),
                        None => ("String::new()".into(), "{ texto = \"\" }".into()),
                    };
                    self.empujar(&v.nombre, &escrito, &valor);
                }
            }
            // Bloques.
            _ => {
                if self.bloques.len() > 1 && self.a_veces(2) {
                    self.cerrar();
                } else if self.bloques.len() < 4 {
                    self.linea("{", "{ op = \"abrir_ambito\" }");
                    self.bloques.push(Vec::new());
                }
            }
        }
        Some(())
    }

    fn cerrar(&mut self) {
        self.bloques.pop();
        self.linea("}", "{ op = \"cerrar_ambito\" }");
    }

    fn empujar(&mut self, vec: &str, escrito: &str, valor: &str) {
        for v in self.bloques.iter_mut().flatten() {
            if v.nombre == vec {
                v.elementos += 1;
            }
        }
        self.linea(
            &format!("{vec}.push({escrito});"),
            &format!("{{ op = \"empujar\", vec = \"{vec}\", valor = {valor} }}"),
        );
    }

    /// `let v = &sitio;`. Con `mut` se escribe como `declarar`, que es quien lo admite.
    fn prestar_con_let(
        &mut self,
        a: &str,
        v: &str,
        signo: &str,
        de: &str,
        tipo: &str,
        mutable: &str,
    ) {
        let op = if mutable.is_empty() {
            format!("{{ op = \"prestar\", de = \"{de}\", a = \"{v}\", tipo = \"{tipo}\" }}")
        } else {
            format!(
                "{{ op = \"declarar\", variable = \"{v}\", valor = {{ pase = {{ de = \"{de}\", tipo = \"{tipo}\" }} }}{mutable} }}"
            )
        };
        self.linea(&format!("let {a} = {signo}{de};"), &op);
    }

    fn llamar(
        &mut self,
        funcion: &str,
        firma: usize,
        argumentos: &[(&str, String, String)],
        devuelve: Option<Tipo>,
        vuelve: &str,
    ) {
        let escritos: Vec<&str> = argumentos.iter().map(|(_, e, _)| e.as_str()).collect();
        let valores: Vec<String> = argumentos
            .iter()
            .map(|(p, _, v)| format!("{{ parametro = \"{p}\", valor = {v} }}"))
            .collect();
        let entrar = format!(
            "{{ op = \"entrar\", funcion = \"{funcion}\", firma = {firma}, argumentos = [{}] }}",
            valores.join(", ")
        );
        let llamada = format!("{funcion}({});", escritos.join(", "));
        match devuelve {
            None => {
                self.linea(&llamada, &entrar);
                self.paso(firma, "{ op = \"cerrar_ambito\" }");
            }
            Some(tipo) => {
                let (v, m, mutable) = self.nueva(tipo, 0);
                self.linea(&format!("let {m}{v} = {llamada}"), &entrar);
                self.paso(
                    firma,
                    &format!("{{ op = \"volver\", a = \"{v}\", {vuelve}{mutable} }}"),
                );
            }
        }
    }

    fn guion(self) -> Guion {
        let mut toml = format!(
            "id = \"G00-azar\"\ntitulo = \"Azar\"\nescena = \"memoria\"\nresultado = {{ tipo = \"no_compila\", errores = [] }}\ncodigo = '''\n{}\n'''\n",
            self.lineas.join("\n")
        );
        for (linea, ops) in &self.pasos {
            writeln!(
                toml,
                "[[paso]]\nlinea = {linea}\nops = [{ops}]\nnarracion = \"Azar.\""
            )
            .unwrap();
        }
        leer_toml(&toml).unwrap_or_else(|e| panic!("{e}\n{toml}"))
    }
}

fn programa(azar: &mut Azar) -> Guion {
    let mut p = Programa {
        azar,
        lineas: CABECERA.map(String::from).to_vec(),
        pasos: vec![(
            CABECERA.len(),
            "{ op = \"entrar\", funcion = \"main\" }".into(),
        )],
        bloques: vec![Vec::new()],
        creadas: 0,
    };
    let largo = 5 + p.azar.hasta(12) as usize;
    while p.lineas.len() < CABECERA.len() + largo {
        p.sentencia();
    }
    while !p.bloques.is_empty() {
        p.cerrar();
    }
    p.guion()
}

#[test]
fn rustc_da_la_razon_al_comprobador() {
    let Some(rustc) = rustc() else { return };
    let cuantos: usize = std::env::var("AZAR").map_or(80, |n| n.parse().expect("un número"));
    let semilla = std::env::var("SEMILLA").map_or(6, |n| n.parse().expect("un número"));
    let mut azar = Azar::nuevo(semilla);
    let guiones: Vec<Guion> = (0..cuantos).map(|_| programa(&mut azar)).collect();
    let siguiente = AtomicUsize::new(0);
    let compilan = AtomicUsize::new(0);
    let varios = AtomicUsize::new(0);
    let reconocidos = AtomicUsize::new(0);
    let fallos = Mutex::new(Vec::new());
    std::thread::scope(|hilos| {
        for _ in 0..5 {
            hilos.spawn(|| {
                while let Some(guion) = guiones.get(siguiente.fetch_add(1, Ordering::Relaxed)) {
                    let real = comun::rustc_dice(&rustc, &guion.codigo);
                    let juguete = match resolver(guion) {
                        Ok(r) => veredicto_del_comprobador(&r),
                        Err(e) => {
                            let texto = format!("{e}\n{}", numerado(&guion.codigo));
                            fallos.lock().unwrap().push(texto);
                            continue;
                        }
                    };
                    let de_acuerdo = match (&juguete, &real) {
                        (Veredicto::Compila, Veredicto::Compila) => {
                            compilan.fetch_add(1, Ordering::Relaxed);
                            true
                        }
                        (Veredicto::NoCompila(j), Veredicto::NoCompila(r)) => {
                            if r.len() > 1 {
                                // Un guion declara un solo error. Con varios, basta con que ninguno
                                // de los dos lo dé por bueno; se cuenta cuántos se reconocen.
                                varios.fetch_add(1, Ordering::Relaxed);
                                reconocidos
                                    .fetch_add(usize::from(r.contains(&j[0])), Ordering::Relaxed);
                                true
                            } else {
                                r == j
                            }
                        }
                        _ => false,
                    };
                    if !de_acuerdo {
                        fallos.lock().unwrap().push(format!(
                            "el juguete dice «{}» y rustc, «{}»:\n{}",
                            juguete.describir(),
                            real.describir(),
                            numerado(&guion.codigo)
                        ));
                    }
                }
            });
        }
    });
    let compilan = compilan.into_inner();
    let mut fallos = fallos.into_inner().unwrap();
    fallos.sort_by_key(String::len);
    println!(
        "{cuantos} programas: {compilan} compilan y {varios:?} tienen varios errores ({reconocidos:?} con el del juguete entre ellos)"
    );
    assert!(
        fallos.is_empty(),
        "{} de {cuantos} no coinciden. Los más cortos:\n\n{}",
        fallos.len(),
        fallos[..fallos.len().min(8)].join("\n\n")
    );
    // Si casi todos compilaran, o casi ninguno, la prueba no probaría nada.
    assert!(compilan * 20 > cuantos && compilan * 20 < cuantos * 19);
}

fn numerado(codigo: &str) -> String {
    codigo
        .lines()
        .enumerate()
        .skip(CABECERA.len() - 1)
        .map(|(n, l)| format!("{:>3} {l}", n + 1))
        .collect::<Vec<_>>()
        .join("\n")
}
