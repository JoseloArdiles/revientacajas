//! Lo que se cuenta: contadores para las insignias, el diario y el oficio.
//!
//! Aquí no se decide nada: las demás reglas apuntan lo que pasa y `logros` lo mide después.
//! [`Cuentas`] lleva lo de toda la partida y [`DiaJugado`], lo de un día. Los días más antiguos se
//! suman en uno solo, para que la partida guardada no crezca sin fin.
//!
//! **Rust que se ve aquí:** contar cosas con un mapa. `get_or_default` da el contador de una
//! medida, o uno a 0 si no lo había; con un `HashMap` sería `entry(medida).or_insert(0)`
//! (parada 10).

use crate::mapa::{Conjunto, Mapa};

use serde::Serialize;

use super::Partida;
use crate::acciones::{Evento, Exploracion, Lectura, Seguridad};
use crate::contenido::{CajaId, Catalogo, LogroId, Medida, Parada};
use crate::error::ErrorNucleo;
use crate::maquina::JugadaMaquina;
use crate::oficio::MotivoOficio;

/// Los días que se guardan con detalle. Los más antiguos se suman en un solo resumen.
const DIAS_CON_DETALLE: usize = 400;
/// Las respuestas marcadas que se recuerdan, para «¿Sabes lo que sabes?».
const MARCADAS: usize = 100;
/// Y las marcadas «Lo sé», para la insignia «Sé lo que sé».
const MARCADAS_LO_SE: usize = 40;

/// Los contadores de toda la partida. Cada [`Medida`] es un número o una lista de cosas distintas.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub(super) struct Cuentas {
    numeros: Mapa<Medida, u32>,
    listas: Mapa<Medida, Conjunto<String>>,
    /// Lo leído hoy que ya ha dado oficio, para no contarlo dos veces.
    leido_hoy: Conjunto<String>,
    dia_de_lo_leido: u32,
    /// Las últimas respuestas marcadas: qué se marcó y si estaba bien.
    pub marcadas: Vec<(Seguridad, bool)>,
    pub ventana_lo_se: Vec<bool>,
}
json::campos! { Cuentas { numeros, listas, leido_hoy, dia_de_lo_leido, marcadas, ventana_lo_se } }

impl Cuentas {
    pub fn sumar(&mut self, medida: Medida) {
        self.sumar_varios(medida, 1);
    }

    pub fn sumar_varios(&mut self, medida: Medida, cuantos: u32) {
        let numero = self.numeros.get_or_default(medida);
        *numero = numero.saturating_add(cuantos);
    }

    /// Para lo que no se va sumando, como la racha más larga: cambia el número entero.
    pub fn poner(&mut self, medida: Medida, valor: u32) {
        self.numeros.insert(medida, valor);
    }

    /// Añade una cosa a una lista. Si ya estaba, no cambia nada.
    pub fn anotar(&mut self, lista: Medida, cosa: impl Into<String>) {
        self.listas.get_or_default(lista).insert(cosa.into());
    }

    /// Lo que nunca se ha contado vale 0.
    pub fn numero(&self, medida: Medida) -> u32 {
        self.numeros.get(&medida).copied().unwrap_or(0)
    }

    pub fn lista(&self, medida: Medida) -> Option<&Conjunto<String>> {
        self.listas.get(&medida)
    }

    /// Apunta lo que se marcó en «¿Lo sabes?» y si estaba bien.
    pub fn marcar(&mut self, seguridad: Seguridad, bien: bool) {
        anadir_con_limite(&mut self.marcadas, (seguridad, bien), MARCADAS);
        if seguridad == Seguridad::LoSe {
            anadir_con_limite(&mut self.ventana_lo_se, bien, MARCADAS_LO_SE);
        }
    }

