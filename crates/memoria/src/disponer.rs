//! `disponer`: dónde va cada pieza de la escena (plan 6.9.6).
//!
//! Es una función pura y determinista: la misma escena y el mismo ancho dan siempre las mismas
//! coordenadas. Las coordenadas son enteros en unidades SVG, así las instantáneas no dependen de
//! cómo redondea cada máquina los decimales.
//!
//! Reglas:
//!
//! - **Zonas.** Con 360 de ancho o más, mostrador a la izquierda (46 %), consigna a la derecha
//!   (46 %) y un 8 % de calle. Con menos (móvil), el mostrador encima y la consigna debajo.
//! - **Bandejas.** La de la función actual queda arriba. Dentro, los casilleros en orden de
//!   declaración; uno movido o tapado no se quita hasta que se cierra su bloque, así nada salta.
//! - **Taquillas.** En orden de creación, hasta 3 por fila si caben. Un texto ocupa una casilla por
//!   byte (la `ñ`, dos: cinta de teletipo); si no cabe en una fila, sigue en la siguiente.
//! - **Compuestos.** Un `struct` o una tupla con llaves dentro abre una fila por campo.
//! - **Llaves y pases.** Un icono en el sitio que los guarda; un pase temporal flota junto al
//!   casillero del dueño. Cada uno con su conector (una curva de Bézier) hasta lo que abre o mira.
//! - **Tablero.** Las rampas, la cinta, el organigrama... van encima de todo, en filas de tarjetas.
//! - **Rampas y organigrama.** El tablero de un `match` y el de los módulos tienen su propio dibujo: ver
//!   `disponer/rampas.rs` y `disponer/organigrama.rs`.
//! - **Talleres.** En la escena `taller`, encima del mostrador, cada función con una ventanilla por
//!   parámetro a la izquierda y su mostrador de salida a la derecha. Las zonas, una encima de otra, como
//!   en `molde`. Lo que cambia de sitio en el paso (una fotocopia, el resultado) lleva su cordel.
//! - **Rótulos.** Los literales de texto, debajo de todo, solo si los hay.
//! - **Moldes.** En la escena `molde`, cada casillero lleva su pie: cuántos bytes ocupa y la regla de
//!   su tipo con la aguja en su valor. Los *arrays* y las tuplas van en fila, pieza a pieza; los
//!   textos, en un tramo de cinta letra a letra. Las zonas van una encima de otra a cualquier ancho, y
//!   sin taquillas no hay consigna. Debajo, la báscula del número con el que se hacen cuentas.
//!
//! Cada pieza conserva su `id`: si la llave pasa de `botin` a `maleta`, cambian sus coordenadas
//! pero no su `id`, y la piel la desliza de un sitio a otro.
//!
//! **Rust que se ve aquí:** cada [`Pieza`] es una variante de un `enum` con sus propios datos
//! (parada 8). Y `Plano<'a>` guarda la escena prestada: el dibujo se hace mirándola, sin copiarla
//! (parada 13).

use serde::{Deserialize, Serialize};

use crate::escena::{
    Aviso, Bascula, Cabo, Casillero, ClaseCompuesto, ClaseTablero, ClaseTarjeta, ComoAcaba,
    Contenido, Destino, Escena, EstadoCasillero, EstadoTaquilla, EstadoTarjeta, FormaTaquilla,
    Habilidad, Id, Pase, Sello, Tablero,
};
use crate::guion::{ClaseDespacho, TipoPase};
use crate::texto::Texto;
use crate::tipos::{self, Molde};

mod gremio;
mod organigrama;
mod rampas;
mod sellos;

/// Ancho de referencia: la columna de la lámina en escritorio.
pub const ANCHO_REFERENCIA: i32 = 480;
/// Por debajo de este ancho, las zonas van una encima de otra.
pub const ANCHO_MINIMO_LADO_A_LADO: i32 = 360;

const MARGEN: i32 = 8;
const TITULO_ZONA: i32 = 28;
const HUECO: i32 = 8;
const RELLENO_BANDEJA: i32 = 10;
const CABECERA_BANDEJA: i32 = 26;
const ALTO_CASILLERO: i32 = 48;
const CABECERA_AMBITO: i32 = 22;
const SANGRIA_AMBITO: i32 = 10;
const ICONO: i32 = 28;
const CELDA: i32 = 16;
const CELDA_ESTANTE: i32 = 40;
const ALTO_CELDA: i32 = 22;
const CABECERA_TAQUILLA: i32 = 22;
const PIE_TAQUILLA: i32 = 20;
const RELLENO_TAQUILLA: i32 = 6;
const ANCHO_MINIMO_TAQUILLA: i32 = 76;
const TAQUILLAS_POR_FILA: usize = 3;
/// Una fila de un formulario, dentro de su casillero.
const ALTO_CAMPO: i32 = 26;
const ICONO_CAMPO: i32 = 20;
/// El pie de un casillero en la escena `molde`: cada renglón y la fila de los bytes y la regla.
const RENGLON_MOLDE: i32 = 16;
const FILA_MOLDE: i32 = 26;
/// Un byte del pie. Todos se dibujan iguales: 4 bytes ocupan cuatro veces más que 1.
const ANCHO_BYTE: i32 = 30;
const MAXIMO_DE_BYTES: u32 = 8;
/// Con menos, una regla no se lee.
const REGLA_MINIMA: i32 = 60;
/// Una pieza de un *array* o de una tupla: su número encima y su valor debajo.
const ALTO_CASILLA: i32 = 48;
const CASILLA_MINIMA: i32 = 52;
const HUECO_CASILLA: i32 = 6;
/// Una ventanilla o un mostrador de salida de un taller: su rótulo encima y el hueco debajo.
const ALTO_PUESTO: i32 = 66;
const PUESTO_MINIMO: i32 = 84;
/// Lo que se aparta del borde la bajada a la cinta, para no pisar los valores de otros casilleros.
const BAJADA_A_LA_CINTA: i32 = 72;
/// Cada rueda de la báscula.
const ANCHO_RUEDA: i32 = 26;
const ALTO_RUEDA: i32 = 40;
/// De un estante con mucho sitio libre solo se dibujan unos cuantos huecos.
const MAXIMO_DE_HUECOS_LIBRES: usize = 8;
/// Lo que ocupa una letra de código a 16 y a 13 píxeles, redondeado hacia arriba.
const LETRA_GRANDE: i32 = 10;
const LETRA: i32 = 8;
/// En las cocheras: el tranvía, la vía principal, y una parada con su letrero debajo de la vía.
const TRANVIA: (i32, i32) = (44, 24);
const ALTO_VIA: i32 = 32;
/// Los rodillos de la cinta, debajo de cada estación.
const ALTO_CINTA: i32 = 22;
const ANCHO_PARADA: i32 = 52;
const ALTO_PARADA: i32 = 62;
/// El sitio del dibujo, a la derecha del texto: el desvío de una aguja y la vuelta de un circuito.
const ANCHO_DESVIO: i32 = 128;
const ALTO_DESVIO: i32 = 60;

/// Todo lo que la piel necesita para dibujar un paso.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Disposicion {
    pub ancho: i32,
    pub alto: i32,
    /// ¿Mostrador y consigna lado a lado (`true`) o uno encima del otro?
    pub lado_a_lado: bool,
    /// En orden de dibujo: zonas, bandejas, ámbitos, casilleros, taquillas, llaves y pases.
    pub nodos: Vec<Nodo>,
    pub conectores: Vec<Conector>,
}

/// Una pieza colocada: su caja y lo que es.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Nodo {
    pub id: Id,
    pub x: i32,
    pub y: i32,
    pub ancho: i32,
    pub alto: i32,
    /// ¿Cambió en este paso? Lleva halo, con cualquier nivel de animación (canon K60).
    pub halo: bool,
    pub marca: Marca,
    pub pieza: Pieza,
}

/// Si la pieza tiene que ver con el error del Escribano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Marca {
    Ninguna,
    /// La ✕: aquí para el Escribano.
    Culpable,
    /// Realce: tiene que ver con las líneas relacionadas del error.
    Relacionada,
    /// La linterna de la inspectora: aquí entró en pánico el programa.
    Alumbrada,
}

