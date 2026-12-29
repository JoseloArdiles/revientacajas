//! El dominio de cada concepto: su **llave**, con la talla, el óxido y el día en que toca repasarla.
//!
//! Es el sistema de Leitner, un método de repaso con siglos de fichas de cartón detrás: cada concepto
//! vive en una caja numerada y cuanto más alta es, más tarda en volver a preguntarse. Las reglas son
//! las del canon d.8, con sus tres ajustes. Quien juega nunca ve la palabra «Leitner» ni el número:
//! ve los dientes y el brillo de una llave.
//!
//! Todo es puro: ni reloj, ni azar. El día llega de fuera.
//!
//! **Rust que se ve aquí:** [`Talla`] y [`Oxido`] derivan `Ord`: el orden en que se escriben las
//! variantes es su orden de menos a más (parada 12). En `Llave::mover`, un `match` con guardas dice
//! cada regla en una línea (parada 8).

use crate::mapa::ordenar;
use serde::Serialize;

use crate::contenido::{ConceptoId, TipoReto};

/// Días hasta el siguiente repaso, según la caja en la que está el concepto.
pub const INTERVALOS: [u32; 6] = [0, 1, 3, 7, 16, 35];

/// La última caja.
const CAJA_MAS_ALTA: u8 = 5;
/// Desde esta caja la llave puede estar pulida.
const CAJA_PULIDA: u8 = 4;
/// Cuántos resultados se recuerdan de cada llave, para enseñarlos en el llavero.
const APUNTES: usize = 5;

/// Cómo terminó una rueda, mirado desde la llave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Desenlace {
    /// Bien al primer intento, sin pistas, sin dudas y con el porqué bien.
    Limpio,
    /// Bien, pero marcó «Lo dudo» o falló la pregunta del porqué.
    ConDudas,
    ConEstetoscopio,
    ConRayosX,
    ConChuleta,
    /// Bien en la variante que vuelve después de un fallo.
    TrasFallo,
    /// Bien en la que vuelve después de decir «No lo sé todavía».
    TrasNoLoSe,
    /// Mal, o «casi».
    Fallo,
    /// Dijo «No lo sé todavía»: mejor que un fallo, también para la llave (canon K86).
    NoLoSe,
}
json::nombres! {
    Desenlace {
        Limpio, ConDudas, ConEstetoscopio, ConRayosX, ConChuleta, TrasFallo, TrasNoLoSe, Fallo,
        NoLoSe
    }
}

impl Desenlace {
    /// Acertar con ayuda o a la segunda también cuenta.
    pub fn es_acierto(self) -> bool {
        !matches!(self, Desenlace::Fallo | Desenlace::NoLoSe)
    }
}

/// Dónde se jugó la rueda. Cambia lo que le hace a la llave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Origen {
    Historia,
    Repaso,
    GolpeDelDia,
    Practica,
    Contrarreloj,
}

/// Cuánto se domina un concepto. Los dientes de una llave tallada (de 1 a 3) van aparte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Talla {
    EnBruto,
    Tallada,
    Pulida,
    Consolidada,
}
json::nombres! { Talla { EnBruto, Tallada, Pulida, Consolidada } }

/// Cuánto hace que tocaba repasar. Es un recordatorio: nunca baja la talla.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Oxido {
    Ninguno,
    Leve,
    Medio,
    Fuerte,
}

/// Un resultado con su día, para el historial de la llave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify::Tsify))]
pub struct Apunte {
    pub dia: u32,
    pub como: Desenlace,
}
json::campos! { Apunte { dia, como } }

/// Lo que se sabe de un concepto.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub(crate) struct Llave {
    /// La caja de Leitner, de 0 (nunca practicado) a 5.
    pub caja: u8,
    pub proximo_repaso: u32,
    pub aciertos: u32,
    pub fallos_seguidos: u8,
    /// Los tipos de reto en los que ha habido algún acierto limpio.
    pub tipos_limpios: Vec<TipoReto>,
    /// En cuántos días distintos los ha habido, y cuál fue el último.
    pub dias_limpios: u32,
    ultimo_dia_limpio: Option<u32>,
    ultima_subida: Option<u32>,
    /// El día en que se pulió por primera vez. No se borra nunca: «estuvo pulida».
    pub pulida_el: Option<u32>,
    pub ultimo_tipo: Option<TipoReto>,
    /// Se falló marcando «Lo sé»: va la primera en el próximo repaso.
    pub urgente: bool,
    /// Los últimos resultados, del más antiguo al más reciente.
    pub historial: Vec<Apunte>,
}
json::campos! {
    Llave {
        caja, proximo_repaso, aciertos, fallos_seguidos, ultimo_dia_limpio, ultima_subida,
        pulida_el, ultimo_tipo; tipos_limpios, dias_limpios, urgente, historial
    }
}

