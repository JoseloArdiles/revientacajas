//! Los valores cerrados de los hechos: listas, tramos y números redondeados (catálogo de 6.11.6).
//!
//! Lo que podría servir para unir dos sesiones va en tramos o redondeado (principio 10). Los
//! números redondeados son [`Redondeado`]: solo existen si son múltiplos de su paso y no pasan de su
//! tope, así que el servidor rechaza un `tiempo_s` de 7 s igual que un id mal formado.

use crate::ids::CodigoError;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Un número redondeado a `PASO` y con tope `TOPE` (los dos incluidos).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct Redondeado<const PASO: u32, const TOPE: u32>(u32);

/// Error al construir un número: fuera de su tope o sin redondear.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumeroIncorrecto {
    pub paso: u32,
    pub tope: u32,
}

impl fmt::Display for NumeroIncorrecto {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "número sin redondear a {} o por encima de {}",
            self.paso, self.tope
        )
    }
}

impl std::error::Error for NumeroIncorrecto {}

impl<const PASO: u32, const TOPE: u32> Redondeado<PASO, TOPE> {
    pub const PASO: u32 = PASO;
    pub const TOPE: u32 = TOPE;

    /// Redondea al paso más cercano y recorta al tope. Lo usa quien produce los hechos.
    pub fn redondear(valor: u32) -> Self {
        let redondeado = (valor.saturating_add(PASO / 2) / PASO).saturating_mul(PASO);
        Self(redondeado.min(TOPE / PASO * PASO))
    }

    pub fn valor(self) -> u32 {
        self.0
    }
}

impl<const PASO: u32, const TOPE: u32> TryFrom<u32> for Redondeado<PASO, TOPE> {
    type Error = NumeroIncorrecto;
    fn try_from(valor: u32) -> Result<Self, Self::Error> {
        if valor.is_multiple_of(PASO) && valor <= TOPE {
            Ok(Self(valor))
        } else {
            Err(NumeroIncorrecto {
                paso: PASO,
                tope: TOPE,
            })
        }
    }
}

impl<const PASO: u32, const TOPE: u32> From<Redondeado<PASO, TOPE>> for u32 {
    fn from(r: Redondeado<PASO, TOPE>) -> u32 {
        r.0
    }
}

/// Un entero pequeño con tope (incluido): `pista` 0 a 3, `vez` 1 a 9...
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "u16", into = "u16")]
pub struct Acotado<const MIN: u16, const MAX: u16>(u16);

impl<const MIN: u16, const MAX: u16> Acotado<MIN, MAX> {
    pub fn nuevo(valor: u16) -> Result<Self, NumeroIncorrecto> {
        Self::try_from(valor)
    }

    pub fn valor(self) -> u16 {
        self.0
    }
}

impl<const MIN: u16, const MAX: u16> TryFrom<u16> for Acotado<MIN, MAX> {
    type Error = NumeroIncorrecto;
    fn try_from(valor: u16) -> Result<Self, Self::Error> {
        if (MIN..=MAX).contains(&valor) {
            Ok(Self(valor))
        } else {
            Err(NumeroIncorrecto {
                paso: 1,
                tope: MAX as u32,
            })
        }
    }
}

impl<const MIN: u16, const MAX: u16> From<Acotado<MIN, MAX>> for u16 {
    fn from(a: Acotado<MIN, MAX>) -> u16 {
        a.0
    }
}

/// `t`: segundos desde el inicio de la sesión, redondeados a 10, tope 43 200 (12 h).
pub type SegundosSesion = Redondeado<10, 43_200>;

/// Índices del archivo del reto de las opciones elegidas: hasta 16, cada uno de 0 a 63 (H04).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "Vec<u8>", into = "Vec<u8>")]
pub struct Eleccion(Vec<u8>);

impl Eleccion {
    pub const MAXIMO: usize = 16;
    pub const INDICE_MAXIMO: u8 = 63;

    pub fn nueva(indices: Vec<u8>) -> Result<Self, NumeroIncorrecto> {
        Self::try_from(indices)
    }

    pub fn indices(&self) -> &[u8] {
        &self.0
    }
}