/// Qué pieza es, con lo que la piel necesita para dibujarla.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(tag = "clase", rename_all = "snake_case")]
pub enum Pieza {
    Zona {
        titulo: String,
        vacia: bool,
    },
    Bandeja {
        funcion: String,
    },
    /// Un bloque interior: recuadro discontinuo «bloque de la línea 3».
    Ambito {
        linea: u16,
    },
    Casillero {
        nombre: String,
        tipo: String,
        mutable: bool,
        estado: EstadoCasillero,
        tapado: bool,
        /// El valor si vive en la bandeja (`5`, `Some(3)`), o `None` si es una llave, un pase o un
        /// formulario con sus filas.
        valor: Option<String>,
        /// Un formulario, una tupla, un selector...
        compuesto: Option<ClaseCompuesto>,
        /// Cuánto ocupa y hasta dónde llega: solo en la escena `molde`.
        molde: Option<PieDeMolde>,
        /// En la escena `rampas`, a qué posición apunta un valor de un `enum`, desde 0, y cuántas tiene.
        posicion: Option<(usize, usize)>,
    },
    /// Una pieza de un *array* (`[0]`) o de una tupla (`.0`), en la escena `molde`.
    Casilla {
        etiqueta: String,
        /// En una tupla, cada una tiene el suyo.
        tipo: Option<String>,
        /// `None`: es la posición que no existe.
        valor: Option<String>,
    },
    /// Una fila de un formulario.
    Campo {
        nombre: String,
        valor: Option<String>,
        movido: bool,
        /// Un formulario dentro de otro se mete hacia dentro.
        sangria: u16,
    },
    Taquilla {
        /// 0: la de una hipótesis, que no llega a existir.
        numero: u16,
        estado: EstadoTaquilla,
        unidad: Unidad,
        ocupado: usize,
        /// `None`: «capacidad: suficiente».
        capacidad: Option<usize>,
        celdas: Vec<Celda>,
        /// Los huecos libres que no caben en el dibujo.
        ocultos: usize,
    },
    Llave {
        /// El número de la taquilla que abre, para la descripción.
        taquilla: u16,
    },
    Pase {
        tipo: TipoPase,
        vivo: bool,
        temporal: bool,
        motivo: Option<String>,
        hilo: Option<String>,
    },
    /// El trozo de una taquilla que deja ver un pase: `&palabra[0..3]`.
    Ventanilla {
        tipo: TipoPase,
    },
    /// Un literal de texto.
    Rotulo {
        texto: String,
        /// En la escena `molde`, sus letras: es un tramo de cinta.
        celdas: Vec<Celda>,
    },
    /// La báscula del número con el que se hacen cuentas.
    Bascula {
        variable: String,
        tipo: String,
        /// Lo que marca cada rueda.
        ruedas: Vec<String>,
        /// Qué pasa con la cuenta, si la hay en este paso.
        como: Option<ComoAcaba>,
        /// La cuenta y lo que hace con ella la báscula.
        renglones: Vec<String>,
    },
    /// Una ventanilla de un taller o, si no es de entrada, su mostrador de salida.
    Puesto {
        entrada: bool,
        /// `botin: u32`, `-> u32`.
        rotulo: String,
        /// Lo que pasa por él en este paso. `()` es la caja vacía.
        valor: Option<String>,
        copia: bool,
    },
    /// El selector de un `enum` o, si viene con Rust, el apartado de correos (`Option`) o el telegrama (`Result`).
    Selector {
        /// `enum Ficha`, `Option<u32>`.
        titulo: String,
        apartado: bool,
        /// Cada posición, con lo que lleva dentro: `Roja(u32)`.
        posiciones: Vec<Celda>,
        /// La posición a la que apunta la aguja, desde 0.
        actual: Option<usize>,
        /// El valor al que apunta: `Ficha::Roja(7)`.
        valor: Option<String>,
    },
    /// Por donde entra la ficha: `match orden`.
    Boca {
        rotulo: String,
        valor: Option<String>,
    },
    /// Una rampa de la mesa. El texto ya viene partido en renglones.
    Rampa {
        estado: EstadoTarjeta,
        titulo: Vec<String>,
        detalle: Vec<String>,
        /// Lleva una condición `if`.
        portero: bool,
        /// `_`, `else` o un nombre suelto: recoge lo que quede.
        resto: bool,
        /// La ficha ha llegado hasta ella por el tubo.
        recorrida: bool,
        /// El tubo acaba aquí.
        ultima: bool,
    },
    /// El final del tubo de un `if let` sin `else`.
    Salida {
        /// La ficha no ha encajado y sigue por aquí.
        de_largo: bool,
    },
    /// El valor que cae por las rampas.
    Ficha {
        valor: String,
    },
    /// Un despacho del organigrama o un módulo, con sus despachos dentro. El nombre va en la primera fila.
    Despacho {
        despacho: ClaseDespacho,
        nombre: String,
        /// Debajo del nombre: el archivo de un módulo que tiene el suyo, o adónde lleva una tarjeta de visita.
        nota: Option<String>,
        publico: bool,
        estado: EstadoTarjeta,
    },
    /// Una insignia, quien la lleva, una oferta de trabajo o la copia de un molde, con su lista de habilidades.
    Gremio {
        gremio: ClaseTarjeta,
        titulo: String,
        /// Debajo: «solo con la insignia PartialOrd».
        nota: String,
        lista: Vec<Habilidad>,
        estado: EstadoTarjeta,
    },
    /// Una firma, con el hilo de cada pase y los tres sellos del Escribano (vacío: no hacen falta).
    Firma {
        titulo: String,
        cabos: Vec<Cabo>,
        salida: Option<Cabo>,
        sellos: Vec<Sello>,
        estado: EstadoTarjeta,
    },
    /// Por dónde se ha ido para pedir algo, de puerta en puerta.
    Camino {
        puntos: Vec<Punto>,
        /// No se llega: la última puerta está cerrada, o no hay ninguna.
        cortado: bool,
    },
    /// Una pieza de un tablero, un aviso o la linterna. El texto ya viene partido en renglones.
    Tarjeta {
        tarjeta: ClaseTarjeta,
        estado: EstadoTarjeta,
        titulo: Vec<String>,
        detalle: Vec<String>,
    },
}

/// Cuánto ocupa un casillero y qué números caben en él. Las coordenadas son las del casillero.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct PieDeMolde {
    pub y: i32,
    /// `1 byte · 0..=255`, en uno o dos renglones.
    pub renglones: Vec<String>,
    /// Cada byte, con sus 8 compartimentos. Vacío si no caben en el dibujo.
    pub bytes: Vec<Celda>,
    /// Lo que hay en cada compartimento, en los enteros de 1 byte: `11111010`.
    pub bits: Option<String>,
    /// La regla del tipo, con la aguja donde cae el valor.
    pub regla: Option<Regla>,
}

/// Los números que caben en un tipo, puestos en fila: el menor a la izquierda y el mayor a la
/// derecha.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Regla {
    pub x: i32,
    pub ancho: i32,
    /// Desde el principio de la regla. `None`: todavía no hay valor.
    pub aguja: Option<i32>,
}

/// En qué se mide lo que hay en una taquilla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Unidad {
    Bytes,
    Huecos,
    Perchas,
}

/// Una casilla de una taquilla, con coordenadas relativas a la taquilla.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Celda {
    pub x: i32,
    pub y: i32,
    pub ancho: i32,
    pub texto: String,
}

/// Una curva desde una llave o un pase hasta lo que abre o mira.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Conector {
    pub id: Id,
    pub clase: ClaseConector,
    /// Curva de Bézier cúbica: `M desde C control1 control2 hasta`.
    pub desde: Punto,
    pub control1: Punto,
    pub control2: Punto,
    pub hasta: Punto,
}

/// Qué une una curva. Cada clase se pinta a su manera.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum ClaseConector {
    Llave,
    Visita,
    Obra,
    /// De un `&'static str` a su rótulo.
    Rotulo,
    /// Una fotocopia que entra en un taller, o el resultado que sale.
    Viaje,
}

/// En unidades SVG. En un [`Conector`] cuenta desde la esquina de la lámina; en un camino, desde la
/// de su pieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Punto {
    pub x: i32,
    pub y: i32,
}

/// Un rectángulo de trabajo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Caja {
    x: i32,
    y: i32,
    ancho: i32,
    alto: i32,
}

impl Caja {
    fn de(n: &Nodo) -> Caja {
        Caja {
            x: n.x,
            y: n.y,
            ancho: n.ancho,
            alto: n.alto,
        }
    }

    fn contiene(self, otra: Caja) -> bool {
        let (derecha, abajo) = (otra.x + otra.ancho, otra.y + otra.alto);
        self.x <= otra.x
            && self.y <= otra.y
            && derecha <= self.x + self.ancho
            && abajo <= self.y + self.alto
    }

    /// Un icono cuadrado pegado al borde derecho y centrado en un renglón de `alto` unidades.
    fn icono(self, lado: i32, margen: i32, alto: i32) -> Caja {
        Caja {
            x: self.x + self.ancho - lado - margen,
            y: self.y + (alto - lado) / 2,
            ancho: lado,
            alto: lado,
        }
    }
}

/// Lo que ocupa cada zona. Al preparar una lámina entera se reserva el alto mayor de todos los
/// pasos: así nada salta de sitio al girar la manivela.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Reserva {
    /// Las escenas `molde` y `taller`: las zonas, una encima de otra a cualquier ancho.
    pub en_columna: bool,
    /// `true`: ningún paso tiene taquillas. En columna, entonces no hay consigna.
    pub sin_consigna: bool,
    /// `true`: ningún paso tiene memoria que enseñar (una lámina que es solo un tablero).
    pub sin_memoria: bool,
    pub alto_franja: i32,
    pub alto_tablero: i32,
    pub alto_mostrador: i32,
    pub alto_consigna: i32,
    pub alto_bascula: i32,
}

impl Reserva {
    /// La que vale para los dos.
    pub fn juntar(self, otra: Reserva) -> Reserva {
        Reserva {
            en_columna: self.en_columna || otra.en_columna,
            sin_consigna: self.sin_consigna && otra.sin_consigna,
            sin_memoria: self.sin_memoria && otra.sin_memoria,
            alto_franja: self.alto_franja.max(otra.alto_franja),
            alto_tablero: self.alto_tablero.max(otra.alto_tablero),
            alto_mostrador: self.alto_mostrador.max(otra.alto_mostrador),
            alto_consigna: self.alto_consigna.max(otra.alto_consigna),
            alto_bascula: self.alto_bascula.max(otra.alto_bascula),
        }
    }
}

/// Calcula dónde va cada pieza de `escena` en una lámina de `ancho` unidades.
///
/// ```
/// # #[cfg(feature = "toml")] {
/// # let texto = include_str!("../../../contenido/distritos/05-el-puerto/guiones/G05-mover-string.toml");
/// use memoria::{disponer, leer_toml, resolver};
///
/// let guion = leer_toml(texto).unwrap();
/// let pasos = resolver(&guion).unwrap().pasos;
/// let ancha = disponer(&pasos[0].escena, 480);
/// assert!(ancha.lado_a_lado); // la consigna, a la derecha del mostrador
///
/// let movil = disponer(&pasos[0].escena, 320);
/// assert!(!movil.lado_a_lado && movil.alto > ancha.alto); // y aquí, debajo
/// assert_eq!(ancha, disponer(&pasos[0].escena, 480)); // siempre las mismas coordenadas
/// # }
/// ```
pub fn disponer(escena: &Escena, ancho: i32) -> Disposicion {
    disponer_con(escena, ancho, Reserva::default()).0
}