    /// Lo mismo no se lee dos veces en un día. Devuelve si es la primera.
    fn primera_vez_hoy(&mut self, que: &str, hoy: u32) -> bool {
        if self.dia_de_lo_leido != hoy {
            self.dia_de_lo_leido = hoy;
            self.leido_hoy.clear();
        }
        self.leido_hoy.insert(que.into())
    }
}

/// Añade al final y, si se pasa del límite, olvida el más antiguo.
pub(super) fn anadir_con_limite<T>(lista: &mut Vec<T>, cosa: T, limite: usize) {
    lista.push(cosa);
    if lista.len() > limite {
        lista.remove(0);
    }
}

/// Lo que pasó en un día jugado.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub(super) struct DiaJugado {
    pub dia: u32,
    pub minutos: u32,
    /// Ruedas alineadas.
    pub ruedas: u32,
    /// 1 si se alineó alguna. En el resumen de los días antiguos, cuántos días fueron.
    pub noches: u32,
    pub cajas: Vec<CajaId>,
    pub llaves_talladas: u32,
    pub llaves_pulidas: u32,
    pub llaves_desoxidadas: u32,
    pub repasos: u32,
    pub golpe_del_dia: bool,
    pub logros: Vec<LogroId>,
    pub botin_ganado: u32,
    pub botin_gastado: u32,
    pub oficio: u32,
    /// Por parada: ruedas jugadas y, de esas, las acertadas al primer intento y sin pistas.
    pub primeras: Mapa<Parada, (u32, u32)>,
    /// Ruedas con estetoscopio, con rayos X y con chuleta.
    pub pistas: [u32; 3],
    /// Repasos de llaves que llevaban una semana o más sin verse: jugados y acertados.
    pub retencion: (u32, u32),
}
json::campos! {
    DiaJugado por_defecto {
        dia, minutos, ruedas, noches, cajas, llaves_talladas, llaves_pulidas, llaves_desoxidadas,
        repasos, golpe_del_dia, logros, botin_ganado, botin_gastado, oficio, primeras, pistas,
        retencion
    }
}

impl DiaJugado {
    /// Suma otro día a este. El día que queda es el más reciente.
    fn sumar(&mut self, otro: DiaJugado) {
        self.dia = self.dia.max(otro.dia);
        self.minutos += otro.minutos;
        self.ruedas += otro.ruedas;
        self.noches += otro.noches;
        self.llaves_talladas += otro.llaves_talladas;
        self.llaves_pulidas += otro.llaves_pulidas;
        self.llaves_desoxidadas += otro.llaves_desoxidadas;
        self.repasos += otro.repasos;
        self.botin_ganado += otro.botin_ganado;
        self.botin_gastado += otro.botin_gastado;
        self.oficio += otro.oficio;
        for (parada, (jugadas, bien)) in otro.primeras {
            let suma = self.primeras.get_or_default(parada);
            *suma = (suma.0 + jugadas, suma.1 + bien);
        }
        for (suma, mas) in self.pistas.iter_mut().zip(otro.pistas) {
            *suma += mas;
        }
        self.retencion.0 += otro.retencion.0;
        self.retencion.1 += otro.retencion.1;
    }
}

/// El oficio de una acción se cuenta junto: un solo evento por cada motivo.
pub(super) fn juntar_oficio(eventos: Vec<Evento>) -> Vec<Evento> {
    let mut juntos: Vec<Evento> = Vec::with_capacity(eventos.len());
    for evento in eventos {
        if let Evento::OficioSube { puntos, motivo } = &evento
            && let Some(suma) = juntos.iter_mut().find_map(|e| match e {
                Evento::OficioSube {
                    puntos: suma,
                    motivo: otro,
                } if otro == motivo => Some(suma),
                _ => None,
            })
        {
            *suma += puntos;
        } else {
            juntos.push(evento);
        }
    }
    juntos
}

