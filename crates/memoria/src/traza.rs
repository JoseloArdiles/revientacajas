//! La tabla de una traza: cómo está cada variable después de cada línea (reto T10; plan maestro
//! 6.6.7).
//!
//! Sale del guion ya resuelto, así que no puede decir otra cosa que la lámina. La calcula
//! `cargo xtask contenido`; al juego le llega hecha.
//!
//! **Rust que se ve aquí:** `peekable()` deja mirar el siguiente elemento de un iterador antes de
//! cogerlo. Así se para justo en el último paso de cada línea (parada 15).

use crate::escena::{Casillero, Contenido, Escena, EstadoCasillero, EstadoTaquilla, Id};
use crate::guion::TipoPase;
use crate::resolver::Resuelto;

/// Lo que se pregunta de cada variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pregunta {
    /// Su estado: dueño, movido...
    Propiedad,
    /// Cuánto vale.
    Valor,
}

/// Todavía no existe, o ya no hay nada que decir de ella.
pub const NADA: &str = "—";
/// Estas palabras son las que se eligen en la tabla. `nucleo` tiene las mismas para corregir, en
/// `evaluar/traza.rs`: si cambia una, cambia en los dos sitios.
pub const DUENO: &str = "dueño";
pub const MOVIDO: &str = "movido";
pub const VISITA: &str = "pase de visita";
pub const OBRA: &str = "pase de obra";
pub const LIBERADO: &str = "liberado";

/// Una fila por cada línea de `lineas` y una casilla por cada variable de `columnas`.
///
/// Las líneas van en el orden en que se ejecutan: en un bucle, la misma puede salir varias veces.
///
/// Es un error del reto pedir una línea por la que el guion no pasa o una variable que no existe.
pub fn tabla(
    resuelto: &Resuelto,
    pregunta: Pregunta,
    columnas: &[String],
    lineas: &[u32],
) -> Result<Vec<Vec<String>>, String> {
    if let Some(error) = &resuelto.error {
        return Err(format!(
            "el programa del guion no compila ({}): no llega a ejecutarse",
            error.codigo
        ));
    }
    let mut casillas: Vec<String> = vec![NADA.to_string(); columnas.len()];
    let mut declarada = vec![false; columnas.len()];
    // Las taquillas de las que cada variable tenía la llave la última vez que se la vio.
    let mut suyas: Vec<Vec<Id>> = vec![Vec::new(); columnas.len()];
    let mut tabla = Vec::with_capacity(lineas.len());
    let mut pasos = resuelto.pasos.iter().peekable();
    for linea in lineas {
        let mut ha_pasado = false;
        // Hasta el último de los pasos seguidos de esa línea.
        while let Some(paso) = pasos.next_if(|p| !ha_pasado || u32::from(p.linea) == *linea) {
            ha_pasado |= u32::from(paso.linea) == *linea;
            for (n, columna) in columnas.iter().enumerate() {
                match buscar(&paso.escena, columna)? {
                    Some(c) => {
                        declarada[n] = true;
                        suyas[n] = c.contenido.taquillas().into_iter().cloned().collect();
                        casillas[n] = match pregunta {
                            Pregunta::Propiedad => estado(&paso.escena, c).to_string(),
                            Pregunta::Valor => valor(&paso.escena, c),
                        };
                    }
                    // Acaba de cerrarse su bloque. Quien ya había entregado la llave se queda como
                    // estaba: no había nada que liberar.
                    None if declarada[n] => {
                        // Si su taquilla sigue ocupada, es que la llave salió con el valor devuelto.
                        let sigue = |id: &Id| {
                            let taquilla = paso.escena.taquilla(id);
                            taquilla.is_some_and(|t| t.estado == EstadoTaquilla::Ocupada)
                        };
                        casillas[n] = if suyas[n].iter().any(sigue) {
                            MOVIDO.to_string()
                        } else {
                            al_cerrar(pregunta, &casillas[n]).to_string()
                        };
                    }
                    None => {}
                }
            }
        }
        if !ha_pasado {
            return Err(format!(
                "el guion no pasa por la línea {linea} después de las anteriores"
            ));
        }
        tabla.push(casillas.clone());
    }
    match declarada.iter().position(|d| !d) {
        Some(n) => Err(format!("`{}` no aparece en el guion", columnas[n])),
        None => Ok(tabla),
    }
}

/// La variable que se ve con ese nombre: la última que se declaró. Con el mismo nombre en dos
/// funciones a la vez no se sabría de cuál se habla.
fn buscar<'a>(escena: &'a Escena, nombre: &str) -> Result<Option<&'a Casillero>, String> {
    let mut encontradas = escena.bandejas.iter().filter_map(|bandeja| {
        let casilleros = bandeja.ambitos.iter().flat_map(|a| &a.casilleros);
        casilleros.rev().find(|c| c.nombre == nombre)
    });
    match (encontradas.next(), encontradas.next()) {
        (Some(_), Some(_)) => Err(format!(
            "hay una variable `{nombre}` en dos funciones a la vez: cambia el nombre de una"
        )),
        (una, _) => Ok(una),
    }
}