/// Como [`disponer`], con el sitio reservado para cada zona. Devuelve también el que usa esta escena.
pub fn disponer_con(escena: &Escena, ancho: i32, reserva: Reserva) -> (Disposicion, Reserva) {
    let ancho = ancho.max(240);
    let lado_a_lado = ancho >= ANCHO_MINIMO_LADO_A_LADO && !reserva.en_columna;
    let util = ancho - 2 * MARGEN;
    let mut usa = Reserva {
        en_columna: reserva.en_columna,
        sin_consigna: escena.taquillas.is_empty() && escena.supuesta.is_none(),
        sin_memoria: escena.bandejas.is_empty() && escena.taquillas.is_empty(),
        ..Reserva::default()
    };
    let mut plano = Plano {
        escena,
        molde: escena.molde,
        lado_a_lado,
        nodos: Vec::new(),
        enchufes: Vec::new(),
        conectores: Vec::new(),
    };
    let entera = |y| Caja {
        x: MARGEN,
        y,
        ancho: util,
        alto: 0,
    };

    // 1. Encima de todo, los avisos del paso y el tablero.
    let mut y = MARGEN;
    usa.alto_franja = plano.colocar_avisos(entera(y));
    let franja = usa.alto_franja.max(reserva.alto_franja);
    if franja > 0 {
        y += franja + HUECO;
    }
    let vias = escena
        .tablero
        .as_ref()
        .is_some_and(|t| t.clase == ClaseTablero::Vias);
    if let Some(tablero) = &escena.tablero {
        let (zona, reservado) = (entera(y), reserva.alto_tablero);
        usa.alto_tablero = match tablero.clase {
            ClaseTablero::Vias => plano.colocar_vias(tablero, zona, reservado),
            ClaseTablero::Rampas => plano.colocar_rampas(tablero, zona, reservado),
            ClaseTablero::Organigrama => plano.colocar_organigrama(tablero, zona, reservado),
            ClaseTablero::Insignias => plano.colocar_gremio(tablero, zona, reservado),
            ClaseTablero::Sellos => plano.colocar_sellos(tablero, zona, reservado),
            _ => plano.colocar_tablero(tablero, zona, reservado),
        };
        y += usa.alto_tablero.max(reserva.alto_tablero) + HUECO;
    }
    if escena.con_talleres {
        usa.alto_tablero = plano.colocar_talleres(entera(y));
        // Una lámina con un bloque y sin funciones no tiene ninguno.
        let alto = usa.alto_tablero.max(reserva.alto_tablero);
        if alto > 0 {
            y += alto + HUECO;
        }
    }

    // 2. La memoria, salvo que la lámina sea solo el tablero o los talleres. La de las cocheras va en su
    //    tabla de traza, no en el dibujo.
    let mut fondo = y - HUECO;
    let algo_encima = escena.tablero.is_some() || escena.con_talleres;
    if !vias && !(reserva.sin_memoria && usa.sin_memoria && algo_encima) {
        fondo = plano.colocar_memoria(y, util, reserva, &mut usa);
    }
    if let Some(bascula) = &escena.bascula {
        let zona = Caja {
            alto: reserva.alto_bascula,
            ..entera(fondo + HUECO)
        };
        usa.alto_bascula = plano.colocar_bascula(bascula, zona);
    }
    let bascula = usa.alto_bascula.max(reserva.alto_bascula);
    if bascula > 0 {
        fondo += HUECO + bascula;
    }

    // 3. Los rótulos, debajo.
    if !vias && !escena.rotulos.is_empty() {
        fondo = plano.colocar_rotulos(entera(fondo + 2 * HUECO));
    }

    // 4. Llaves y pases, encima de lo demás, y sus conectores.
    plano.colocar_iconos();
    plano.marcar();
    let disposicion = Disposicion {
        ancho,
        alto: fondo + MARGEN,
        lado_a_lado,
        nodos: plano.nodos,
        conectores: plano.conectores,
    };
    (disposicion, usa)
}

fn nodo(id: &str, caja: Caja, pieza: Pieza) -> Nodo {
    Nodo {
        id: id.into(),
        x: caja.x,
        y: caja.y,
        ancho: caja.ancho,
        alto: caja.alto,
        halo: false,
        marca: Marca::Ninguna,
        pieza,
    }
}

/// Una llave, un pase o un `&'static str`, y la caja en la que va su icono.
struct Enchufe {
    /// El casillero o el campo que lo guarda. Vacío dentro de una taquilla: ahí no hay rótulos.
    dueno: Id,
    contenido: Contenido,
    icono: Caja,
}

/// La disposición mientras se hace.
struct Plano<'a> {
    escena: &'a Escena,
    molde: bool,
    lado_a_lado: bool,
    nodos: Vec<Nodo>,
    enchufes: Vec<Enchufe>,
    conectores: Vec<Conector>,
}