impl Partida {
    /// La página de hoy en el diario. La crea si no está.
    pub(super) fn hoy(&mut self) -> &mut DiaJugado {
        let dia = self.dia();
        if self.diario.last().is_none_or(|d| d.dia != dia) {
            self.diario.push(DiaJugado {
                dia,
                ..DiaJugado::default()
            });
            if self.diario.len() > DIAS_CON_DETALLE {
                // El primero es el resumen de todo lo anterior: ahí se suma el día que sobra.
                let antiguo = self.diario.remove(1);
                self.diario[0].sumar(antiguo);
            }
        }
        self.diario.last_mut().expect("se acaba de añadir")
    }

    pub(super) fn ganar_oficio(
        &mut self,
        motivo: MotivoOficio,
        puntos: u32,
        eventos: &mut Vec<Evento>,
    ) -> u32 {
        let hoy = self.dia();
        let puntos = self.oficio.sumar(motivo, puntos, hoy);
        if puntos > 0 {
            self.hoy().oficio += puntos;
            eventos.push(Evento::OficioSube { puntos, motivo });
        }
        puntos
    }

    pub(super) fn cobrar(&mut self, monedas: u32, prima: u32, eventos: &mut Vec<Evento>) {
        if monedas + prima > 0 {
            self.economia.ganar(monedas + prima);
            self.hoy().botin_ganado += monedas + prima;
            eventos.push(Evento::BotinCobrado { monedas, prima });
        }
    }

    pub(super) fn gastar(&mut self, precio: u32) -> Result<(), ErrorNucleo> {
        self.economia.pagar(precio)?;
        self.hoy().botin_gastado += precio;
        Ok(())
    }

    /// Apunta algo que se ha leído. Da un poco de oficio, con tope diario y sin contar dos veces lo
    /// mismo en un día.
    pub(super) fn leer(&mut self, lectura: Lectura) -> Result<Vec<Evento>, ErrorNucleo> {
        use Medida as M;
        let mut eventos = Vec::new();
        let hoy = self.dia();
        let cuentas = &mut self.cuentas;
        // Lo que se ha leído, para no repetirlo, y el oficio que da.
        let (que, puntos) = match lectura {
            Lectura::Ficha { reto } => {
                let que = format!("ficha {}", reto.0);
                self.leida_la_ficha(&reto);
                if self.cuentas.primera_vez_hoy(&que, hoy) {
                    self.cuentas.sumar(M::FichasLeidas);
                    self.ganar_oficio(MotivoOficio::Lectura, 3, &mut eventos);
                }
                return Ok(eventos);
            }
            Lectura::MensajeOriginal { codigo } => {
                cuentas.sumar(M::MensajesOriginalesLeidos);
                let que = format!("mensaje {codigo}");
                cuentas.anotar(M::CodigosOriginales, codigo);
                (que, 2)
            }
            Lectura::Lamina {
                guion,
                entera,
                pasos_atras,
                desde_cuaderno,
            } => {
                cuentas.sumar_varios(M::PasosAtras, u32::from(pasos_atras));
                if desde_cuaderno {
                    cuentas.anotar(M::LaminasCuaderno, guion.clone());
                }
                if !entera {
                    return Ok(eventos);
                }
                let que = format!("lámina {guion}");
                cuentas.anotar(M::GuionesCompletos, guion);
                (que, 3)
            }
            Lectura::Libro { seccion } => {
                let que = format!("libro {seccion}");
                cuentas.anotar(M::LibroSecciones, seccion);
                (que, 2)
            }
            Lectura::Glosario { termino } => {
                cuentas.anotar(M::GlosarioTerminos, termino);
                return Ok(eventos);
            }
            Lectura::Cuaderno { concepto } => {
                cuentas.anotar(M::CuadernoApuntesLeidos, concepto.0);
                return Ok(eventos);
            }
            Lectura::Distractor { reto } => {
                if cuentas.primera_vez_hoy(&format!("distractor {}", reto.0), hoy) {
                    cuentas.sumar(M::DistractoresExplorados);
                }
                return Ok(eventos);
            }
            Lectura::OtrosArreglos { reto } => {
                if cuentas.primera_vez_hoy(&format!("arreglos {}", reto.0), hoy) {
                    cuentas.sumar(M::OtrosArreglosVistos);
                }
                return Ok(eventos);
            }
            Lectura::ExplicacionLarga { codigo } => {
                cuentas.anotar(M::ExplicacionesLargas, codigo);
                return Ok(eventos);
            }
            Lectura::Aviso { codigo } => {
                if cuentas.primera_vez_hoy(&format!("aviso {codigo}"), hoy) {
                    cuentas.sumar(M::AvisosLeidos);
                }
                return Ok(eventos);
            }
            Lectura::PlanDelJefe { parada } => {
                cuentas.anotar(M::PlanesVistos, nombre_de(parada));
                return Ok(eventos);
            }
            Lectura::CuadernoDelJefe => {
                cuentas.anotar(M::Exploraciones, "cuaderno_del_jefe");
                return Ok(eventos);
            }
            Lectura::FuncionNucleo { funcion } => {
                cuentas.anotar(M::FuncionesNucleoVistas, funcion);
                return Ok(eventos);
            }
        };
        if cuentas.primera_vez_hoy(&que, hoy) {
            self.ganar_oficio(MotivoOficio::Lectura, puntos, &mut eventos);
        }
        Ok(eventos)
    }

