//! Un prólogo de mentira, con la forma del de verdad (canon c.2 y d.2): la taquilla, dos huchas de
//! 4 ruedas con 2 variantes cada una y `J00`, con 3 pasos. En total, 19 retos inventados.

use nucleo::contenido::*;
use nucleo::*;

pub const TAQUILLA: &str = "00-estacion-del-norte/taquilla";
pub const HUCHA_1: &str = "00-estacion-del-norte/hucha-1";
pub const HUCHA_2: &str = "00-estacion-del-norte/hucha-2";
pub const J00: &str = "J00";

/// Va haciendo cajas con retos inventados y al final las reúne en un catálogo.
#[derive(Default)]
pub struct Fabrica {
    pub cajas: Vec<Caja>,
    pub retos: Vec<Reto>,
}

impl Fabrica {
    /// Una caja de la parada 0 con `ruedas` ranuras de `variantes` retos cada una.
    pub fn caja(
        &mut self,
        id: &str,
        clase: ClaseCaja,
        ruedas: usize,
        variantes: usize,
    ) -> &mut Caja {
        let ranuras = (0..ruedas)
            .map(|_| Ranura {
                concepto: ConceptoId("C00.1".into()),
                nivel: Nivel::N1,
                variantes: (0..variantes).map(|_| self.reto()).collect(),
            })
            .collect();
        self.cajas.push(Caja {
            id: CajaId(id.into()),
            parada: Parada::Numero(0),
            sala: None,
            nombre: format!("La caja {id}"),
            clase,
            ranuras,
            intercaladas: 0,
            montaje: None,
            reto: None,
        });
        self.cajas.last_mut().unwrap()
    }

    fn reto(&mut self) -> RetoId {
        let numero = self.retos.len() + 1;
        let id = RetoId(format!("R00.{numero}"));
        // Uno de cada tres compila: para acertar hay que mirar el reto.
        let dictamen = match numero % 3 {
            0 => Dictamen::Compila {
                salida: String::new(),
            },
            _ => Dictamen::NoCompila {
                errores: Vec::new(),
            },
        };
        self.retos.push(Reto {
            id: id.clone(),
            titulo: format!("Reto {numero}"),
            nivel: Nivel::N1,
            conceptos: vec![ConceptoId("C00.1".into())],
            plataformas: vec![Plataforma::Web, Plataforma::Escritorio],
            revision: 1,
            personaje: Personaje::Jefe,
            etiquetas: Vec::new(),
            enunciado: "¿Compila este programa?".into(),
            codigo: Some(CodigoMarcado {
                texto: "fn main() {}\n".into(),
                marcas: Vec::new(),
            }),
            archivos: Vec::new(),
            dictamen: Some(dictamen),
            avisos: Vec::new(),
            pistas: Vec::new(),
            porque: Vec::new(),
            explicacion: format!("Explicación del reto {numero}"),
            libro: "1.2".into(),
            guion: None,
            cuerpo: Cuerpo::Compila {
                pide_linea: false,
                motivos: Vec::new(),
                salidas: Vec::new(),
            },
        });
        id
    }
}

/// Un distrito con un solo archivo, que se llama como él.
pub fn distrito(id: &str, parada: Parada, tras: &[Parada]) -> Distrito {
    Distrito {
        id: id.into(),
        parada,
        nombre: format!("El distrito {id}"),
        publicado: true,
        pestillo: None,
        insignia: None,
        tras: tras.to_vec(),
        archivos: vec![ArchivoIndice {
            ruta: id.into(),
            sala: None,
        }],
    }
}

/// Un catálogo que solo tiene el índice: falta cargar los retos.
pub fn solo_indice(distritos: Vec<Distrito>, cajas: Vec<Caja>) -> Catalogo {
    Catalogo::nuevo(Indice {
        version: VERSION_CONTENIDO,
        distritos,
        cajas,
        conceptos: Vec::new(),
        libro: Vec::new(),
    })
    .unwrap()
}

/// Lo que se descarga al entrar en un distrito.
pub fn archivo(distrito: &str, sala: Option<&str>, retos: Vec<Reto>) -> ArchivoDistrito<()> {
    ArchivoDistrito {
        version: VERSION_CONTENIDO,
        distrito: distrito.into(),
        sala: sala.map(Into::into),
        retos,
        malentendidos: Vec::new(),
        guiones: Vec::new(),
    }
}

/// El prólogo, sin cargar, y su archivo de retos.
pub fn prologo_por_partes() -> (Catalogo, ArchivoDistrito<()>) {
    let mut fabrica = Fabrica::default();
    fabrica.caja(TAQUILLA, ClaseCaja::Taquilla, 0, 0);
    fabrica.caja(HUCHA_1, ClaseCaja::Hucha, 4, 2);
    fabrica.caja(HUCHA_2, ClaseCaja::Hucha, 4, 2);
    fabrica.caja(J00, ClaseCaja::Distrito, 3, 1);
    let id = "00-estacion-del-norte";
    let distritos = vec![distrito(id, Parada::Numero(0), &[])];
    (
        solo_indice(distritos, fabrica.cajas),
        archivo(id, None, fabrica.retos),
    )
}

pub fn prologo() -> Catalogo {
    let (mut catalogo, archivo) = prologo_por_partes();
    catalogo.cargar(archivo).unwrap();
    catalogo
}

pub fn empezar(caja: &str) -> Accion {
    Accion::EmpezarCaja {
        parada: Parada::Numero(0),
        caja: CajaId(caja.into()),
    }
}

pub fn probar(combinacion: &str) -> Accion {
    Accion::ProbarCombinacion {
        caja: CajaId(TAQUILLA.into()),
        combinacion: combinacion.into(),
    }
}

/// El reto que hay puesto, si hay alguno.
pub fn reto_en_juego(vista: &VistaPartida) -> Option<RetoId> {
    match &vista.en_juego.as_ref()?.cerradura {
        VistaCerradura::Ruedas { reto, .. } => reto.as_ref().map(|r| r.id.clone()),
        VistaCerradura::Taquilla { .. } => None,
    }
}

/// Contesta al reto que hay puesto, bien o mal según se pida.
pub fn contestar(catalogo: &Catalogo, vista: &VistaPartida, bien: bool) -> Accion {
    let reto = reto_en_juego(vista).expect("hay un reto en juego");
    let correcta = catalogo.reto(&reto).unwrap().respuesta_correcta();
    let respuesta = match (correcta, bien) {
        (Some(Respuesta::Compila), true) | (Some(Respuesta::NoCompila), false) => {
            Respuesta::Compila
        }
        _ => Respuesta::NoCompila,
    };
    Accion::Responder {
        reto,
        respuesta,
        tiempo_ms: 1000,
    }
}

/// La combinación secreta. Solo está en la partida guardada, nunca en la vista.
pub fn combinacion_secreta(partida: &Partida) -> String {
    let json: serde_json::Value = serde_json::from_str(&partida.exportar()).unwrap();
    json["cajas"][TAQUILLA]["taquilla"]["combinacion"]
        .as_array()
        .expect("la taquilla está empezada")
        .iter()
        .map(ToString::to_string)
        .collect()
}