/// Lo que ha cambiado en una llave al registrar una rueda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct CambioDeLlave {
    /// El primer acierto en ese concepto.
    pub tallada: bool,
    /// Pulida por primera vez.
    pub pulida: bool,
    /// Ha llegado a consolidada.
    pub consolidada: bool,
    /// Tenía óxido y se le ha quitado.
    pub desoxidada: Option<Oxido>,
}

impl Llave {
    /// Apunta cómo ha ido una rueda en la que este concepto era el principal.
    pub fn registrar(
        &mut self,
        como: Desenlace,
        tipo: TipoReto,
        hoy: u32,
        origen: Origen,
    ) -> CambioDeLlave {
        let antes = self.clone();
        self.ultimo_tipo = Some(tipo);
        match origen {
            // El contrarreloj mide soltura, no memoria: no mueve la llave.
            Origen::Contrarreloj => {
                if !como.es_acierto() {
                    self.adelantar(hoy);
                }
                return CambioDeLlave::default();
            }
            // Practicar mucho lo que aún no toca no engaña al calendario.
            Origen::Practica if !self.vencida(hoy) => {
                if !como.es_acierto() {
                    self.adelantar(hoy);
                    self.fallos_seguidos = self.fallos_seguidos.saturating_add(1);
                }
                return CambioDeLlave::default();
            }
            _ => {}
        }

        self.historial.push(Apunte { dia: hoy, como });
        if self.historial.len() > APUNTES {
            self.historial.remove(0);
        }
        if como.es_acierto() {
            self.aciertos = self.aciertos.saturating_add(1);
            self.fallos_seguidos = 0;
            self.urgente = false;
        } else {
            self.fallos_seguidos = self.fallos_seguidos.saturating_add(1);
        }
        self.mover(como, tipo, hoy);
        if self.pulida_del_todo() && self.pulida_el.is_none() {
            self.pulida_el = Some(hoy);
        }
        self.proximo_repaso = hoy
            + match como {
                // La variante vuelve en esta misma caja.
                Desenlace::Fallo => 0,
                // Decir «No lo sé» deja la cita para mañana, y acertar justo después no la retrasa.
                Desenlace::NoLoSe | Desenlace::TrasNoLoSe => 1,
                _ => self.intervalo(),
            };

        let oxido = antes.oxido(hoy);
        CambioDeLlave {
            tallada: antes.aciertos == 0 && self.aciertos > 0,
            pulida: antes.pulida_el.is_none() && self.pulida_el.is_some(),
            consolidada: antes.talla() != Talla::Consolidada && self.talla() == Talla::Consolidada,
            desoxidada: (como.es_acierto() && oxido != Oxido::Ninguno).then_some(oxido),
        }
    }

    /// Cambia de caja según el resultado.
    fn mover(&mut self, como: Desenlace, tipo: TipoReto, hoy: u32) {
        self.caja = match como {
            Desenlace::Limpio => {
                if !self.tipos_limpios.contains(&tipo) {
                    self.tipos_limpios.push(tipo);
                }
                if self.ultimo_dia_limpio != Some(hoy) {
                    self.ultimo_dia_limpio = Some(hoy);
                    self.dias_limpios += 1;
                }
                // Ajuste 1: hasta la caja 2 se puede subir el mismo día. Desde ahí, una vez al día:
                // tres aciertos en una tarde no demuestran que se recuerde dentro de una semana.
                if self.caja >= 2 && self.ultima_subida == Some(hoy) {
                    self.caja
                } else {
                    self.ultima_subida = Some(hoy);
                    (self.caja + 1).min(CAJA_MAS_ALTA)
                }
            }
            // Ajuste 2: acertar justo después de ver la explicación cuenta, pero no sube.
            Desenlace::ConDudas
            | Desenlace::ConEstetoscopio
            | Desenlace::TrasFallo
            | Desenlace::TrasNoLoSe => self.caja.max(1),
            Desenlace::ConRayosX | Desenlace::ConChuleta => self.caja.saturating_sub(1).max(1),
            // Ajuste 3: lo que se dominó se reaprende antes. No vuelve al principio.
            Desenlace::Fallo if self.caja >= CAJA_PULIDA => 2,
            Desenlace::Fallo => 1,
            // Decir la verdad nunca sale peor que adivinar (canon K86).
            Desenlace::NoLoSe if self.caja >= 3 => self.caja - 1,
            Desenlace::NoLoSe => self.caja.max(1),
        };
    }