fn estado(escena: &Escena, c: &Casillero) -> &'static str {
    match (c.estado, &c.contenido) {
        (EstadoCasillero::SinValor, _) => NADA,
        (EstadoCasillero::Movido { .. }, _) => MOVIDO,
        (EstadoCasillero::Vivo, Contenido::Pase { pase }) => match escena.pase(pase) {
            Some(p) if p.tipo == TipoPase::Obra => OBRA,
            _ => VISITA,
        },
        // Un literal es un `&'static str`: se mira, no se tiene.
        (EstadoCasillero::Vivo, Contenido::Rotulo { .. }) => VISITA,
        (EstadoCasillero::Vivo, _) => DUENO,
    }
}

fn valor(escena: &Escena, c: &Casillero) -> String {
    match (c.estado, &c.contenido) {
        (EstadoCasillero::Movido { .. }, _) => MOVIDO.into(),
        (_, Contenido::Nada) => NADA.into(),
        (_, contenido) => escena.escrito(contenido),
    }
}

/// Lo que queda de una variable cuando se cierra su bloque.
fn al_cerrar(pregunta: Pregunta, antes: &str) -> &'static str {
    match (pregunta, antes) {
        (_, MOVIDO) => MOVIDO,
        // Lo suyo se libera. Un pase no: se devuelve, y de lo que miraba responde su dueño.
        (Pregunta::Propiedad, DUENO | LIBERADO) => LIBERADO,
        _ => NADA,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::guion::{Argumento, Guion, Op, Paso, ResultadoDeclarado, Valor};
    use crate::resolver::resolver;

    /// Un guion con sus pasos: la línea y lo que pasa en ella.
    fn guion(pasos: Vec<(u16, Vec<Op>)>) -> Resuelto {
        let pasos = pasos.into_iter().map(|(linea, ops)| Paso {
            linea,
            ops,
            narracion: "Un paso.".into(),
            hipotesis: None,
            supuesta: None,
            otra_vez: false,
        });
        resolver(&Guion {
            id: "G05-prueba".into(),
            titulo: "Prueba".into(),
            escena: "memoria".into(),
            codigo: String::new(),
            resultado: ResultadoDeclarado::Compila { salida: None },
            sonda: None,
            simplificado: None,
            optimizado: false,
            lineas_sin_paso: Vec::new(),
            archivos: Vec::new(),
            pasos: pasos.collect(),
        })
        .unwrap()
    }

    fn entrar(funcion: &str) -> Op {
        Op::Entrar {
            funcion: funcion.into(),
            argumentos: Vec::new(),
            firma: None,
        }
    }

    fn declarar(variable: &str, valor: Valor) -> Op {
        Op::Declarar {
            variable: variable.into(),
            tipo: None,
            mutable: true,
            valor: Some(valor),
            capacidad: None,
        }
    }

    fn prestar(de: &str, a: &str, tipo: TipoPase) -> Op {
        Op::Prestar {
            de: de.into(),
            a: Some(a.into()),
            tipo,
            elemento: None,
            tramo: None,
            motivo: None,
        }
    }

    fn oro() -> Valor {
        Valor::Texto("oro".into())
    }

    fn en_tabla(
        resuelto: &Resuelto,
        pregunta: Pregunta,
        columnas: &[&str],
        lineas: &[u32],
    ) -> Result<Vec<String>, String> {
        let columnas: Vec<String> = columnas.iter().map(ToString::to_string).collect();
        let filas = tabla(resuelto, pregunta, &columnas, lineas)?;
        Ok(filas.into_iter().map(|f| f.join(" | ")).collect())
    }

    /// El reto R05.53 del plan: `clone()` deja dos dueños de dos taquillas.
    #[test]
    fn quien_tiene_cada_llave() {
        let (de, a) = (|| "botin".to_string(), || "copia".to_string());
        let clonado = guion(vec![
            (1, vec![entrar("main")]),
            (2, vec![declarar("botin", oro())]),
            (
                3,
                vec![Op::Clonar {
                    de: de(),
                    a: a(),
                    mutable: false,
                }],
            ),
            (4, vec![Op::Usar { variable: de() }]),
            (5, vec![Op::CerrarAmbito]),
        ]);
        let tabla = en_tabla(
            &clonado,
            Pregunta::Propiedad,
            &["botin", "copia"],
            &[2, 3, 4, 5],
        );
        assert_eq!(
            tabla.unwrap(),
            [
                "dueño | —",
                "dueño | dueño",
                "dueño | dueño",
                "liberado | liberado"
            ]
        );

        // Quien entregó la llave ya no tiene nada que liberar.
        let movido = guion(vec![
            (1, vec![entrar("main")]),
            (2, vec![declarar("botin", oro())]),
            (
                3,
                vec![Op::Mover {
                    de: de(),
                    a: a(),
                    mas: None,
                    mutable: false,
                }],
            ),
            (5, vec![Op::CerrarAmbito]),
        ]);
        let columnas = ["botin", "copia"];
        let estados = en_tabla(&movido, Pregunta::Propiedad, &columnas, &[2, 3, 5]);
        assert_eq!(
            estados.unwrap(),
            ["dueño | —", "movido | dueño", "movido | liberado"]
        );
        let valores = en_tabla(&movido, Pregunta::Valor, &columnas, &[2, 3, 5]);
        assert_eq!(
            valores.unwrap(),
            ["\"oro\" | —", "movido | \"oro\"", "movido | —"]
        );
    }

    /// `fn sellar(bulto: String) -> String { bulto }`: al terminar, `bulto` no libera nada, porque su llave
    /// ha salido con el resultado.
    #[test]
    fn lo_que_se_devuelve_sale_con_su_llave() {
        let resuelto = guion(vec![
            (5, vec![entrar("main")]),
            (6, vec![declarar("carga", oro())]),
            (
                1,
                vec![Op::Entrar {
                    funcion: "sellar".into(),
                    argumentos: vec![Argumento {
                        parametro: "bulto".into(),
                        tipo: None,
                        mutable: false,
                        valor: Valor::Mover("carga".into()),
                    }],
                    firma: None,
                }],
            ),
            (
                2,
                vec![Op::Volver {
                    valor: Some(Valor::Mover("bulto".into())),
                    a: Some("sellada".into()),
                    tipo: None,
                    mutable: false,
                    hilos: Vec::new(),
                    tubo: false,
                }],
            ),
            (8, vec![Op::CerrarAmbito]),
        ]);
        let columnas = ["carga", "bulto", "sellada"];
        let estados = en_tabla(&resuelto, Pregunta::Propiedad, &columnas, &[6, 1, 2, 8]);
        assert_eq!(
            estados.unwrap(),
            [
                "dueño | — | —",
                "movido | dueño | —",
                "movido | movido | dueño",
                "movido | movido | liberado",
            ]
        );
    }

    #[test]
    fn los_pases_y_los_bloques() {
        let resuelto = guion(vec![
            (1, vec![entrar("main")]),
            (2, vec![declarar("botin", oro())]),
            (3, vec![Op::AbrirAmbito]),
            (4, vec![prestar("botin", "obra", TipoPase::Obra)]),
            (
                5,
                vec![Op::Usar {
                    variable: "obra".into(),
                }],
            ),
            (6, vec![Op::CerrarAmbito]),
            (7, vec![prestar("botin", "visita", TipoPase::Visita)]),
            (8, vec![Op::CerrarAmbito]),
        ]);
        let columnas = ["botin", "obra", "visita"];
        let lineas = [4, 6, 7, 8];
        let estados = en_tabla(&resuelto, Pregunta::Propiedad, &columnas, &lineas);
        assert_eq!(
            estados.unwrap(),
            [
                "dueño | pase de obra | —",
                "dueño | — | —",
                "dueño | — | pase de visita",
                "liberado | — | —",
            ]
        );
        let valores = en_tabla(&resuelto, Pregunta::Valor, &columnas, &[4, 7]);
        assert_eq!(
            valores.unwrap(),
            ["\"oro\" | &mut botin | —", "\"oro\" | — | &botin"]
        );
    }

    /// El reto R01.6 del plan, y el mismo nombre dos veces; en un bucle, la misma línea también.
    #[test]
    fn los_valores_cambian_linea_a_linea() {
        let asignar = |valor| Op::Asignar {
            variable: "dinero".into(),
            valor: Valor::Entero(valor),
        };
        let resuelto = guion(vec![
            (1, vec![entrar("main")]),
            (2, vec![declarar("dinero", Valor::Entero(60))]),
            (4, vec![asignar(40)]),
            (4, vec![asignar(20)]),
            (5, vec![declarar("dinero", Valor::Entero(7))]),
            (4, vec![asignar(9)]),
        ]);
        let valores = en_tabla(&resuelto, Pregunta::Valor, &["dinero"], &[2, 4, 5, 4]);
        assert_eq!(valores.unwrap(), ["60", "20", "7", "9"]);
    }

    #[test]
    fn lo_que_no_se_puede_preguntar() {
        let pasos = || {
            vec![
                (1, vec![entrar("main")]),
                (2, vec![declarar("a", Valor::Entero(1))]),
                (3, vec![entrar("otra"), declarar("a", Valor::Entero(2))]),
            ]
        };
        let resuelto = guion(pasos());
        let error = |columnas: &[&str], lineas: &[u32]| {
            en_tabla(&resuelto, Pregunta::Valor, columnas, lineas).unwrap_err()
        };
        assert!(error(&["a"], &[2, 3]).contains("en dos funciones a la vez"));
        assert!(error(&["b"], &[2]).contains("`b` no aparece"));
        assert!(error(&["b"], &[2, 2]).contains("no pasa por la línea 2"));

        let mut no_compila = guion(pasos());
        no_compila.error = Some(crate::ErrorPrestamo {
            codigo: "E0382".into(),
            linea: 3,
            relacionadas: Vec::new(),
            mensaje: String::new(),
            culpable: None,
            piezas_relacionadas: Vec::new(),
        });
        assert!(
            en_tabla(&no_compila, Pregunta::Valor, &["a"], &[2])
                .unwrap_err()
                .contains("E0382")
        );
    }
}