impl TryFrom<Vec<u8>> for Eleccion {
    type Error = NumeroIncorrecto;
    fn try_from(indices: Vec<u8>) -> Result<Self, Self::Error> {
        if indices.len() <= Self::MAXIMO && indices.iter().all(|i| *i <= Self::INDICE_MAXIMO) {
            Ok(Self(indices))
        } else {
            Err(NumeroIncorrecto {
                paso: 1,
                tope: Self::INDICE_MAXIMO as u32,
            })
        }
    }
}

impl From<Eleccion> for Vec<u8> {
    fn from(e: Eleccion) -> Vec<u8> {
        e.0
    }
}

/// Los errores distintos que han salido al compilar en el taller: hasta 10 (H15).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "Vec<CodigoError>", into = "Vec<CodigoError>")]
pub struct Errores(Vec<CodigoError>);

impl Errores {
    pub const MAXIMO: usize = 10;

    pub fn codigos(&self) -> &[CodigoError] {
        &self.0
    }
}

impl TryFrom<Vec<CodigoError>> for Errores {
    type Error = NumeroIncorrecto;
    fn try_from(codigos: Vec<CodigoError>) -> Result<Self, Self::Error> {
        if codigos.len() <= Self::MAXIMO {
            Ok(Self(codigos))
        } else {
            Err(NumeroIncorrecto {
                paso: 1,
                tope: Self::MAXIMO as u32,
            })
        }
    }
}

impl From<Errores> for Vec<CodigoError> {
    fn from(e: Errores) -> Vec<CodigoError> {
        e.0
    }
}

/// Define un enum de valores cerrados que viaja como texto (`"estrecha"`, `"1-2"`...).
macro_rules! lista_cerrada {
    ($(#[$doc:meta])* $tipo:ident { $($variante:ident => $texto:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum $tipo {
            $(#[serde(rename = $texto)] $variante),+
        }

        impl $tipo {
            /// Todos los valores, en el orden del catálogo.
            pub const TODOS: &'static [$tipo] = &[$($tipo::$variante),+];

            /// El texto con el que viaja.
            pub fn como_str(self) -> &'static str {
                match self { $($tipo::$variante => $texto),+ }
            }
        }

        #[cfg(feature = "ts")]
        impl crate::ts::Declarado for $tipo {
            const DECL: &'static str =
                concat!("export type ", stringify!($tipo), " =" $(, " | \"", $texto, "\"")+, ";");
        }
    };
}