    /// Apunta una rueda en la que este concepto era secundario. Un acierto lo sube igual; un fallo no
    /// lo baja, porque casi siempre es del principal: solo adelanta su repaso a mañana (canon K130).
    pub fn registrar_secundaria(
        &mut self,
        como: Desenlace,
        tipo: TipoReto,
        hoy: u32,
        origen: Origen,
    ) -> CambioDeLlave {
        if como.es_acierto() {
            self.registrar(como, tipo, hoy, origen)
        } else {
            self.adelantar(hoy);
            CambioDeLlave::default()
        }
    }

    fn adelantar(&mut self, hoy: u32) {
        if self.caja > 0 {
            self.proximo_repaso = self.proximo_repaso.min(hoy + 1);
        }
    }

    /// Da por sabido el concepto: es lo que hace aprobar la prueba de acceso de su parada.
    pub fn convalidar(&mut self, hoy: u32) {
        self.aciertos = self.aciertos.max(1);
        if self.caja < 2 {
            self.caja = 2;
            self.proximo_repaso = hoy + self.intervalo();
        }
    }

    /// Los días que pasan hasta el siguiente repaso, según su caja.
    pub fn intervalo(&self) -> u32 {
        INTERVALOS[usize::from(self.caja.min(CAJA_MAS_ALTA))]
    }

    /// ¿Toca ya? Lo que nunca se ha practicado también cuenta.
    pub fn vencida(&self, hoy: u32) -> bool {
        self.caja == 0 || self.proximo_repaso <= hoy
    }

    /// ¿Entra en el repaso de hoy?
    pub fn pide_repaso(&self, hoy: u32) -> bool {
        self.caja > 0 && self.proximo_repaso <= hoy
    }

    /// Días que han pasado desde que tocaba.
    pub fn retraso(&self, hoy: u32) -> u32 {
        match self.caja {
            0 => 0,
            _ => hoy.saturating_sub(self.proximo_repaso),
        }
    }

    /// Compara el retraso con el intervalo: tres días tarde es mucho para una llave que se repasa
    /// cada día y casi nada para una que se repasa cada mes.
    pub fn oxido(&self, hoy: u32) -> Oxido {
        let (retraso, intervalo) = (self.retraso(hoy), self.intervalo().max(1));
        if self.aciertos == 0 || retraso == 0 {
            Oxido::Ninguno
        } else if retraso <= intervalo {
            Oxido::Leve
        } else if retraso <= 2 * intervalo {
            Oxido::Medio
        } else {
            Oxido::Fuerte
        }
    }

    /// Caja 4 o más, con aciertos limpios en dos tipos de reto y en dos días distintos.
    fn pulida_del_todo(&self) -> bool {
        self.caja >= CAJA_PULIDA && self.tipos_limpios.len() >= 2 && self.dias_limpios >= 2
    }

    /// No se guarda: sale de los aciertos y de la caja. Por eso puede bajar de pulida a tallada.
    pub fn talla(&self) -> Talla {
        if self.aciertos == 0 {
            Talla::EnBruto
        } else if !self.pulida_del_todo() {
            Talla::Tallada
        } else if self.caja == CAJA_MAS_ALTA {
            Talla::Consolidada
        } else {
            Talla::Pulida
        }
    }

    /// Los dientes de la llave, de 0 a 3.
    pub fn dientes(&self) -> u8 {
        match self.talla() {
            Talla::EnBruto => 0,
            _ => self.caja.clamp(1, 3),
        }
    }
}