    pub(super) fn explorar(
        &mut self,
        catalogo: &Catalogo,
        cosa: Exploracion,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        use Medida as M;
        let cuentas = &mut self.cuentas;
        match cosa {
            Exploracion::VistaCiudad => cuentas.anotar(M::Exploraciones, "vista_ciudad"),
            Exploracion::Playground { .. } => cuentas.anotar(M::Exploraciones, "playground"),
            Exploracion::CreditosCompletos => cuentas.anotar(M::Exploraciones, "creditos"),
            Exploracion::DialAlCero => cuentas.anotar(M::Exploraciones, "dial_al_cero"),
            Exploracion::ToqueFerro => {
                self.sesion.toques_ferro = self.sesion.toques_ferro.saturating_add(1);
                let seguidos = u32::from(self.sesion.toques_ferro);
                if seguidos > cuentas.numero(M::ToquesFerroSeguidos) {
                    cuentas.poner(M::ToquesFerroSeguidos, seguidos);
                }
                return Ok(Vec::new());
            }
            Exploracion::PistaDelGiro { numero } => self.mirar_pista(catalogo, numero)?,
            Exploracion::Escena { escena } => self.ver_escena(catalogo, escena)?,
            Exploracion::ModoDeColor { noche } => {
                self.sesion.modo_color = Some(if noche { "noche" } else { "dia" }.into());
            }
            Exploracion::PlanSinChuleta { parada } => {
                cuentas.anotar(M::PlanesSinChuleta, nombre_de(parada));
            }
        }
        Ok(Vec::new())
    }

    pub(super) fn jugar_en_la_maquina(
        &mut self,
        jugada: JugadaMaquina,
    ) -> Result<Vec<Evento>, ErrorNucleo> {
        let eventos = self.maquina.jugar(jugada, &mut self.azar)?;
        self.cuentas.anotar(Medida::Exploraciones, "clasico");
        for evento in &eventos {
            if let Evento::NocheClasicaTerminada { rango, .. } = evento {
                self.cuentas.sumar(Medida::NochesClasicas);
                if *rango == 4 {
                    self.cuentas.sumar(Medida::LeyendasClasicas);
                }
            }
        }
        Ok(eventos)
    }
}

/// Una parada como texto, para las listas: `"5"` o `"banco"`.
pub(super) fn nombre_de(parada: Parada) -> String {
    match parada {
        Parada::Numero(numero) => numero.to_string(),
        Parada::Banco => "banco".into(),
    }
}
