//! Los moldes de `cargo xtask reto nuevo`: un reto de cada tipo con todo lo que hay que rellenar.
//!
//! Lo que va entre `...` está sin escribir, y `cargo xtask contenido` lo irá pidiendo. La forma, en
//! cambio, ya es la buena: hay una prueba que lee todos los moldes.

use super::fuente::TipoReto;

/// Lo que cambia de un reto a otro del mismo tipo.
pub struct Datos<'a> {
    pub id: &'a str,
    pub concepto: &'a str,
    pub libro: &'a str,
}

/// El texto de un reto nuevo, listo para guardar.
pub fn reto(tipo: TipoReto, datos: &Datos) -> String {
    let Datos {
        id,
        concepto,
        libro,
    } = datos;
    let Molde {
        enunciado,
        codigo,
        verificacion,
        tabla,
    } = molde(tipo);
    let nombre = tipo.nombre();
    let mut texto = format!(
        r#"#:schema ../../../esquema/reto.schema.json
id = "{id}"
tipo = "{nombre}"
titulo = "..."
nivel = "N2"                     # N1 reconocer, N2 aplicar, N3 analizar
conceptos = ["{concepto}"]
estado = "borrador"
enunciado = "{enunciado}"
libro = "{libro}"
explicacion = """
El porqué, en dos o tres frases. Se enseña siempre, se acierte o se falle.
"""
pistas = [
    {{ herramienta = "estetoscopio", texto = "Qué concepto está en juego y una pregunta guía." }},
    {{ herramienta = "rayos_x", texto = "Dónde mirar.", lineas = [2] }},
    {{ herramienta = "chuleta", texto = "Un caso parecido, no igual, ya resuelto." }},
]
"#
    );
    if let Some(codigo) = codigo {
        texto.push_str(&format!("codigo = '''\n{codigo}'''\n"));
    }
    if let Some(verificacion) = verificacion {
        texto.push_str(&format!("\n[verificacion]\n{verificacion}"));
    }
    texto.push('\n');
    texto.push_str(tabla);
    if tipo.es_de_elegir() {
        texto.push_str(PORQUE);
    }
    texto
}

struct Molde {
    enunciado: &'static str,
    codigo: Option<&'static str>,
    verificacion: Option<&'static str>,
    tabla: &'static str,
}

const PROGRAMA: &str = "fn main() {
    let botin = 5;
    println!(\"{botin}\");
}
";

const COMPILA: &str = "resultado = \"compila\"
salida = '''
5
'''
";

const PORQUE: &str = r#"
[porque]
razones = [
    { texto = "La razón buena.", correcta = true },
    { texto = "Una idea equivocada.", malentendido = "..." },
    { texto = "Otra idea equivocada.", malentendido = "..." },
]
"#;