/// Las llaves que tocan hoy, en el orden en que se repasan: primero las falladas con seguridad, luego
/// las de cajas bajas y, a igualdad, las más retrasadas.
pub(crate) fn llaves_de_hoy<'a>(
    llaves: impl IntoIterator<Item = (&'a ConceptoId, &'a Llave)>,
    hoy: u32,
) -> Vec<&'a ConceptoId> {
    let mut tocan: Vec<_> = llaves
        .into_iter()
        .filter(|(_, llave)| llave.pide_repaso(hoy))
        .map(|(id, llave)| {
            (
                !llave.urgente,
                llave.caja,
                u32::MAX - llave.retraso(hoy),
                id,
            )
        })
        .collect();
    ordenar(&mut tocan);
    tocan.into_iter().map(|(.., id)| id).collect()
}

#[cfg(test)]
mod pruebas {
    use super::Desenlace::*;
    use super::Origen::*;
    use super::TipoReto::*;
    use super::*;

    /// Una llave con esta historia: (cómo, tipo de reto, día, dónde).
    fn llave(historia: &[(Desenlace, TipoReto, u32, Origen)]) -> Llave {
        let mut llave = Llave::default();
        for (como, tipo, dia, origen) in historia {
            llave.registrar(*como, *tipo, *dia, *origen);
        }
        llave
    }

    fn caja_y_repaso(llave: &Llave) -> (u8, u32) {
        (llave.caja, llave.proximo_repaso)
    }

    // Estas pruebas son las del apéndice A de `sistemas-de-juego.md`.

    #[test]
    fn el_camino_hasta_pulir_una_llave() {
        let mut c = llave(&[
            (Limpio, Compila, 0, Historia),
            (Limpio, PredecirSalida, 1, Repaso),
            (Limpio, Compila, 4, Repaso),
        ]);
        assert_eq!((c.talla(), c.dientes()), (Talla::Tallada, 3));
        let cambio = c.registrar(Limpio, ArreglarError, 11, Repaso);
        assert!(cambio.pulida && !cambio.tallada);
        assert_eq!(caja_y_repaso(&c), (4, 27));
        assert_eq!((c.talla(), c.pulida_el), (Talla::Pulida, Some(11)));
        assert!(c.registrar(Limpio, Compila, 27, Repaso).consolidada);
    }

    #[test]
    fn el_mismo_dia_se_llega_como_mucho_a_la_caja_2() {
        let c = llave(&[(Limpio, Compila, 0, Historia); 4]);
        assert_eq!(caja_y_repaso(&c), (2, 3));
    }

    #[test]
    fn lo_que_estuvo_pulido_no_vuelve_al_principio() {
        let mut c = llave(&[
            (Limpio, Compila, 0, Historia),
            (Limpio, Senalar, 1, Repaso),
            (Limpio, Compila, 4, Repaso),
            (Limpio, Compila, 11, Repaso),
        ]);
        c.registrar(Fallo, Compila, 30, Repaso);
        assert_eq!(caja_y_repaso(&c), (2, 30));
        assert_eq!((c.dientes(), c.pulida_el), (2, Some(11)));
    }

    #[test]
    fn no_lo_se_baja_una_y_un_fallo_vuelve_a_la_caja_1() {
        let mut c = llave(&[
            (Limpio, Compila, 0, Repaso),
            (Limpio, Compila, 1, Repaso),
            (Limpio, Compila, 4, Repaso),
        ]);
        c.registrar(NoLoSe, Compila, 11, Repaso);
        assert_eq!(caja_y_repaso(&c), (2, 12));
        c.registrar(Fallo, Compila, 11, Repaso);
        assert_eq!((c.caja, c.fallos_seguidos), (1, 2));
    }

    #[test]
    fn decir_no_lo_se_no_sale_peor_que_adivinar() {
        // Con una probabilidad de acierto de 1/3 o menos, adivinar no deja una caja media mejor.
        for caja in 2..=5u8 {
            let tras = |como| {
                let mut c = Llave {
                    caja,
                    ..Llave::default()
                };
                c.registrar(como, Compila, 9, Historia);
                f64::from(c.caja)
            };
            let adivinando = tras(Limpio) / 3.0 + tras(Fallo) * 2.0 / 3.0;
            assert!(adivinando <= tras(NoLoSe) + 1e-9, "caja {caja}");
        }
    }