lista_cerrada!(
    /// Dónde se juega (sobre del lote).
    Plataforma { Web => "web", Escritorio => "escritorio" }
);
lista_cerrada!(
    /// `estrecha` (< 768 px), `media` o `ancha` (≥ 1280 px).
    Pantalla { Estrecha => "estrecha", Media => "media", Ancha => "ancha" }
);
lista_cerrada!(Dificultad { Aprendiz => "aprendiz", Oficial => "oficial", Maestro => "maestro" });
lista_cerrada!(OfrecerPista { Nunca => "nunca", Tras2 => "tras_2", Tras1 => "tras_1" });
lista_cerrada!(Porques { Automaticas => "automaticas", Siempre => "siempre", Nuevos => "nuevos" });
lista_cerrada!(
    /// Tramos de distritos terminados (un contador acumulado: nunca la cifra exacta).
    TramoDistritos { Cero => "0", UnoDos => "1-2", TresSeis => "3-6", SieteOnce => "7-11", DoceQuince => "12-15" }
);
lista_cerrada!(
    /// Días desde que empezó la partida.
    Antiguedad { Hoy => "hoy", DosSiete => "2-7", OchoTreinta => "8-30", TreintaNoventa => "31-90", MasNoventa => "mas_90" }
);
lista_cerrada!(
    /// Días desde la sesión anterior.
    Ausencia { Primera => "primera", Cero => "0", Uno => "1", DosSiete => "2-7", OchoTreinta => "8-30", MasTreinta => "mas_30" }
);
lista_cerrada!(
    /// Noches trabajadas.
    Noches { Una => "1", DosTres => "2-3", CuatroSiete => "4-7", OchoQuince => "8-15", DieciseisTreinta => "16-30", MasTreinta => "mas_30" }
);
lista_cerrada!(Aspecto { Hucha => "hucha", CajaFuerte => "caja_fuerte", CajaBlindada => "caja_blindada", CajaDistrito => "caja_distrito" });
lista_cerrada!(Contexto {
    Golpe => "golpe", Repaso => "repaso", PruebaAcceso => "prueba_acceso", ExamenAcceso => "examen_acceso",
    RevisionJefe => "revision_jefe", GolpeDelDia => "golpe_del_dia", MesaDeTrabajo => "mesa_de_trabajo",
    RondaDelSereno => "ronda_del_sereno", MaquinaDelTuerto => "maquina_del_tuerto",
    PracticarSinAlarma => "practicar_sin_alarma",
});
lista_cerrada!(
    /// Tipo de reto: `T01` a `T14` y `montaje`.
    TipoReto {
        T01 => "T01", T02 => "T02", T03 => "T03", T04 => "T04", T05 => "T05", T06 => "T06", T07 => "T07",
        T08 => "T08", T09 => "T09", T10 => "T10", T11 => "T11", T12 => "T12", T13 => "T13", T14 => "T14",
        Montaje => "montaje",
    }
);
lista_cerrada!(Nivel { N1 => "N1", N2 => "N2", N3 => "N3", J => "J" });
lista_cerrada!(VistoHace { Nunca => "nunca", Menos14 => "menos_14", Mas14 => "mas_14" });
lista_cerrada!(ResultadoRueda { Acierto => "acierto", Fallo => "fallo", Casi => "casi", NoLoSe => "no_lo_se", Desconocida => "desconocida" });
lista_cerrada!(ResultadoPorque { Acierto => "acierto", Fallo => "fallo" });
lista_cerrada!(Seguridad { LoSe => "lo_se", CreoQueSi => "creo_que_si", LoDudo => "lo_dudo" });
lista_cerrada!(ModoRespuesta { Fichas => "fichas", Teclado => "teclado" });
lista_cerrada!(Intervalo { Uno => "1", DosTres => "2-3", CuatroSeis => "4-6", SieteTrece => "7-13", CatorceVeintinueve => "14-29", TreintaMas => "30_mas" });
lista_cerrada!(Ficha { Leida => "leida", CerradaAntes => "cerrada_antes" });
lista_cerrada!(
    /// Botín en tramos (canon d.6).
    TramoBotin { Cero => "0", Hasta49 => "1-49", Hasta99 => "50-99", Hasta199 => "100-199", Mas200 => "200_mas" }
);
lista_cerrada!(
    /// Una parada del plano: de la 0 a la 15, o el Banco Central.
    Parada {
        P0 => "0", P1 => "1", P2 => "2", P3 => "3", P4 => "4", P5 => "5", P6 => "6", P7 => "7",
        P8 => "8", P9 => "9", P10 => "10", P11 => "11", P12 => "12", P13 => "13", P14 => "14",
        P15 => "15", Banco => "banco",
    }
);
lista_cerrada!(
    /// Desde dónde se abrió una lámina.
    OrigenLamina { RayosX => "rayos_x", Cuaderno => "cuaderno", Plan => "plan", Reto => "reto" }
);
lista_cerrada!(ClaseAyuda {
    RefuerzoReme => "refuerzo_reme", BajarMarcha => "bajar_marcha", RevisionJefe => "revision_jefe",
    PistaOfrecida => "pista_ofrecida", PruebaAcceso => "prueba_acceso", ExamenAcceso => "examen_acceso",
});
lista_cerrada!(
    /// Minutos de juego de la partida, en tramos.
    MinutosPartida { Hasta30 => "0-30", Hasta60 => "31-60", Hasta90 => "61-90", Hasta180 => "91-180", Mas180 => "mas_180" }
);
lista_cerrada!(
    /// Las monedas que quedan: una cifra exacta permitiría unir la sesión con la siguiente.
    TramoMonedas { Hasta999 => "0-999", Hasta2999 => "1000-2999", Mas3000 => "3000_mas" }
);
lista_cerrada!(FaseRepaso { Empieza => "empieza", Termina => "termina" });
lista_cerrada!(ResultadoTaller {
    Resuelto => "resuelto", Dejado => "dejado", LimiteTiempo => "limite_tiempo",
    LimiteMemoria => "limite_memoria", LimiteSalida => "limite_salida",
});