fn molde(tipo: TipoReto) -> Molde {
    let con = |enunciado, tabla| Molde {
        enunciado,
        codigo: Some(PROGRAMA),
        verificacion: Some(COMPILA),
        tabla,
    };
    let sin_codigo = |enunciado, tabla| Molde {
        enunciado,
        codigo: None,
        verificacion: None,
        tabla,
    };
    match tipo {
        TipoReto::OpcionMultiple => con(
            "¿...?",
            r#"[opcion_multiple]

[[opcion_multiple.opciones]]
texto = "La buena"
correcta = true
al_acertar = "..."

[[opcion_multiple.opciones]]
texto = "Una que tienta"
malentendido = "..."
feedback = "Tiene sentido si..., pero..."

[[opcion_multiple.opciones]]
texto = "Otra que tienta"
malentendido = "..."
feedback = "..."
"#,
        ),
        TipoReto::PredecirSalida => con(
            "Escribe exactamente lo que aparece en la pantalla:",
            r#"[predecir_salida]
modo = "escribir"                # o "elegir" en N1, con [[predecir_salida.candidatas]]
# Si entra en pánico: 2 o 3 [[predecir_salida.mensajes]] equivocados, con texto, malentendido y feedback.

[[predecir_salida.conocidas]]
salida = "..."
malentendido = "..."
feedback = "Tiene sentido si..., pero..."
"#,
        ),
        TipoReto::Compila => con(
            "¿Compila este programa?",
            r#"[compila]

# Lo que se ofrece a quien dice «No compila». Si no compila, uno lleva `correcto = true`.
[[compila.motivos]]
texto = "..."
malentendido = "..."
feedback = "..."

[[compila.motivos]]
texto = "..."
malentendido = "..."
feedback = "..."

[[compila.motivos]]
texto = "..."
malentendido = "..."
feedback = "..."

# Lo que se ofrece a quien dice «Compila». Si compila, una es la real y lleva `correcta = true`.
[[compila.salidas]]
salida = '''
5
'''
correcta = true

[[compila.salidas]]
salida = "..."
malentendido = "..."
feedback = "..."
"#,
        ),
        TipoReto::Hueco => Molde {
            codigo: Some(
                "fn main() {
    let botin = @@valor@@;
    println!(\"{botin}\");
}
",
            ),
            ..con(
                "Completa el hueco para que imprima 5:",
                r#"[hueco]
modo = "escribir"                # o "fichas", con `fichas = [...]`

[[hueco.huecos]]
id = "valor"
aceptadas = [{ texto = "5" }]

[[hueco.huecos.incorrectas]]
texto = "..."
malentendido = "..."
feedback = "..."
"#,
            )
        },
        TipoReto::Ordenar => con(
            "Ordena las líneas para que imprima 5:",
            r#"[ordenar]
fijas = [1, 4]
libres = []
exhaustivo = true
"#,
        ),
        TipoReto::Arreglar => Molde {
            codigo: Some(
                "fn main() {
    let botin: String = @@valor:5@@;
    println!(\"{botin}\");
}
",
            ),
            verificacion: Some(
                "resultado = \"no_compila\"
errores = [{ codigo = \"E0308\", linea = 2 }]
",
            ),
            ..con(
                "Arregla el programa para que imprima 5:",
                r#"[arreglar]
modo = "editar"                  # o "elegir", con [[arreglar.propuestas]]
salida_esperada = "5"

[[arreglar.arreglos]]
zonas = { valor = '5.to_string()' }
recomendado = true

[[arreglar.incorrectos]]
zonas = { valor = '...' }
malentendido = "..."
feedback = "..."
"#,
            )
        },
        TipoReto::ElegirTipo => sin_codigo(
            "Elige el molde de cada dato:",
            r#"[elegir_tipo]
modo = "tabla"
opciones = ["u8", "f64", "char"]

[[elegir_tipo.filas]]
dato = "La edad del Jefe"
variable = "edad"
valor = "65"
mejor = "u8"
feedback_general = "..."

[[elegir_tipo.filas]]
dato = "..."
variable = "peso"
valor = "12.5"
mejor = "f64"
feedback_general = "..."

[[elegir_tipo.filas]]
dato = "..."
variable = "inicial"
valor = "'G'"
mejor = "char"
feedback_general = "..."
"#,
        ),
        TipoReto::EncontrarBug => con(
            "Tendría que imprimir 6. ¿En qué línea está el fallo?",
            r#"[encontrar_bug]
salida_esperada = "6"
lineas_culpables = [2]
modo_arreglo = "escribir"

[[encontrar_bug.arreglos]]
linea = 2
texto = "    let botin = 6;"

[[encontrar_bug.lineas_tentadoras]]
linea = 3
malentendido = "..."
feedback = "..."
"#,
        ),
        TipoReto::CompletarMatch => Molde {
            codigo: Some(
                "fn main() {
    let texto = match 5 {
        @@pocos@@ => \"pocos\",
        @@muchos@@ => \"muchos\",
    };
    println!(\"{texto}\");
}
",
            ),
            verificacion: Some(
                "resultado = \"compila\"
salida = '''
pocos
'''
",
            ),
            ..con(
                "Completa los brazos para que imprima «pocos»:",
                r#"[completar_match]
modo = "paleta"
paleta = ["0..=5", "_", "6"]
brazos = [
    { id = "pocos", aceptadas = ["0..=5"] },
    { id = "muchos", aceptadas = ["_"] },
]

[[completar_match.fichas]]
texto = "6"
malentendido = "..."
feedback = "..."
"#,
            )
        },
        TipoReto::Traza => Molde {
            verificacion: None,
            ..con(
                "¿Quién tiene la llave después de cada línea?",
                r#"# La respuesta se calcula con su guion: `guion = "G05-..."` va en la cabecera.
[traza]
columnas = ["botin"]
lineas = [2, 3]
vocabulario = "propiedad"        # o "valores"
"#,
            )
        },
        TipoReto::LeerFicha => sin_codigo(
            "Lee la ficha del Escribano y contesta:",
            r#"[leer_ficha]
de = "R05.18"                    # un reto que no compila

[[leer_ficha.preguntas]]
tipo = "codigo"

[[leer_ficha.preguntas]]
tipo = "linea_principal"
"#,
        ),
        TipoReto::Senalar => con(
            "Toca la línea que responde:",
            r#"[senalar]
pregunta = "Toca la línea en la que..."
lineas = [2]                     # mejor, `de_guion = { evento = "mover", variable = "botin" }`
"#,
        ),
        TipoReto::Escribir => Molde {
            codigo: None,
            ..con(
                "Escribe un programa que imprima 5:",
                r#"[escribir]
forma = "programa"               # o "funciones", "pruebas" y "cerradura"
plantilla = '''
fn main() {
    // Aquí va tu programa.
}
'''
solucion = '''
fn main() {
    println!("5");
}
'''

[[escribir.pruebas]]
nombre = "Imprime 5"
visible = true
salida = '''
5
'''
"#,
            )
        },
        TipoReto::Encargo => sin_codigo(
            "Haz que el juego de la etapa...:",
            r#"[encargo]
etapa = "etapa01_hola"
validacion = "manual"            # o "sabotaje", "salida_contiene" y "pruebas"
"#,
        ),
        TipoReto::Montaje => Molde {
            codigo: None,
            ..con(
                "Monta la caja, paso a paso:",
                r#"[montaje]
programa = '''
fn main() {
    println!("5");
}
'''
pasos = ["R05.1", "R05.2", "R05.3"]
invitacion = "..."
"#,
            )
        },
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::contenido::fuente::RetoFuente;

    /// Los moldes se quedarían viejos sin avisar al cambiar el formato de un tipo.
    #[test]
    fn todos_los_moldes_se_leen() {
        let datos = Datos {
            id: "R05.61",
            concepto: "C05.4",
            libro: "4.1",
        };
        for tipo in TipoReto::TODOS {
            let texto = reto(tipo, &datos);
            let leido: RetoFuente = toml::from_str(&texto)
                .unwrap_or_else(|e| panic!("{}: {e}\n{texto}", tipo.nombre()));
            assert_eq!(leido.tipo, tipo);
            assert_eq!(leido.id, "R05.61");
            if let Some(pide) = tipo.pide_codigo() {
                assert_eq!(leido.codigo.is_some(), pide, "{}", tipo.nombre());
            }
            if let Some(pide) = tipo.pide_verificacion() {
                assert_eq!(leido.verificacion.is_some(), pide, "{}", tipo.nombre());
            }
            assert_eq!(leido.porque.is_some(), tipo.es_de_elegir());
        }
    }
}