    #[test]
    fn acertar_la_variante_tras_fallar_no_sube() {
        let c = llave(&[
            (Fallo, Compila, 2, Historia),
            (TrasFallo, Compila, 2, Historia),
        ]);
        assert_eq!((caja_y_repaso(&c), c.dientes()), ((1, 3), 1));
    }

    #[test]
    fn las_pistas_no_suben_y_las_fuertes_bajan_una() {
        for (como, caja) in [(ConEstetoscopio, 2), (ConRayosX, 1), (ConChuleta, 1)] {
            let mut c = llave(&[(Limpio, Compila, 0, Historia); 2]);
            c.registrar(como, Traza, 3, Repaso);
            assert_eq!(c.caja, caja, "{como:?}");
        }
    }

    #[test]
    fn practicar_lo_que_no_toca_no_sube_y_un_fallo_adelanta() {
        let mut c = llave(&[(Limpio, Compila, 0, Historia); 2]);
        c.registrar(Limpio, Traza, 1, Practica);
        assert_eq!(caja_y_repaso(&c), (2, 3));
        c.registrar(Fallo, Traza, 1, Practica);
        assert_eq!(caja_y_repaso(&c), (2, 2));
        // El día que toca, la práctica cuenta como cualquier rueda.
        c.registrar(Limpio, Traza, 2, Practica);
        assert_eq!(c.caja, 3);
    }

    #[test]
    fn un_fallo_no_baja_la_secundaria_pero_la_trae_manana() {
        let mut c = llave(&[
            (Limpio, Compila, 0, Historia),
            (Limpio, Compila, 0, Historia),
            (Limpio, PredecirSalida, 1, Repaso),
        ]);
        assert_eq!(caja_y_repaso(&c), (3, 8));
        c.registrar_secundaria(Fallo, PredecirSalida, 2, Historia);
        assert_eq!(caja_y_repaso(&c), (3, 3));
    }

    #[test]
    fn el_contrarreloj_no_toca_la_caja() {
        let mut c = llave(&[(Limpio, Compila, 0, Historia); 2]);
        c.registrar(Limpio, Compila, 1, Contrarreloj);
        c.registrar(Fallo, Compila, 1, Contrarreloj);
        assert_eq!(caja_y_repaso(&c), (2, 2));
    }

    #[test]
    fn el_oxido_crece_con_el_retraso_y_no_baja_la_caja() {
        let mut c = llave(&[(Limpio, Compila, 0, Historia), (Limpio, Compila, 1, Repaso)]);
        assert_eq!(caja_y_repaso(&c), (2, 4));
        let dias = [4, 5, 7, 8, 11, 400].map(|dia| c.oxido(dia));
        use Oxido::*;
        assert_eq!(dias, [Ninguno, Leve, Leve, Medio, Fuerte, Fuerte]);
        assert_eq!(c.caja, 2);
        // Un acierto se lo quita. Un fallo, no.
        assert_eq!(
            c.registrar(Fallo, Compila, 8, Repaso).desoxidada,
            None::<Oxido>
        );
        c.proximo_repaso = 4;
        assert!(
            c.registrar(TrasFallo, Compila, 8, Repaso)
                .desoxidada
                .is_some()
        );
    }

    #[test]
    fn el_repaso_empieza_por_lo_mas_fragil() {
        let id = |texto: &str| ConceptoId(texto.into());
        let de_caja = |caja, proximo_repaso, urgente| Llave {
            caja,
            proximo_repaso,
            urgente,
            ..Llave::default()
        };
        let llaves = [
            (id("a"), de_caja(2, 3, false)),
            (id("b"), de_caja(1, 9, false)),
            (id("c"), de_caja(1, 4, false)),
            (id("nueva"), Llave::default()),
            (id("aún no"), de_caja(1, 11, false)),
            (id("lo sabía"), de_caja(3, 10, true)),
        ];
        let orden = llaves_de_hoy(llaves.iter().map(|(id, l)| (id, l)), 10);
        let orden: Vec<&str> = orden.iter().map(|id| id.0.as_str()).collect();
        assert_eq!(orden, ["lo sabía", "c", "b", "a"]);
    }

    #[test]
    fn aprobar_la_prueba_de_acceso_deja_la_llave_en_la_caja_2() {
        let mut c = Llave::default();
        c.convalidar(5);
        assert_eq!((caja_y_repaso(&c), c.dientes()), ((2, 8), 2));
    }
}