impl Plano<'_> {
    // -----------------------------------------------------------------------------------------
    // Avisos y tablero
    // -----------------------------------------------------------------------------------------

    /// La franja de arriba. Devuelve su alto, 0 si no hay nada que avisar.
    fn colocar_avisos(&mut self, zona: Caja) -> i32 {
        let mut alto = 0;
        if let Some(aviso) = &self.escena.aviso {
            let mut clase = ClaseTarjeta::Aviso;
            let (titulo, estado) = match aviso {
                Aviso::Decision {
                    condicion,
                    resultado,
                } => {
                    let (respuesta, estado) = if *resultado {
                        ("sí", EstadoTarjeta::Bien)
                    } else {
                        ("no", EstadoTarjeta::Mal)
                    };
                    (format!("¿{condicion}? {respuesta}"), estado)
                }
                Aviso::Vuelta { numero } => (format!("vuelta {numero}"), EstadoTarjeta::Activa),
                Aviso::Tubo { texto } => {
                    clase = ClaseTarjeta::Tubo;
                    if texto.is_empty() {
                        let cortado = "este tubo no lleva a ninguna parte";
                        (cortado.into(), EstadoTarjeta::Falta)
                    } else {
                        let titulo = format!("vuelve por el tubo: {texto}");
                        (titulo, EstadoTarjeta::Activa)
                    }
                }
            };
            let caja = Caja {
                y: zona.y + alto,
                ..zona
            };
            alto += self.tarjeta("aviso", caja, clase, estado, &titulo, "") + HUECO;
        }
        if let Some(linterna) = &self.escena.linterna {
            let caja = Caja {
                y: zona.y + alto,
                ..zona
            };
            let titulo = format!("Pánico en la línea {}", linterna.linea);
            let clase = ClaseTarjeta::Linterna;
            let estado = EstadoTarjeta::Mal;
            alto += self.tarjeta("linterna", caja, clase, estado, &titulo, &linterna.mensaje);
            alto += HUECO;
        }
        (alto - HUECO).max(0)
    }

    /// Una tarjeta tan alta como pida su texto. Devuelve el alto.
    fn tarjeta(
        &mut self,
        id: &str,
        caja: Caja,
        clase: ClaseTarjeta,
        estado: EstadoTarjeta,
        titulo: &str,
        detalle: &str,
    ) -> i32 {
        // Un ensayo lleva su luz a la izquierda, y lo que dice conserva sus líneas.
        let luz = if clase == ClaseTarjeta::Ensayo { 24 } else { 0 };
        // Las letras de la cinta se juntan un poco: sus columnas son estrechas. Y lo que no cabe entero se parte como en el
        // código: `botines` y, debajo, `.into_iter()`; `filter` y, debajo, `(b >= 50)`.
        let (por, caben) = match clase {
            ClaseTarjeta::Extremo => (".", (caja.ancho - 8) / 7),
            ClaseTarjeta::Estacion => ("(", (caja.ancho - 8) / 7),
            _ => ("", (caja.ancho - 16 - luz) / LETRA),
        };
        let largo = !por.is_empty() && titulo.chars().count() as i32 > caben;
        let partido = match largo.then(|| titulo.partido_al_final(por)).flatten() {
            Some((de, resto)) => format!("{de}\n{por}{resto}"),
            None => titulo.into(),
        };
        let titulo = partido.lines().flat_map(|l| envolver(l, caben));
        let titulo: Vec<String> = titulo.collect();
        let detalle = detalle.lines();
        let detalle = detalle.flat_map(|l| envolver(l, (caja.ancho - 16 - luz) / 7));
        let detalle: Vec<String> = detalle.collect();
        let alto = 12 + 18 * titulo.len() as i32 + 15 * detalle.len() as i32;
        self.nodos.push(nodo(
            id,
            Caja { alto, ..caja },
            Pieza::Tarjeta {
                tarjeta: clase,
                estado,
                titulo,
                detalle,
            },
        ));
        alto
    }

    /// Pone los rodillos debajo de las estaciones de un renglón, a la misma altura en todas. Devuelve su alto.
    fn rodillos(&mut self, primera: usize, alto: i32) -> i32 {
        for n in &mut self.nodos[primera..] {
            n.alto = alto + ALTO_CINTA;
        }
        alto + ALTO_CINTA
    }

    /// Las tarjetas, fila a fila. Todas las de una columna quedan alineadas: así, en la cinta, cada
    /// pieza va debajo de su estación. Devuelve el alto de la zona.
    fn colocar_tablero(&mut self, tablero: &Tablero, zona: Caja, reservado: i32) -> i32 {
        let titulo = match tablero.clase {
            ClaseTablero::Rampas => "Rampas (match)",
            ClaseTablero::Cinta => "Cinta (iterador)",
            ClaseTablero::Organigrama => "Organigrama",
            ClaseTablero::Ensayos => "Ensayos (pruebas)",
            ClaseTablero::Maquina => "La máquina del Escribano",
            // Estas tienen su propia disposición: no llegan aquí.
            ClaseTablero::Vias | ClaseTablero::Insignias | ClaseTablero::Sellos => "",
        };
        let sitio = self.nodos.len();
        let filas = tablero
            .tarjetas
            .iter()
            .map(|t| t.fila + 1)
            .max()
            .unwrap_or(0);
        let en_fila = |fila| tablero.tarjetas.iter().filter(move |t| t.fila == fila);
        let columnas = (0..filas)
            .map(|f| en_fila(f).count())
            .max()
            .unwrap_or(1)
            .max(1) as i32;
        let dentro = zona.ancho - 2 * RELLENO_BANDEJA;
        // Con muchas columnas, las que no caben siguen en el renglón de abajo.
        let es_cinta = tablero.clase == ClaseTablero::Cinta;
        let minimo = if es_cinta { 70 } else { 90 };
        let caben = ((dentro + HUECO) / (minimo + HUECO)).max(1);
        let columnas = columnas.min(caben);
        let ancho = (dentro - (columnas - 1) * HUECO) / columnas;
        let mut y = zona.y + TITULO_ZONA;
        for fila in 0..filas {
            let cuantas = en_fila(fila).count() as i32;
            let mut alto_renglon = 0;
            let mut primera = self.nodos.len();
            for (n, t) in en_fila(fila).enumerate() {
                let mut columna = n as i32 % columnas;
                if n > 0 && columna == 0 {
                    if es_cinta && fila == 0 {
                        alto_renglon = self.rodillos(primera, alto_renglon);
                        primera = self.nodos.len();
                    }
                    y += alto_renglon + HUECO;
                    alto_renglon = 0;
                }
                // Quien recoge, al final de la cinta, y lo que ha recogido, debajo.
                if es_cinta && n as i32 + i32::from(fila) > 0 && t.clase == ClaseTarjeta::Extremo {
                    columna = columnas - 1;
                }
                let sangria = i32::from(t.sangria) * 2 * SANGRIA_AMBITO;
                // Una tarjeta sola ocupa la fila entera; la última de una fila de rampas, no.
                let ancho = if cuantas == 1 && columnas <= 2 && !es_cinta {
                    dentro
                } else {
                    ancho
                };
                let caja = Caja {
                    x: zona.x + RELLENO_BANDEJA + columna * (ancho + HUECO) + sangria,
                    y,
                    ancho: (ancho - sangria).max(minimo),
                    alto: 0,
                };
                let alto = self.tarjeta(&t.id, caja, t.clase, t.estado, &t.titulo, &t.detalle);
                alto_renglon = alto_renglon.max(alto);
            }
            if es_cinta && fila == 0 {
                alto_renglon = self.rodillos(primera, alto_renglon);
            }
            y += alto_renglon + HUECO;
        }
        let alto = (y - zona.y)
            .max(TITULO_ZONA + ALTO_CASILLERO / 2)
            .max(reservado);
        self.nodos.insert(
            sitio,
            nodo(
                "zona-tablero",
                Caja { alto, ..zona },
                Pieza::Zona {
                    titulo: titulo.into(),
                    vacia: tablero.tarjetas.is_empty(),
                },
            ),
        );
        alto
    }

    /// Las cocheras: la vía principal y, debajo, un renglón por cada bucle, con sus paradas en otro, y
    /// por cada aguja. El tranvía, encima de todo, donde esté el programa.
    fn colocar_vias(&mut self, tablero: &Tablero, zona: Caja, reservado: i32) -> i32 {
        let izquierda = zona.x + RELLENO_BANDEJA;
        let derecha = zona.x + zona.ancho - RELLENO_BANDEJA;
        let vacia = Pieza::Zona {
            titulo: "Cocheras (if y bucles)".into(),
            vacia: false,
        };
        let sitio = self.nodos.len();
        self.nodos.push(nodo("zona-tablero", zona, vacia));

        let via = Caja {
            x: izquierda,
            y: zona.y + TITULO_ZONA,
            ancho: derecha - izquierda,
            alto: ALTO_VIA,
        };
        let sin_texto = |clase| Pieza::Tarjeta {
            tarjeta: clase,
            estado: EstadoTarjeta::Quieta,
            titulo: Vec::new(),
            detalle: Vec::new(),
        };
        self.nodos
            .push(nodo("via", via, sin_texto(ClaseTarjeta::Via)));

        let filas = tablero.tarjetas.iter().map(|t| t.fila + 1).max();
        let mut y = via.y + ALTO_VIA + HUECO;
        for fila in 0..filas.unwrap_or(0) {
            let mut x = izquierda;
            let mut alto_renglon = 0;
            for t in tablero.tarjetas.iter().filter(|t| t.fila == fila) {
                let margen = izquierda + i32::from(t.sangria) * 2 * SANGRIA_AMBITO;
                x = x.max(margen);
                let largo = t.titulo.chars().count() as i32 * LETRA + 16;
                if matches!(t.clase, ClaseTarjeta::Parada | ClaseTarjeta::Anden) {
                    // Una detrás de otra, pegadas: la vía no se corta. Las que no caben, debajo.
                    let minimo = if t.clase == ClaseTarjeta::Parada {
                        ANCHO_PARADA
                    } else {
                        2 * ANCHO_PARADA
                    };
                    let ancho = largo.max(minimo).min(derecha - margen);
                    if x > margen && x + ancho > derecha {
                        x = margen;
                        y += ALTO_PARADA + HUECO;
                    }
                    let caja = Caja {
                        x,
                        y,
                        ancho,
                        alto: ALTO_PARADA,
                    };
                    self.tarjeta(&t.id, caja, t.clase, t.estado, &t.titulo, &t.detalle);
                    alto_renglon = ALTO_PARADA;
                    x += ancho;
                    if let Some(n) = self.nodos.last_mut() {
                        n.alto = ALTO_PARADA;
                    }
                } else {
                    let caja = Caja {
                        x,
                        y,
                        ancho: derecha - x - ANCHO_DESVIO,
                        alto: 0,
                    };
                    let alto = self.tarjeta(&t.id, caja, t.clase, t.estado, &t.titulo, &t.detalle);
                    alto_renglon = alto.max(ALTO_DESVIO);
                    // El texto deja a su derecha el sitio del dibujo.
                    if let Some(n) = self.nodos.last_mut() {
                        n.alto = alto_renglon;
                        n.ancho += ANCHO_DESVIO;
                    }
                }
            }
            y += alto_renglon.max(ALTO_PARADA) + HUECO;
        }
        let alto = (y - zona.y).max(reservado);
        self.nodos[sitio].alto = alto;

        // El tranvía: encima de su parada, en la rama que toque de la aguja o en la vía principal.
        let (ancho, alto_tranvia) = TRANVIA;
        let donde = self.escena.definiciones.tranvia.as_ref();
        let donde = donde.and_then(|id| self.nodos.iter().find(|n| n.id == *id));
        let (x, y) = match donde {
            Some(n) => match n.pieza {
                Pieza::Tarjeta {
                    tarjeta: ClaseTarjeta::Parada,
                    ..
                } => (n.x + (n.ancho - ancho) / 2, n.y),
                Pieza::Tarjeta {
                    tarjeta: ClaseTarjeta::Aguja,
                    estado,
                    ..
                } => {
                    let x = n.x + n.ancho - ancho - 6;
                    match estado {
                        EstadoTarjeta::Bien => (x, n.y + 4),
                        EstadoTarjeta::Mal => (x, n.y + n.alto - alto_tranvia - 4),
                        // Con el semáforo en gris no pasa.
                        _ => (
                            n.x + n.ancho - ANCHO_DESVIO,
                            n.y + (n.alto - alto_tranvia) / 2,
                        ),
                    }
                }
                _ => (n.x + n.ancho - ancho - 6, n.y + (n.alto - alto_tranvia) / 2),
            },
            None if tablero.tarjetas.is_empty() => (via.x + 6, via.y),
            None => (derecha - ancho - 6, via.y),
        };
        let caja = Caja {
            x,
            y,
            ancho,
            alto: alto_tranvia,
        };
        self.nodos
            .push(nodo("tranvia", caja, sin_texto(ClaseTarjeta::Tranvia)));
        alto
    }

    /// Cada función: sus ventanillas y, pegado a la derecha, su mostrador de salida. Lo que no cabe en
    /// un renglón sigue en el de abajo. Devuelve lo que ocupan todas.
    fn colocar_talleres(&mut self, zona: Caja) -> i32 {
        let escena = self.escena;
        let izquierda = zona.x + RELLENO_BANDEJA;
        let derecha = zona.x + zona.ancho - RELLENO_BANDEJA;
        let mut y = zona.y;
        for t in &escena.talleres {
            let sitio = self.nodos.len();
            let (mut x, mut renglon) = (izquierda, y + TITULO_ZONA);
            for n in 0..=t.ventanillas.len() {
                let ventanilla = t.ventanillas.get(n);
                let rotulo = match ventanilla {
                    Some(rotulo) => rotulo.clone(),
                    None if t.retorno.is_empty() => "sin ->".into(),
                    None => format!("-> {}", t.retorno),
                };
                let rotulo = recortar(&rotulo, (derecha - izquierda - 20) / LETRA);
                let ancho = (rotulo.chars().count() as i32 * LETRA + 20).max(PUESTO_MINIMO);
                if x > izquierda && x + ancho > derecha {
                    x = izquierda;
                    renglon += ALTO_PUESTO + HUECO;
                }
                let entra = t.entra.get(n).filter(|_| ventanilla.is_some());
                let sale = t.sale.as_ref().filter(|_| ventanilla.is_none());
                let caja = Caja {
                    x: if ventanilla.is_some() {
                        x
                    } else {
                        derecha - ancho
                    },
                    y: renglon,
                    ancho,
                    alto: ALTO_PUESTO,
                };
                let pieza = Pieza::Puesto {
                    entrada: ventanilla.is_some(),
                    rotulo,
                    valor: match entra {
                        Some(entra) => Some(entra.0.clone()),
                        None => sale.map(|c| escena.escrito(c)),
                    },
                    copia: entra.is_some_and(|e| e.1),
                };
                self.nodos.push(nodo(&t.puesto(n), caja, pieza));
                x += ancho + HUECO;
            }
            let alto = renglon + ALTO_PUESTO + RELLENO_BANDEJA - y;
            let pieza = Pieza::Zona {
                titulo: format!("Taller de {}", t.nombre),
                vacia: false,
            };
            self.nodos
                .insert(sitio, nodo(&t.id, Caja { y, alto, ..zona }, pieza));
            y += alto + HUECO;
        }
        (y - HUECO - zona.y).max(0)
    }

    // -----------------------------------------------------------------------------------------
    // Mostrador y consigna
    // -----------------------------------------------------------------------------------------

    /// Las dos zonas de la memoria. Devuelve la `y` donde acaban.
    fn colocar_memoria(&mut self, y: i32, util: i32, reserva: Reserva, usa: &mut Reserva) -> i32 {
        let (ancho_mostrador, x_consigna, ancho_consigna) = if self.lado_a_lado {
            let m = util * 46 / 100;
            let c = util * 46 / 100;
            (m, MARGEN + util - c, c)
        } else {
            (util, MARGEN, util)
        };
        // Las zonas se meten al principio cuando se sabe su alto.
        let sitio = self.nodos.len();
        let mostrador = Caja {
            x: MARGEN,
            y,
            ancho: ancho_mostrador,
            alto: 0,
        };
        usa.alto_mostrador = self.colocar_mostrador(mostrador) - y;
        let fondo_mostrador = y + usa.alto_mostrador.max(reserva.alto_mostrador);
        let zona_mostrador = |alto| {
            nodo(
                "zona-mostrador",
                Caja { alto, ..mostrador },
                Pieza::Zona {
                    titulo: "Mostrador (pila)".into(),
                    vacia: self.escena.bandejas.is_empty(),
                },
            )
        };
        if reserva.en_columna && reserva.sin_consigna && usa.sin_consigna {
            let zona = zona_mostrador(fondo_mostrador - y);
            self.nodos.insert(sitio, zona);
            return fondo_mostrador;
        }
        // La consigna, a la derecha o debajo.
        let consigna = Caja {
            x: x_consigna,
            y: if self.lado_a_lado {
                y
            } else {
                fondo_mostrador + 2 * HUECO
            },
            ancho: ancho_consigna,
            alto: 0,
        };
        usa.alto_consigna = self.colocar_consigna(consigna) - consigna.y;
        let fondo_consigna = consigna.y + usa.alto_consigna.max(reserva.alto_consigna);
        let fondo = fondo_mostrador.max(fondo_consigna);
        // Lado a lado, las dos igual de altas. Una encima de otra, la consigna crece hacia abajo.
        let (alto_mostrador, alto_consigna) = if self.lado_a_lado {
            (fondo - y, fondo - y)
        } else {
            (fondo_mostrador - y, usa.alto_consigna)
        };
        let zonas = [
            zona_mostrador(alto_mostrador),
            nodo(
                "zona-consigna",
                Caja {
                    alto: alto_consigna,
                    ..consigna
                },
                Pieza::Zona {
                    titulo: "Consigna (montículo)".into(),
                    vacia: self.escena.taquillas.is_empty(),
                },
            ),
        ];
        self.nodos.splice(sitio..sitio, zonas);
        fondo
    }

    /// Coloca bandejas, ámbitos y casilleros. Devuelve la `y` donde acaba el mostrador.
    fn colocar_mostrador(&mut self, zona: Caja) -> i32 {
        let escena = self.escena;
        let mut y = zona.y + TITULO_ZONA;
        // La bandeja de la función actual (la última) va arriba.
        for bandeja in escena.bandejas.iter().rev() {
            let y_bandeja = y;
            let indice_bandeja = self.nodos.len();
            self.nodos.push(nodo(
                &bandeja.id,
                Caja {
                    alto: 0,
                    y: y_bandeja,
                    ..zona
                },
                Pieza::Bandeja {
                    funcion: bandeja.funcion.clone(),
                },
            ));
            let mut x = zona.x + RELLENO_BANDEJA;
            let mut ancho = zona.ancho - 2 * RELLENO_BANDEJA;
            y += CABECERA_BANDEJA;
            // Cada ámbito interior va dentro del anterior: se apuntan para cerrarlos al final.
            let mut abiertos: Vec<usize> = Vec::new();
            for (i, ambito) in bandeja.ambitos.iter().enumerate() {
                if i > 0 {
                    abiertos.push(self.nodos.len());
                    self.nodos.push(nodo(
                        &ambito.id,
                        Caja {
                            x,
                            y,
                            ancho,
                            alto: 0,
                        },
                        Pieza::Ambito {
                            linea: ambito.linea_apertura,
                        },
                    ));
                    y += CABECERA_AMBITO;
                    x += SANGRIA_AMBITO;
                    ancho -= 2 * SANGRIA_AMBITO;
                }
                for c in &ambito.casilleros {
                    y += self.colocar_casillero(
                        c,
                        Caja {
                            x,
                            y,
                            ancho,
                            alto: 0,
                        },
                    ) + HUECO;
                }
            }
            for indice in abiertos.into_iter().rev() {
                y += RELLENO_BANDEJA / 2;
                self.nodos[indice].alto = y - self.nodos[indice].y;
                y += HUECO / 2;
            }
            y = y.max(y_bandeja + CABECERA_BANDEJA + ALTO_CASILLERO / 2);
            y += RELLENO_BANDEJA - HUECO / 2;
            self.nodos[indice_bandeja].alto = y - y_bandeja;
            y += HUECO;
        }
        // Un mostrador vacío conserva algo de alto, para que el título no quede solo.
        y.max(zona.y + TITULO_ZONA + ALTO_CASILLERO)
    }

    /// Un casillero, con una fila por campo si guarda un formulario. Devuelve su alto.
    fn colocar_casillero(&mut self, c: &Casillero, caja: Caja) -> i32 {
        let sitio = self.nodos.len();
        let mut alto = ALTO_CASILLERO;
        let compuesto = match &c.contenido {
            Contenido::Compuesto { clase, .. } => Some(*clase),
            _ => None,
        };
        let posicion = match (&c.contenido, &self.escena.tablero) {
            (
                Contenido::Compuesto {
                    clase: ClaseCompuesto::Telegrama,
                    titulo,
                    ..
                },
                _,
            ) => Some((usize::from(titulo == "Err"), 2)),
            (Contenido::Compuesto { clase, titulo, .. }, Some(tablero))
                if tablero.clase == ClaseTablero::Rampas =>
            {
                match clase {
                    ClaseCompuesto::Apartado => Some((usize::from(titulo == "None"), 2)),
                    ClaseCompuesto::Selector => {
                        let selectores = &self.escena.definiciones.selectores;
                        rampas::posicion(selectores, tipos::mirado(&c.tipo), titulo)
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        // El valor va a la derecha del nombre: tiene lo que quede de ancho. El dial ocupa tres letras.
        let sobra = caja.ancho / LETRA_GRANDE
            - c.nombre.chars().count() as i32
            - if posicion.is_some() { 6 } else { 3 };
        let mut valor = self.en_un_renglon(&c.contenido, sobra);
        let en_fila = Caja {
            y: caja.y + alto,
            ..caja
        };
        if let Some(de_las_casillas) = self.colocar_casillas(c, en_fila) {
            alto += de_las_casillas;
            valor = None;
        } else if let (None, Contenido::Compuesto { titulo, campos, .. }) = (&valor, &c.contenido) {
            let zona = Caja {
                y: caja.y + alto,
                ..caja
            };
            alto += self.colocar_campos(campos, zona, 0) + 6;
            valor = (!titulo.is_empty()).then(|| recortar(titulo, sobra));
        } else if valor.is_none() {
            self.enchufar(&c.id, &c.contenido, caja.icono(ICONO, 8, ALTO_CASILLERO));
        }
        let molde = self.escena.molde_de(c).map(|molde| {
            let (pie, mide) = pie_de_molde(molde, alto, caja.ancho);
            alto += mide;
            pie
        });
        let pieza = Pieza::Casillero {
            nombre: c.nombre.clone(),
            tipo: c.tipo.clone(),
            mutable: c.mutable,
            estado: c.estado,
            tapado: c.tapado,
            valor,
            compuesto,
            molde,
            posicion,
        };
        self.nodos
            .insert(sitio, nodo(&c.id, Caja { alto, ..caja }, pieza));
        alto
    }

    /// Un *array* o una tupla de valores sueltos, en la escena `molde`: una casilla por pieza y, si se
    /// ha pedido una posición que no existe, su hueco. Devuelve lo que ocupan, o `None` si no es eso.
    fn colocar_casillas(&mut self, c: &Casillero, zona: Caja) -> Option<i32> {
        let Contenido::Compuesto { clase, campos, .. } = &c.contenido else {
            return None;
        };
        let es_fila = *clase == ClaseCompuesto::Fila;
        let sueltos = campos
            .iter()
            .all(|c| matches!(c.contenido, Contenido::Valor { .. }));
        if !(self.molde && sueltos && (es_fila || *clase == ClaseCompuesto::Tupla)) {
            return None;
        }
        let etiqueta = |numero: &str| match es_fila {
            true => format!("[{numero}]"),
            false => format!(".{numero}"),
        };
        let largo = |texto: &str| texto.chars().count() as i32;
        let mut casillas: Vec<(&str, i32, Pieza)> = Vec::new();
        for c in campos {
            let valor = self.escena.escrito(&c.contenido);
            let etiqueta = etiqueta(&c.nombre);
            // En un *array* todas son del mismo tipo: lo dice el casillero.
            let tipo = (!es_fila).then(|| c.tipo.clone());
            let arriba = largo(&etiqueta) + tipo.as_deref().map_or(0, |t| largo(t) + 1);
            let ancho = (arriba * LETRA)
                .max(largo(&valor) * LETRA_GRANDE)
                .max(CASILLA_MINIMA - 16);
            let pieza = Pieza::Casilla {
                etiqueta,
                tipo,
                valor: Some(valor),
            };
            casillas.push((&c.id, ancho + 16, pieza));
        }
        if es_fila {
            let ancho = casillas.iter().map(|(_, ancho, _)| *ancho).max();
            casillas.iter_mut().for_each(|c| c.1 = ancho.unwrap_or(0));
        }
        let hueco = self.escena.hueco.as_ref().filter(|h| h.casillero == c.id);
        if let Some(hueco) = hueco {
            let pieza = Pieza::Casilla {
                etiqueta: etiqueta(&hueco.indice.to_string()),
                tipo: None,
                valor: None,
            };
            casillas.push(("hueco", 9 * LETRA + 16, pieza));
        }
        let (izquierda, derecha) = (zona.x + RELLENO_BANDEJA, zona.x + zona.ancho - 8);
        let (mut x, mut y) = (izquierda, zona.y + 8);
        for (id, ancho, pieza) in casillas {
            // Entre la última pieza y una posición lejana hay más sitio: por medio faltan otras.
            let salta = hueco.is_some_and(|h| id == "hueco" && h.indice > campos.len());
            if salta {
                x += 4 * HUECO_CASILLA;
            }
            if x > izquierda && x + ancho > derecha {
                x = izquierda;
                y += ALTO_CASILLA + HUECO_CASILLA;
            }
            let caja = Caja {
                x,
                y,
                ancho: ancho.min(derecha - izquierda),
                alto: ALTO_CASILLA,
            };
            self.nodos.push(nodo(id, caja, pieza));
            x += ancho + HUECO_CASILLA;
        }
        Some(y + ALTO_CASILLA + 8 - zona.y)
    }

    /// La báscula: sus ruedas a la izquierda y la cuenta a la derecha. Devuelve su alto.
    fn colocar_bascula(&mut self, bascula: &Bascula, zona: Caja) -> i32 {
        let ruedas: Vec<String> = bascula.marca.chars().map(String::from).collect();
        let tipo = self
            .escena
            .casillero(&bascula.casillero)
            .map_or_else(String::new, |c| c.tipo.clone());
        let (menor, mayor) = tipos::tope(&tipo).unwrap_or_default();
        let ancho = zona.ancho - ruedas.len() as i32 * ANCHO_RUEDA - 3 * RELLENO_BANDEJA;
        let letras = ancho / LETRA;
        let mut renglones = Vec::new();
        let como = bascula.cuenta.as_ref().map(|c| c.como);
        if let Some(cuenta) = &bascula.cuenta {
            renglones = envolver(&cuenta.escrita, letras);
        }
        let marca = bascula.marca.trim_start_matches(['+', '0']);
        renglones.extend(envolver(
            &match como {
                None => format!("Marca del {menor} al {mayor}."),
                Some(ComoAcaba::Cabe) => format!("Cabe: llega hasta {mayor}."),
                Some(ComoAcaba::Bloqueada) => {
                    format!("Se bloquea: va del {menor} al {mayor}.")
                }
                Some(ComoAcaba::DaLaVuelta) => format!(
                    "Da la vuelta y marca {}.",
                    if marca.is_empty() { "0" } else { marca }
                ),
            },
            letras,
        ));
        let dentro = ALTO_RUEDA.max(18 * renglones.len() as i32);
        let alto = (TITULO_ZONA + dentro + RELLENO_BANDEJA).max(zona.alto);
        self.nodos.push(nodo(
            "bascula",
            Caja { alto, ..zona },
            Pieza::Bascula {
                variable: bascula.variable.clone(),
                tipo,
                ruedas,
                como,
                renglones,
            },
        ));
        alto
    }

    /// Lo que se escribe tal cual, sin iconos: `5`, `Some(3)`, `"hola"`. `None`: no cabe o lleva
    /// dentro llaves o pases, que hay que dibujar.
    fn en_un_renglon(&self, contenido: &Contenido, letras: i32) -> Option<String> {
        let texto = self.escena.escrito(contenido);
        match contenido {
            Contenido::Valor { .. } => Some(recortar(&texto, letras)),
            Contenido::Compuesto { clase, .. } => {
                let sencillo = contenido.pases().is_empty()
                    && contenido.taquillas().is_empty()
                    && *clase != ClaseCompuesto::Formulario
                    && !tiene_rotulos(contenido)
                    && texto.chars().count() as i32 <= letras;
                sencillo.then_some(texto)
            }
            _ => None,
        }
    }

    /// Las filas de un formulario. Devuelve lo que ocupan.
    fn colocar_campos(
        &mut self,
        campos: &[crate::escena::CampoCompuesto],
        zona: Caja,
        sangria: u16,
    ) -> i32 {
        let mut alto = 0;
        for c in campos {
            let margen = 8 + i32::from(sangria) * 12;
            let caja = Caja {
                x: zona.x + margen,
                y: zona.y + alto,
                ancho: zona.ancho - margen - 8,
                alto: ALTO_CAMPO,
            };
            let letras = caja.ancho / LETRA - c.nombre.chars().count() as i32 - 3;
            let mut valor = self.en_un_renglon(&c.contenido, letras);
            let sitio = self.nodos.len();
            alto += ALTO_CAMPO;
            if let (None, Contenido::Compuesto { titulo, campos, .. }) = (&valor, &c.contenido) {
                let debajo = Caja {
                    y: zona.y + alto,
                    ..zona
                };
                alto += self.colocar_campos(campos, debajo, sangria + 1);
                valor = (!titulo.is_empty()).then(|| recortar(titulo, letras));
            } else if valor.is_none() {
                self.enchufar(&c.id, &c.contenido, caja.icono(ICONO_CAMPO, 4, ALTO_CAMPO));
            }
            let pieza = Pieza::Campo {
                nombre: c.nombre.clone(),
                valor,
                movido: c.movido.is_some(),
                sangria,
            };
            self.nodos.insert(sitio, nodo(&c.id, caja, pieza));
        }
        alto
    }

    fn enchufar(&mut self, dueno: &str, contenido: &Contenido, icono: Caja) {
        if let Contenido::Llave { .. } | Contenido::Pase { .. } | Contenido::Rotulo { .. } =
            contenido
        {
            self.enchufes.push(Enchufe {
                dueno: dueno.into(),
                contenido: contenido.clone(),
                icono,
            });
        }
    }

    /// Coloca las taquillas. Devuelve la `y` donde acaba la consigna.
    fn colocar_consigna(&mut self, zona: Caja) -> i32 {
        let escena = self.escena;
        let mut x = zona.x;
        let mut y = zona.y + TITULO_ZONA;
        let mut alto_fila = 0;
        let mut en_fila = 0;
        let supuesta = escena.supuesta.as_ref().map(|forma| {
            let ocupado = forma.ocupado();
            ("supuesta", 0, forma, ocupado, None, EstadoTaquilla::Ocupada)
        });
        let taquillas = escena.taquillas.iter().map(|t| {
            let id = t.id.as_str();
            (id, t.numero, &t.forma, t.ocupado, t.capacidad, t.estado)
        });
        for (id, numero, forma, ocupado, capacidad, estado) in taquillas.chain(supuesta) {
            let vaciada = matches!(estado, EstadoTaquilla::Vaciada { .. });
            let medida = self.medir_taquilla(forma, capacidad, vaciada, zona.ancho);
            let (ancho, alto) = (medida.ancho, medida.alto);
            let no_cabe = x + ancho > zona.x + zona.ancho;
            if en_fila > 0 && (en_fila == TAQUILLAS_POR_FILA || no_cabe) {
                x = zona.x;
                y += alto_fila + HUECO;
                alto_fila = 0;
                en_fila = 0;
            }
            for mut e in medida.enchufes {
                e.icono.x += x;
                e.icono.y += y;
                self.enchufes.push(e);
            }
            self.nodos.push(nodo(
                id,
                Caja { x, y, ancho, alto },
                Pieza::Taquilla {
                    numero,
                    estado,
                    unidad: match forma {
                        FormaTaquilla::Texto { .. } => Unidad::Bytes,
                        FormaTaquilla::Estante { .. } => Unidad::Huecos,
                        FormaTaquilla::Guardarropa { .. } => Unidad::Perchas,
                    },
                    ocupado,
                    capacidad,
                    celdas: medida.celdas,
                    ocultos: medida.ocultos,
                },
            ));
            x += ancho + HUECO;
            alto_fila = alto_fila.max(alto);
            en_fila += 1;
        }
        (y + alto_fila).max(zona.y + TITULO_ZONA + ALTO_CASILLERO)
    }

    /// El tamaño de una taquilla y sus casillas. Si lo de dentro no cabe en una fila, sigue debajo.
    fn medir_taquilla(
        &self,
        forma: &FormaTaquilla,
        capacidad: Option<usize>,
        vaciada: bool,
        ancho_zona: i32,
    ) -> Medida {
        let maximo = ancho_zona - 2 * RELLENO_TAQUILLA;
        let mut ocultos = 0;
        // Cada casilla: su ancho, lo que se lee y las llaves y pases que lleva dentro.
        let mut piezas: Vec<(i32, String, Vec<Contenido>)> = Vec::new();
        match forma {
            FormaTaquilla::Texto { texto } => {
                for c in texto.chars() {
                    piezas.push((CELDA * c.len_utf8() as i32, c.to_string(), Vec::new()));
                }
            }
            FormaTaquilla::Estante { elementos } => {
                piezas.extend(elementos.iter().map(|c| self.casilla(c, maximo)));
                let libres = capacidad.unwrap_or(0).saturating_sub(elementos.len());
                ocultos = libres.saturating_sub(MAXIMO_DE_HUECOS_LIBRES);
                let hueco = (CELDA_ESTANTE, String::new(), Vec::new());
                piezas.resize(piezas.len() + libres - ocultos, hueco);
            }
            FormaTaquilla::Guardarropa { perchas } => {
                // Cada pareja en su renglón: el resguardo y el abrigo, media fila cada uno.
                for p in perchas {
                    for lado in [&p.clave, &p.valor] {
                        let (_, texto, dentro) = self.casilla(lado, maximo / 2);
                        piezas.push((maximo / 2, texto, dentro));
                    }
                }
            }
        }
        let mut medida = Medida {
            ocultos,
            ..Medida::default()
        };
        let (mut x, mut fila, mut ancho_usado) = (0, 0, 0);
        for (ancho, texto, dentro) in piezas {
            if x > 0 && x + ancho > maximo {
                x = 0;
                fila += 1;
            }
            let celda = Celda {
                x: RELLENO_TAQUILLA + x,
                y: CABECERA_TAQUILLA + fila * ALTO_CELDA,
                ancho,
                texto: if vaciada { String::new() } else { texto },
            };
            let hueco = Caja {
                x: celda.x,
                y: celda.y,
                ancho,
                alto: ALTO_CELDA,
            };
            for (n, contenido) in dentro.into_iter().enumerate() {
                let margen = 2 + n as i32 * ALTO_CELDA;
                medida.enchufes.push(Enchufe {
                    dueno: Id::new(),
                    contenido,
                    icono: hueco.icono(ALTO_CELDA - 4, margen, ALTO_CELDA),
                });
            }
            medida.celdas.push(celda);
            x += ancho;
            ancho_usado = ancho_usado.max(x);
        }
        let filas = if medida.celdas.is_empty() {
            1
        } else {
            fila + 1
        };
        medida.ancho = (ancho_usado + 2 * RELLENO_TAQUILLA)
            .max(ANCHO_MINIMO_TAQUILLA)
            .min(ancho_zona);
        medida.alto = CABECERA_TAQUILLA + filas * ALTO_CELDA + PIE_TAQUILLA;
        medida
    }

    /// Una casilla de un estante.
    fn casilla(&self, contenido: &Contenido, maximo: i32) -> (i32, String, Vec<Contenido>) {
        let mut dentro = Vec::new();
        iconos_de(contenido, &mut dentro);
        let iconos = dentro.len() as i32 * ALTO_CELDA;
        let texto = match contenido {
            Contenido::Llave { .. } | Contenido::Pase { .. } => String::new(),
            // Con llaves dentro, el formulario entero no cabe: basta su nombre.
            Contenido::Compuesto { titulo, .. } if !dentro.is_empty() => titulo.clone(),
            _ => self.escena.escrito(contenido),
        };
        let texto = recortar(&texto, (maximo - iconos - 8) / LETRA);
        let ancho = (texto.chars().count() as i32 * LETRA + iconos + 8)
            .max(CELDA_ESTANTE)
            .min(maximo);
        (ancho, texto, dentro)
    }

    /// Coloca los literales. Devuelve la `y` donde acaban.
    fn colocar_rotulos(&mut self, zona: Caja) -> i32 {
        let sitio = self.nodos.len();
        let izquierda = zona.x + RELLENO_BANDEJA;
        let derecha = zona.x + zona.ancho - RELLENO_BANDEJA;
        // Los tramos de cinta se cuelgan desde la derecha, cada uno a la izquierda del anterior: así
        // su línea baja recta desde el casillero, sin pasar por encima de los nombres ni del título.
        let (mut x, mut y) = (
            if self.molde { derecha } else { izquierda },
            zona.y + TITULO_ZONA,
        );
        for r in &self.escena.rotulos {
            let maximo = derecha - izquierda;
            let por_letra = if self.molde { CELDA } else { LETRA };
            let texto = recortar(&r.texto, (maximo - 16) / por_letra);
            let mut ancho = 8;
            let mut celdas = Vec::new();
            for letra in texto.chars() {
                // En la cinta, cada letra ocupa sus bytes: la `ñ`, dos.
                let bytes = if self.molde {
                    letra.len_utf8() as i32
                } else {
                    1
                };
                if self.molde {
                    celdas.push(Celda {
                        x: ancho,
                        y: 0,
                        ancho: CELDA * bytes,
                        texto: letra.into(),
                    });
                }
                ancho += por_letra * bytes;
            }
            let ancho = (ancho + 8).max(if self.molde { 0 } else { CELDA_ESTANTE });
            let empieza = if self.molde { derecha } else { izquierda };
            let cabe = match self.molde {
                true => x - ancho >= izquierda,
                false => x + ancho <= derecha,
            };
            if x != empieza && !cabe {
                x = empieza;
                y += ALTO_CAMPO + HUECO;
            }
            if self.molde {
                if x == derecha {
                    x -= (BAJADA_A_LA_CINTA - ancho / 2).max(0);
                }
                x -= ancho;
            }
            let caja = Caja {
                x,
                y,
                ancho,
                alto: ALTO_CAMPO,
            };
            let pieza = Pieza::Rotulo { texto, celdas };
            self.nodos.push(nodo(&r.id, caja, pieza));
            x += if self.molde { -HUECO } else { ancho + HUECO };
        }
        let fondo = y + ALTO_CAMPO + HUECO;
        let titulo = if self.molde {
            "Textos en cinta"
        } else {
            "Rótulos (literales, duran todo el programa)"
        };
        self.nodos.insert(
            sitio,
            nodo(
                "zona-rotulos",
                Caja {
                    alto: fondo - zona.y,
                    ..zona
                },
                Pieza::Zona {
                    titulo: titulo.into(),
                    vacia: false,
                },
            ),
        );
        fondo
    }

    // -----------------------------------------------------------------------------------------
    // Llaves, pases y conectores
    // -----------------------------------------------------------------------------------------

    fn caja_de(&self, id: &str) -> Option<Caja> {
        self.nodos.iter().find(|n| n.id == id).map(Caja::de)
    }

    /// Por dónde va la línea de una llave a su taquilla sin pasar por encima de otra.
    fn camino_a_la_taquilla(&self, id: String, icono: Caja, taquilla: Caja) -> Conector {
        let taquillas = || {
            let cajas = self.nodos.iter();
            cajas
                .filter(|n| matches!(n.pieza, Pieza::Taquilla { .. }))
                .map(Caja::de)
        };
        if taquillas().any(|t| t.contiene(icono)) {
            return de_taquilla_a_taquilla(id, icono, taquilla);
        }
        // La segunda de una fila tiene otra delante: se llega por debajo.
        let detras = taquillas().any(|t| t.y == taquilla.y && t.x < taquilla.x);
        if self.lado_a_lado && detras && icono.y > taquilla.y {
            return por_debajo(id, ClaseConector::Llave, icono, taquilla, 48);
        }
        curva_hacia_taquilla(id, icono, taquilla, self.lado_a_lado)
    }

    /// Coloca los iconos de llaves y pases y los conectores hasta lo que abren o miran.
    fn colocar_iconos(&mut self) {
        let escena = self.escena;
        self.colocar_ventanillas();
        let mut nuevos = Vec::new();
        for enchufe in std::mem::take(&mut self.enchufes) {
            let (contenido, icono) = (enchufe.contenido, enchufe.icono);
            match &contenido {
                Contenido::Llave { llave, taquilla } => {
                    let Some(t) = escena.taquilla(taquilla) else {
                        continue;
                    };
                    nuevos.push(nodo(llave, icono, Pieza::Llave { taquilla: t.numero }));
                    if let Some(destino) = self.caja_de(taquilla) {
                        let id = format!("k-{llave}");
                        self.conectores
                            .push(self.camino_a_la_taquilla(id, icono, destino));
                    }
                }
                Contenido::Pase { pase } => {
                    let Some(p) = escena.pase(pase) else {
                        continue;
                    };
                    nuevos.push(nodo(&p.id, icono, pieza_pase(p)));
                    if p.vivo {
                        self.conectores.extend(self.conector_de_pase(p, icono));
                    }
                }
                Contenido::Rotulo { rotulo } => {
                    if let Some(caja) = self.caja_de(rotulo) {
                        // Un rótulo lo pueden mirar varios: cada línea se llama como quien lo mira.
                        let id = format!("k-{rotulo}-{}", enchufe.dueno);
                        let clase = ClaseConector::Rotulo;
                        self.conectores.push(if self.molde {
                            bajada_a_la_cinta(id, icono, caja)
                        } else {
                            por_debajo(id, clase, icono, caja, -36)
                        });
                    }
                }
                _ => {}
            }
        }

        // Los pases temporales flotan junto al casillero del dueño, a la izquierda de su icono.
        let mut temporales_por_dueno: Vec<(&str, i32)> = Vec::new();
        for p in escena.pases.iter().filter(|p| p.titular.is_none()) {
            let Some(dueno) = escena.dueno_de(&p.sobre) else {
                continue;
            };
            let Some(caja) = self.caja_de(&dueno.id) else {
                continue;
            };
            let cuantos = match temporales_por_dueno
                .iter_mut()
                .find(|(id, _)| *id == dueno.id)
            {
                Some((_, n)) => {
                    *n += 1;
                    *n
                }
                None => {
                    temporales_por_dueno.push((&dueno.id, 1));
                    1
                }
            };
            let icono = Caja {
                x: caja.x + caja.ancho - 8 - (ICONO + 6) * (cuantos + 1) + 6,
                y: caja.y + (ALTO_CASILLERO - ICONO) / 2,
                ancho: ICONO,
                alto: ICONO,
            };
            nuevos.push(nodo(&p.id, icono, pieza_pase(p)));
        }
        self.nodos.extend(nuevos);

        for (de, a) in &escena.viajes {
            if let (Some(de), Some(caja)) = (self.caja_de(de), self.caja_de(a)) {
                let (id, clase) = (format!("k-{a}"), ClaseConector::Viaje);
                self.conectores.push(cordel(id, clase, de, caja, 20));
            }
        }
    }

    /// Un marco sobre las casillas que deja ver cada pase a un trozo. Si el trozo sigue en otra fila,
    /// un marco por fila.
    fn colocar_ventanillas(&mut self) {
        let escena = self.escena;
        for p in escena.pases.iter().filter(|p| p.vivo) {
            let Destino::Tramo {
                taquilla,
                desde,
                hasta,
            } = &p.sobre
            else {
                continue;
            };
            let Some(n) = self.nodos.iter().find(|n| n.id == *taquilla) else {
                continue;
            };
            let Pieza::Taquilla { celdas, unidad, .. } = &n.pieza else {
                continue;
            };
            let mut filas: Vec<Caja> = Vec::new();
            let mut puesto = 0;
            for celda in celdas {
                // En un texto se cuentan bytes: la `ñ` son dos.
                let ocupa = match unidad {
                    Unidad::Bytes => celda.texto.len().max(1),
                    _ => 1,
                };
                if puesto >= *desde && puesto + ocupa <= *hasta {
                    let y = n.y + celda.y;
                    match filas.last_mut().filter(|f| f.y == y - 2) {
                        Some(fila) => fila.ancho += celda.ancho,
                        None => filas.push(Caja {
                            x: n.x + celda.x - 2,
                            y: y - 2,
                            ancho: celda.ancho + 4,
                            alto: ALTO_CELDA + 4,
                        }),
                    }
                }
                puesto += ocupa;
            }
            for (i, fila) in filas.into_iter().enumerate() {
                let id = format!("v{i}-{}", p.id);
                self.nodos
                    .push(nodo(&id, fila, Pieza::Ventanilla { tipo: p.tipo }));
            }
        }
    }

    /// La pieza que mira un pase y si se llega a ella por la consigna.
    fn mirada(&self, sobre: &Destino, pase: &str) -> Option<(Caja, bool)> {
        let caja = match sobre {
            Destino::Casillero { casillero } => {
                let caja = self.caja_de(casillero)?;
                (
                    Caja {
                        alto: ALTO_CASILLERO,
                        ..caja
                    },
                    false,
                )
            }
            Destino::Campo { casillero, campo } => {
                let contenido = &self.escena.casillero(casillero)?.contenido;
                // Si el formulario va en un renglón, no hay fila que señalar.
                let fila = id_del_campo(contenido, campo).and_then(|id| self.caja_de(id));
                let entero = self.caja_de(casillero).map(|c| Caja {
                    alto: ALTO_CASILLERO,
                    ..c
                });
                (fila.or(entero)?, false)
            }
            Destino::Elemento {
                taquilla, indice, ..
            } => {
                let n = self.nodos.iter().find(|n| n.id == *taquilla)?;
                let Pieza::Taquilla { celdas, unidad, .. } = &n.pieza else {
                    return None;
                };
                // De un guardarropa se mira el abrigo, que va detrás de su resguardo.
                let indice = match unidad {
                    Unidad::Perchas => 2 * indice + 1,
                    _ => *indice,
                };
                let celda = celdas.get(indice)?;
                let caja = Caja {
                    x: n.x + celda.x,
                    y: n.y + celda.y,
                    ancho: celda.ancho,
                    alto: ALTO_CELDA,
                };
                (caja, true)
            }
            Destino::Tramo { .. } => (self.caja_de(&format!("v0-{pase}"))?, true),
            Destino::Rotulo { rotulo } => (self.caja_de(rotulo)?, true),
        };
        Some(caja)
    }

    /// Curva del icono de un pase hasta lo que mira: el borde derecho de un casillero o una casilla.
    fn conector_de_pase(&self, p: &Pase, icono: Caja) -> Option<Conector> {
        let clase = match p.tipo {
            TipoPase::Visita => ClaseConector::Visita,
            TipoPase::Obra => ClaseConector::Obra,
        };
        let id = format!("k-{}", p.id);
        let (caja, por_la_consigna) = self.mirada(&p.sobre, &p.id)?;
        if por_la_consigna {
            return Some(por_debajo(id, clase, icono, caja, 36));
        }
        Some(cordel(id, clase, icono, caja, 28))
    }

    /// Halo en lo que cambió, marcas del error y la linterna.
    fn marcar(&mut self) {
        let escena = self.escena;
        let hueco = "hueco".to_string();
        let alumbrado = escena.linterna.as_ref().and_then(|l| match &l.sobre {
            // Lo que alumbra es lo que no está.
            Some(_) if escena.hueco.is_some() => Some(&hueco),
            Some(
                Destino::Casillero { casillero: id }
                | Destino::Campo { casillero: id, .. }
                | Destino::Elemento { taquilla: id, .. }
                | Destino::Tramo { taquilla: id, .. }
                | Destino::Rotulo { rotulo: id },
            ) => Some(id),
            None => None,
        });
        for n in &mut self.nodos {
            n.halo = escena.cambios.iter().any(|c| c.id == n.id);
            if alumbrado == Some(&n.id) {
                n.marca = Marca::Alumbrada;
            }
            if let Some(error) = &escena.conflicto {
                if error.culpable.as_deref() == Some(n.id.as_str()) {
                    n.marca = Marca::Culpable;
                } else if error.piezas_relacionadas.contains(&n.id) {
                    n.marca = Marca::Relacionada;
                }
            }
        }
    }
}

/// Lo que ocupa una taquilla, con las cajas de dentro relativas a su esquina.
#[derive(Default)]
struct Medida {
    ancho: i32,
    alto: i32,
    celdas: Vec<Celda>,
    ocultos: usize,
    enchufes: Vec<Enchufe>,
}

/// El pie de un casillero de la escena `molde`, que empieza en `y`. Devuelve también lo que mide.
fn pie_de_molde(molde: Molde, y: i32, ancho: i32) -> (PieDeMolde, i32) {
    let bytes = if molde.bytes == 1 { "byte" } else { "bytes" };
    let ocupa = format!("{} {bytes}", molde.bytes);
    let letras = (ancho - 24) / 7;
    let renglones = match &molde.tope {
        None => vec![ocupa],
        Some((menor, mayor)) => {
            let regla = format!("{menor}..={mayor}");
            let junto = format!("{ocupa} · {regla}");
            if junto.chars().count() as i32 <= letras {
                vec![junto]
            } else {
                vec![ocupa, recortar(&regla, letras)]
            }
        }
    };
    let arriba = 6 + RENGLON_MOLDE * renglones.len() as i32;
    let mut celdas = Vec::new();
    let mut x = 12;
    let caben =
        molde.bytes <= MAXIMO_DE_BYTES && molde.bytes as i32 * (ANCHO_BYTE + 2) <= ancho - 24;
    if caben {
        for _ in 0..molde.bytes {
            celdas.push(Celda {
                x,
                y: y + arriba,
                ancho: ANCHO_BYTE,
                texto: String::new(),
            });
            x += ANCHO_BYTE + 2;
        }
    }
    if molde.bits.is_some() {
        x += 8 * LETRA + 6;
    }
    x += 12;
    let regla = Regla {
        x,
        ancho: ancho - x - 14,
        aguja: molde.aguja.map(|a| a * (ancho - x - 14) / 1000),
    };
    let regla = (molde.tope.is_some() && regla.ancho >= REGLA_MINIMA).then_some(regla);
    let fila = if celdas.is_empty() && regla.is_none() {
        4
    } else {
        FILA_MOLDE
    };
    let pie = PieDeMolde {
        y,
        renglones,
        bytes: celdas,
        bits: molde.bits,
        regla,
    };
    (pie, arriba + fila)
}

fn pieza_pase(p: &Pase) -> Pieza {
    Pieza::Pase {
        tipo: p.tipo,
        vivo: p.vivo,
        temporal: p.titular.is_none(),
        motivo: p.motivo.clone(),
        hilo: p.hilo.clone(),
    }
}

/// El `id` de la fila de un campo (`dueno.nombre`).
fn id_del_campo<'a>(contenido: &'a Contenido, campo: &str) -> Option<&'a str> {
    let Contenido::Compuesto { campos, .. } = contenido else {
        return None;
    };
    let (primero, resto) = campo.split_once('.').unwrap_or((campo, ""));
    let fila = campos.iter().find(|c| c.nombre == primero)?;
    if resto.is_empty() {
        Some(&fila.id)
    } else {
        id_del_campo(&fila.contenido, resto)
    }
}

fn tiene_rotulos(contenido: &Contenido) -> bool {
    match contenido {
        Contenido::Rotulo { .. } => true,
        Contenido::Compuesto { campos, .. } => campos.iter().any(|c| tiene_rotulos(&c.contenido)),
        _ => false,
    }
}

/// Las llaves y los pases que hay que dibujar en una casilla.
fn iconos_de(contenido: &Contenido, iconos: &mut Vec<Contenido>) {
    match contenido {
        Contenido::Llave { .. } | Contenido::Pase { .. } => iconos.push(contenido.clone()),
        Contenido::Compuesto { campos, .. } => {
            campos.iter().for_each(|c| iconos_de(&c.contenido, iconos));
        }
        _ => {}
    }
}

/// Como mucho `letras` letras; si sobran, acaba en «…».
fn recortar(texto: &str, letras: i32) -> String {
    let letras = letras.max(1) as usize;
    if texto.chars().count() <= letras {
        return texto.into();
    }
    let mut corto: String = texto.chars().take(letras - 1).collect();
    corto.push('…');
    corto
}

/// Parte un texto en renglones de `letras` letras, sin cortar palabras salvo que no quepan.
fn envolver(texto: &str, letras: i32) -> Vec<String> {
    let letras = letras.max(4) as usize;
    let mut renglones: Vec<String> = Vec::new();
    for palabra in texto.split_whitespace() {
        let palabra = recortar(palabra, letras as i32);
        match renglones.last_mut() {
            Some(r) if r.chars().count() + 1 + palabra.chars().count() <= letras => {
                r.push(' ');
                r.push_str(&palabra);
            }
            _ => renglones.push(palabra),
        }
    }
    renglones
}

/// De una caja a otra por la derecha: sale del borde y vuelve, como un cordel.
fn cordel(id: String, clase: ClaseConector, de: Caja, a: Caja, vuelo: i32) -> Conector {
    let borde = |caja: Caja| Punto {
        x: caja.x + caja.ancho,
        y: caja.y + caja.alto / 2,
    };
    let (desde, hasta) = (borde(de), borde(a));
    let x = desde.x.max(hasta.x) + vuelo;
    Conector {
        id,
        clase,
        desde,
        control1: Punto { x, y: desde.y },
        control2: Punto { x, y: hasta.y },
        hasta,
    }
}

/// Curva del icono de la izquierda a una casilla de la derecha, que llega por debajo (`caida`
/// positiva) o por encima (negativa).
fn por_debajo(
    id: String,
    clase: ClaseConector,
    icono: Caja,
    destino: Caja,
    caida: i32,
) -> Conector {
    let desde = Punto {
        x: icono.x + icono.ancho,
        y: icono.y + icono.alto / 2,
    };
    let hasta = Punto {
        x: destino.x + destino.ancho / 2,
        y: if caida > 0 {
            destino.y + destino.alto
        } else {
            destino.y
        },
    };
    Conector {
        id,
        clase,
        desde,
        control1: Punto {
            x: desde.x + 40,
            y: desde.y,
        },
        control2: Punto {
            x: hasta.x,
            y: hasta.y + caida,
        },
        hasta,
    }
}

/// La línea del casillero de un `&str` a su tramo de cinta: baja recta, salvo que el tramo empiece
/// tan a la izquierda que fuera a pisar los nombres.
fn bajada_a_la_cinta(id: String, icono: Caja, cinta: Caja) -> Conector {
    let desde = Punto {
        x: (cinta.x + cinta.ancho / 2).max(icono.x / 2),
        y: icono.y + icono.alto / 2,
    };
    let hasta = Punto {
        x: desde.x.min(cinta.x + cinta.ancho - CELDA),
        y: cinta.y,
    };
    let medio = (desde.y + hasta.y) / 2;
    Conector {
        id,
        clase: ClaseConector::Rotulo,
        desde,
        control1: Punto { y: medio, ..desde },
        control2: Punto { y: medio, ..hasta },
        hasta,
    }
}

/// La llave está guardada en una taquilla (un `Vec<String>`, un mapa con textos) y abre otra: sale
/// por arriba o por abajo, según dónde esté la otra, y llega al canto que tiene más cerca.
fn de_taquilla_a_taquilla(id: String, icono: Caja, taquilla: Caja) -> Conector {
    let sube = taquilla.y < icono.y;
    let desde = Punto {
        x: icono.x + icono.ancho / 2,
        y: if sube { icono.y } else { icono.y + icono.alto },
    };
    let hasta = Punto {
        x: desde
            .x
            .clamp(taquilla.x + 24, taquilla.x + taquilla.ancho - 24),
        y: if sube {
            taquilla.y + taquilla.alto
        } else {
            taquilla.y
        },
    };
    let caida = if sube { -30 } else { 30 };
    Conector {
        id,
        clase: ClaseConector::Llave,
        desde,
        control1: Punto {
            y: desde.y + caida,
            ..desde
        },
        control2: Punto {
            y: hasta.y - caida,
            ..hasta
        },
        hasta,
    }
}

/// Curva de la llave hasta su taquilla: hacia la derecha o hacia abajo, según las zonas.
fn curva_hacia_taquilla(id: String, icono: Caja, taquilla: Caja, lado_a_lado: bool) -> Conector {
    let clase = ClaseConector::Llave;
    if lado_a_lado {
        let desde = Punto {
            x: icono.x + icono.ancho,
            y: icono.y + icono.alto / 2,
        };
        let hasta = Punto {
            x: taquilla.x,
            y: taquilla.y + CABECERA_TAQUILLA + ALTO_CELDA / 2,
        };
        let tramo = ((hasta.x - desde.x) / 2).max(24);
        Conector {
            id,
            clase,
            desde,
            control1: Punto {
                x: desde.x + tramo,
                y: desde.y,
            },
            control2: Punto {
                x: hasta.x - tramo,
                y: hasta.y,
            },
            hasta,
        }
    } else {
        let desde = Punto {
            x: icono.x + icono.ancho / 2,
            y: icono.y + icono.alto,
        };
        // Lo más recto que se pueda: así no pasa por encima de la taquilla de la fila de arriba.
        let hasta = Punto {
            x: desde
                .x
                .clamp(taquilla.x + 24, taquilla.x + taquilla.ancho - 24),
            y: taquilla.y,
        };
        Conector {
            id,
            clase,
            desde,
            control1: Punto {
                x: desde.x,
                y: desde.y + 40,
            },
            control2: Punto {
                x: hasta.x,
                y: hasta.y - 40,
            },
            hasta,
        }
    }
}
