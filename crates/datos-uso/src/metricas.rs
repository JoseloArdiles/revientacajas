//! Las cuentas que se hacen con los hechos: qué reto es demasiado difícil, qué opción no tienta a nadie,
//! dónde se abandona (plan 2.10.3 y 7.6.8).
//!
//! Son **las mismas** para las dos fuentes, el diario de tus sesiones de prueba y los datos de uso: si
//! discrepan, es por lo que ha pasado, no por cómo se cuenta. Lo que cambia es con cuántos casos se
//! empieza a decir algo ([`Minimos`]).
//!
//! Aquí no se decide nada: un aviso dice qué mirar, y un reto no se toca hasta cruzarlo con lo que se ha
//! visto jugando (R61).

use crate::hechos::*;
use crate::ids::{IdReto, VersionJuego};
use crate::valores::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Una sesión, sin su número: para contar no hace falta saber cuál es.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sesion {
    pub plataforma: Plataforma,
    pub juego: VersionJuego,
    /// H01, que en la base va en la fila de la sesión.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inicio: Option<Inicio>,
    /// Los demás, en su orden.
    pub hechos: Vec<HechoEnSesion>,
}

/// Con cuántos casos se empieza a decir algo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Minimos {
    /// Ruedas de un reto, para el acierto y para el tiempo.
    pub ruedas: u32,
    /// Sesiones con un reto, para la discriminación.
    pub sesiones: u32,
    /// Respuestas malas a un reto, para el reparto de sus opciones.
    pub malas: u32,
    /// Respuestas que nadie conocía, en un reto.
    pub desconocidas: u32,
    /// Lo que tiene que haber detrás de cualquier cifra que se escriba.
    pub celda: u32,
}

impl Minimos {
    /// Los de los datos de uso (2.10.3): solo comparte quien quiere, y con pocos casos se vería a cada
    /// persona.
    pub const DATOS_DE_USO: Minimos = Minimos {
        ruedas: 30,
        sesiones: 30,
        malas: 50,
        desconocidas: 3,
        celda: 10,
    };
    /// Los de tu propio diario: es tuyo y cada rueda dice algo. La discriminación y el reparto de las
    /// opciones no se pueden medir con una sola persona.
    pub const UNA_PERSONA: Minimos = Minimos {
        ruedas: 1,
        sesiones: u32::MAX,
        malas: u32::MAX,
        desconocidas: 1,
        celda: 1,
    };
}

/// `cuantas` de `total`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Cuenta {
    pub cuantas: u32,
    pub total: u32,
}

impl Cuenta {
    fn sumar(&mut self, si: bool) {
        self.total += 1;
        self.cuantas += u32::from(si);
    }

    /// De 0 a 1. `None` sin ningún caso.
    pub fn parte(self) -> Option<f64> {
        (self.total > 0).then(|| f64::from(self.cuantas) / f64::from(self.total))
    }
}

/// Lo que hay que mirar en un reto (umbrales de 2.10.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aviso {
    /// Lo acierta a la primera menos del 30 %.
    MuyDificil,
    /// Un N2 o un N3 que acierta a la primera más del 95 %.
    DemasiadoFacil,
    /// Quien lo acierta suele fallar lo demás.
    Defectuoso,
    /// Se tarda más del triple que en los de su tipo y nivel.
    Lento,
    /// Llegan respuestas que nadie conocía: puede que alguna valga.
    RespuestaPorAnadir,
}

const MUY_DIFICIL: f64 = 0.30;
const DEMASIADO_FACIL: f64 = 0.95;
const VECES_MAS_LENTO: u32 = 3;
/// Un distractor que se elige menos que esto no tienta a nadie.
const DISTRACTOR_FLOJO: f64 = 0.03;

/// Un reto, en una de sus revisiones: al cambiar la respuesta, la cuenta empieza de nuevo.
#[derive(Debug, Clone, PartialEq)]
pub struct DelReto {
    pub reto: IdReto,
    pub revision: u16,
    pub tipo: TipoReto,
    pub nivel: Nivel,
    /// Aciertos la primera vez que se ve, sin pistas y sin contar la práctica.
    pub primeras: Cuenta,
    pub veces: u32,
    /// La mediana, en segundos.
    pub segundos: Option<u32>,
    /// Entre -1 y 1. Negativa: quien lo acierta suele fallar lo demás de su parada.
    pub discriminacion: Option<f64>,
    /// Cuántas respuestas malas traen lo que se eligió, y cuántas veces salió cada elección.
    pub malas: u32,
    pub elecciones: BTreeMap<Vec<u8>, u32>,
    pub malentendidos: BTreeMap<String, u32>,
    pub desconocidas: u32,
    pub avisos: Vec<Aviso>,
}

impl DelReto {
    /// De estas opciones equivocadas, las que casi nadie elige. Vacía si faltan respuestas para saberlo.
    pub fn distractores_flojos<'a>(
        &self,
        equivocadas: &'a [Vec<u8>],
        minimos: Minimos,
    ) -> Vec<&'a Vec<u8>> {
        if self.malas < minimos.malas {
            return Vec::new();
        }
        let parte = |e: &Vec<u8>| f64::from(self.elecciones.get(e).copied().unwrap_or(0));
        let floja = |e: &&Vec<u8>| parte(e) / f64::from(self.malas) < DISTRACTOR_FLOJO;
        equivocadas.iter().filter(floja).collect()
    }
}

/// Una caja o un sitio sin caja (un repaso, una prueba de acceso...).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeCaja {
    /// Las que se abrieron, de las que se empezaron.
    pub abiertas: Cuenta,
    /// Ruedas con alguna pista, de las que se jugaron.
    pub con_pista: Cuenta,
    pub alarmas: u32,
    pub segundos: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeParada {
    pub primeras: Cuenta,
    /// El plan del Jefe: las veces que se saltó y lo que se tardó en leerlo.
    pub plan_saltado: Cuenta,
    pub plan_segundos: Option<u32>,
    /// Las preguntas de antes de jugar.
    pub plan_preguntas: Cuenta,
    /// Cuándo se termina, contando desde que empezó la partida.
    pub terminada: BTreeMap<&'static str, u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DelTaller {
    pub resueltos: Cuenta,
    pub compilaciones: Option<u32>,
    pub errores: BTreeMap<String, u32>,
    /// Lo cortó un límite de tiempo, de memoria o de salida.
    pub cortados: u32,
}

/// Todo lo que se puede contar con unas sesiones.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Informe {
    pub sesiones: u32,
    /// Las que no puede haber jugado nadie: no cuentan para nada.
    pub descartadas: u32,
    pub hechos: u32,
    pub por_plataforma: BTreeMap<&'static str, u32>,
    /// La mediana, en segundos.
    pub duracion: Option<u32>,
    pub arranque_ms: Option<u32>,
    pub retos: Vec<DelReto>,
    /// La mediana de cada tipo y nivel, en segundos.
    pub tiempos: BTreeMap<(&'static str, &'static str), u32>,
    pub paradas: BTreeMap<u8, DeParada>,
    pub cajas: BTreeMap<String, DeCaja>,
    /// Pasos vistos de cada lámina, de los que tiene.
    pub laminas: BTreeMap<String, Cuenta>,
    /// Tras un fallo, las fichas del Escribano que se leyeron, y las que se cerraron en menos de 3 s.
    pub fichas_tras_fallo: Cuenta,
    pub fichas_de_un_vistazo: Cuenta,
    /// Sesiones en las que se probó al azar.
    pub con_tanteo: Cuenta,
    /// Sesiones de antes del Puerto en las que se usó «No lo sé todavía».
    pub con_no_lo_se: Cuenta,
    /// Sesiones que acabaron después de una alarma general.
    pub acaban_en_alarma: Cuenta,
    /// Sesiones de partidas que ya se habían jugado otro día.
    pub vuelven: Cuenta,
    /// Aciertos en el repaso después de una semana o más.
    pub retencion: Cuenta,
    pub repasos_a_medias: Cuenta,
    /// Aciertos a la primera escribiendo, en las paradas 1 y 2.
    pub escribiendo: Cuenta,
    /// Lo que se marca antes de responder y si luego estaba bien.
    pub seguridad: BTreeMap<&'static str, Cuenta>,
    /// Las ayudas que se aceptaron, de las que se ofrecieron.
    pub ayudas: BTreeMap<&'static str, Cuenta>,
    /// Con cuántos minutos de partida se compra, y cuántas veces quedaban 3000 monedas o más.
    pub compras: BTreeMap<&'static str, u32>,
    pub con_monedas_de_sobra: Cuenta,
    pub insignias: BTreeMap<String, u32>,
    pub ajustes: BTreeMap<String, u32>,
    pub taller: BTreeMap<String, DelTaller>,
    /// Los errores del sistema, por versión del juego.
    pub errores: BTreeMap<(String, String), u32>,
}

/// Lo que se junta de cada reto antes de sacar sus cifras.
struct Suma {
    datos: DelReto,
    tiempos: Vec<u32>,
    /// Por sesión: si se acertó a la primera y qué parte se acertó de lo demás de su parada.
    parejas: Vec<(f64, f64)>,
}

/// Hace todas las cuentas.
pub fn calcular(sesiones: &[Sesion], minimos: Minimos) -> Informe {
    let mut informe = Informe::default();
    let mut retos: BTreeMap<(String, u16), Suma> = BTreeMap::new();
    let mut listas = Listas::default();
    for sesion in sesiones {
        if imposible(sesion) {
            informe.descartadas += 1;
            continue;
        }
        una_sesion(sesion, &mut informe, &mut retos, &mut listas);
    }
    listas.repartir(&mut informe);
    informe.retos = retos
        .into_values()
        .map(|s| cerrar_reto(s, &informe.tiempos, minimos))
        .collect();
    informe
}

/// Los valores de los que se saca una mediana.
#[derive(Default)]
struct Listas {
    duracion: Vec<u32>,
    arranque: Vec<u32>,
    tiempos: BTreeMap<(&'static str, &'static str), Vec<u32>>,
    cajas: BTreeMap<String, Vec<u32>>,
    planes: BTreeMap<u8, Vec<u32>>,
    compilaciones: BTreeMap<String, Vec<u32>>,
}

impl Listas {
    fn repartir(self, informe: &mut Informe) {
        informe.duracion = mediana(self.duracion);
        informe.arranque_ms = mediana(self.arranque);
        let con_mediana = |(clave, lista)| Some((clave, mediana(lista)?));
        informe.tiempos = self.tiempos.into_iter().filter_map(con_mediana).collect();
        for (caja, lista) in self.cajas {
            informe.cajas.entry(caja).or_default().segundos = mediana(lista);
        }
        for (parada, lista) in self.planes {
            informe.paradas.entry(parada).or_default().plan_segundos = mediana(lista);
        }
        for (reto, lista) in self.compilaciones {
            informe.taller.entry(reto).or_default().compilaciones = mediana(lista);
        }
    }
}

fn una_sesion(
    sesion: &Sesion,
    informe: &mut Informe,
    retos: &mut BTreeMap<(String, u16), Suma>,
    listas: &mut Listas,
) {
    informe.sesiones += 1;
    informe.hechos += sesion.hechos.len() as u32 + u32::from(sesion.inicio.is_some());
    *informe
        .por_plataforma
        .entry(sesion.plataforma.como_str())
        .or_default() += 1;
    if let Some(inicio) = &sesion.inicio {
        informe.vuelven.sumar(inicio.ausencia != Ausencia::Primera);
    }
    let ultimo = sesion.hechos.last().map_or(0, |h| h.t.valor());
    listas.duracion.push(ultimo);

    let mut sitio = Sitio::default();
    let mut ruedas: BTreeMap<u32, &Rueda> = BTreeMap::new();
    // Las que se ven por primera vez, con su parada.
    let mut primeras: Vec<(u8, (String, u16), bool)> = Vec::new();
    let (mut tanteo, mut no_lo_se, mut antes_del_puerto) = (false, false, false);
    let (mut alarma, mut hubo_ruedas, mut repaso_abierto) = (false, false, false);
    for h in &sesion.hechos {
        match &h.hecho {
            Hecho::Inicio(_) => {}
            Hecho::PlanDelJefe(plan) => {
                if let Some(parada) = numero(plan.parada) {
                    let suya = informe.paradas.entry(parada).or_default();
                    suya.plan_saltado.sumar(plan.saltado);
                    suya.plan_preguntas.cuantas += u32::from(plan.micro_acertadas.valor());
                    suya.plan_preguntas.total += u32::from(plan.micro_total.valor());
                    if !plan.saltado {
                        let lista = listas.planes.entry(parada).or_default();
                        lista.push(plan.tiempo_s.valor());
                    }
                }
            }
            Hecho::CajaEmpieza(empieza) => {
                let caja = empieza.caja.as_ref().map(|c| c.como_str().to_owned());
                sitio = Sitio {
                    nombre: caja.unwrap_or_else(|| empieza.contexto.como_str().to_owned()),
                    practica: es_practica(empieza.contexto),
                };
            }
            Hecho::Rueda(rueda) => {
                hubo_ruedas = true;
                alarma = false;
                tanteo |= rueda.tanteo;
                no_lo_se |= rueda.resultado == ResultadoRueda::NoLoSe;
                antes_del_puerto |= parada_de(&rueda.reto).is_some_and(|p| p < 5);
                ruedas.insert(h.n, rueda);
                let clave = una_rueda(rueda, &sitio, informe, retos, listas);
                if let (Some((bien, clave)), Some(parada)) = (clave, parada_de(&rueda.reto)) {
                    primeras.push((parada, clave, bien));
                }
            }
            Hecho::Explicacion(explicacion) => {
                let fallo = ruedas
                    .get(&explicacion.rueda)
                    .is_some_and(|r| r.resultado == ResultadoRueda::Fallo);
                // La ficha solo sale si el programa no compila: sin ella no hay nada que leer ni que cerrar.
                if let (true, Some(ficha)) = (fallo, &explicacion.ficha) {
                    let leida = *ficha == Ficha::Leida;
                    informe.fichas_tras_fallo.sumar(leida);
                    let de_un_vistazo = explicacion.ficha_s.valor() == 0;
                    informe.fichas_de_un_vistazo.sumar(de_un_vistazo);
                }
                if let Some(guion) = &explicacion.guion {
                    let (vistos, total) = (explicacion.pasos_vistos, explicacion.pasos_total);
                    informe.sumar_lamina(guion.como_str(), vistos.valor(), total.valor());
                }
            }
            Hecho::Lamina(l) => {
                informe.sumar_lamina(
                    l.guion.como_str(),
                    l.pasos_vistos.valor(),
                    l.pasos_total.valor(),
                );
            }
            Hecho::Alarma(a) => alarma |= a.general,
            Hecho::Ayuda(ayuda) => {
                let suya = informe.ayudas.entry(ayuda.clase.como_str()).or_default();
                suya.sumar(ayuda.aceptada);
            }
            Hecho::CajaTermina(termina) => {
                let caja = informe.cajas.entry(sitio.nombre.clone()).or_default();
                caja.abiertas.sumar(termina.abierta);
                caja.alarmas += u32::from(termina.alarmas.valor());
                if termina.abierta {
                    let lista = listas.cajas.entry(sitio.nombre.clone()).or_default();
                    lista.push(termina.tiempo_s.valor());
                }
            }
            Hecho::DistritoTermina(d) => {
                if let Some(parada) = numero(d.parada) {
                    let suya = informe.paradas.entry(parada).or_default();
                    *suya.terminada.entry(d.antiguedad.como_str()).or_default() += 1;
                }
            }
            Hecho::Compra(c) => {
                *informe
                    .compras
                    .entry(c.minutos_partida.como_str())
                    .or_default() += 1;
                let de_sobra = c.monedas_tras == TramoMonedas::Mas3000;
                informe.con_monedas_de_sobra.sumar(de_sobra);
            }
            Hecho::Insignia(i) => {
                *informe
                    .insignias
                    .entry(i.logro.como_str().to_owned())
                    .or_default() += 1;
            }
            Hecho::AjusteDeJuego(ajuste) => {
                *informe.ajustes.entry(decir_ajuste(ajuste)).or_default() += 1;
            }
            Hecho::Repaso(r) => match r.fase {
                FaseRepaso::Empieza => {
                    if repaso_abierto {
                        informe.repasos_a_medias.sumar(true);
                    }
                    repaso_abierto = true;
                }
                FaseRepaso::Termina => {
                    informe.repasos_a_medias.sumar(false);
                    repaso_abierto = false;
                }
            },
            Hecho::Taller(taller) => un_reto_del_taller(taller, informe, listas),
            Hecho::Error(e) => {
                let clave = (e.error.to_string(), sesion.juego.to_string());
                *informe.errores.entry(clave).or_default() += 1;
            }
            Hecho::Arranque(a) => listas.arranque.push(a.primera_pantalla_ms.valor()),
        }
    }
    if repaso_abierto {
        informe.repasos_a_medias.sumar(true);
    }
    if hubo_ruedas {
        informe.con_tanteo.sumar(tanteo);
        informe.acaban_en_alarma.sumar(alarma);
    }
    if antes_del_puerto {
        informe.con_no_lo_se.sumar(no_lo_se);
    }
    comparar(&primeras, retos);
}

#[derive(Default)]
struct Sitio {
    /// La caja o, si no es una, qué era: `repaso`.
    nombre: String,
    practica: bool,
}

/// Apunta una rueda. Si es de las que miden el reto, devuelve si se acertó y de qué reto era.
fn una_rueda(
    rueda: &Rueda,
    sitio: &Sitio,
    informe: &mut Informe,
    retos: &mut BTreeMap<(String, u16), Suma>,
    listas: &mut Listas,
) -> Option<(bool, (String, u16))> {
    let bien = rueda.resultado == ResultadoRueda::Acierto;
    let clave = (rueda.reto.to_string(), rueda.revision.valor());
    let suma = retos.entry(clave.clone()).or_insert_with(|| Suma {
        datos: DelReto {
            reto: rueda.reto.clone(),
            revision: rueda.revision.valor(),
            tipo: rueda.tipo_reto,
            nivel: rueda.nivel,
            primeras: Cuenta::default(),
            veces: 0,
            segundos: None,
            discriminacion: None,
            malas: 0,
            elecciones: BTreeMap::new(),
            malentendidos: BTreeMap::new(),
            desconocidas: 0,
            avisos: Vec::new(),
        },
        tiempos: Vec::new(),
        parejas: Vec::new(),
    });
    suma.datos.veces += 1;
    let mala = matches!(
        rueda.resultado,
        ResultadoRueda::Fallo | ResultadoRueda::Casi
    );
    if mala && let Some(eleccion) = &rueda.eleccion {
        let elegida = eleccion.indices().to_vec();
        suma.datos.malas += 1;
        *suma.datos.elecciones.entry(elegida).or_default() += 1;
    }
    if let Some(idea) = &rueda.malentendido {
        let veces = suma.datos.malentendidos.entry(idea.to_string());
        *veces.or_default() += 1;
    }
    let desconocida = rueda.resultado == ResultadoRueda::Desconocida;
    suma.datos.desconocidas += u32::from(desconocida);
    // Con «No lo sé todavía» no se responde: ese tiempo no dice lo que cuesta el reto.
    if rueda.resultado != ResultadoRueda::NoLoSe {
        suma.tiempos.push(rueda.tiempo_s.valor());
        let clave = (rueda.tipo_reto.como_str(), rueda.nivel.como_str());
        let lista = listas.tiempos.entry(clave).or_default();
        lista.push(rueda.tiempo_s.valor());
    }

    let caja = informe.cajas.entry(sitio.nombre.clone()).or_default();
    caja.con_pista.sumar(rueda.pista.valor() > 0);
    if let Some(seguridad) = rueda.seguridad {
        let suya = informe.seguridad.entry(seguridad.como_str()).or_default();
        suya.sumar(bien);
    }
    let hace_una_semana = matches!(
        rueda.intervalo,
        Some(Intervalo::SieteTrece | Intervalo::CatorceVeintinueve | Intervalo::TreintaMas)
    );
    if hace_una_semana {
        informe.retencion.sumar(bien);
    }

    // Lo que mide el reto: la primera vez, sin ayuda, jugando de verdad y con una respuesta que se sabe
    // si vale.
    let mide = rueda.vez.valor() == 1 && rueda.pista.valor() == 0;
    if !mide || sitio.practica || desconocida {
        return None;
    }
    suma.datos.primeras.sumar(bien);
    let parada = parada_de(&rueda.reto);
    if let Some(parada) = parada {
        let suya = informe.paradas.entry(parada).or_default();
        suya.primeras.sumar(bien);
    }
    let escribe =
        rueda.tipo_reto == TipoReto::T13 || rueda.modo_respuesta == Some(ModoRespuesta::Teclado);
    if escribe && matches!(parada, Some(1 | 2)) {
        informe.escribiendo.sumar(bien);
    }
    Some((bien, clave))
}

fn un_reto_del_taller(taller: &Taller, informe: &mut Informe, listas: &mut Listas) {
    let reto = taller.reto.to_string();
    let suyo = informe.taller.entry(reto.clone()).or_default();
    suyo.resueltos
        .sumar(taller.resultado == ResultadoTaller::Resuelto);
    suyo.cortados += u32::from(!matches!(
        taller.resultado,
        ResultadoTaller::Resuelto | ResultadoTaller::Dejado
    ));
    for codigo in taller.errores.codigos() {
        *suyo.errores.entry(codigo.to_string()).or_default() += 1;
    }
    let lista = listas.compilaciones.entry(reto).or_default();
    lista.push(u32::from(taller.compilaciones.valor()));
}

/// Para la discriminación: cada reto, contra lo demás de su parada en la misma sesión.
fn comparar(primeras: &[(u8, (String, u16), bool)], retos: &mut BTreeMap<(String, u16), Suma>) {
    for (i, (parada, clave, bien)) in primeras.iter().enumerate() {
        let mut otras = Cuenta::default();
        for (j, (otra, _, suya)) in primeras.iter().enumerate() {
            if i != j && otra == parada {
                otras.sumar(*suya);
            }
        }
        // Con una sola rueda más no se sabe si domina la parada.
        if otras.total >= 2
            && let (Some(parte), Some(suma)) = (otras.parte(), retos.get_mut(clave))
        {
            suma.parejas.push((f64::from(u8::from(*bien)), parte));
        }
    }
}

fn cerrar_reto(
    suma: Suma,
    tiempos: &BTreeMap<(&'static str, &'static str), u32>,
    minimos: Minimos,
) -> DelReto {
    let mut reto = suma.datos;
    let con_tiempo = suma.tiempos.len() as u32;
    reto.segundos = mediana(suma.tiempos);
    if suma.parejas.len() as u64 >= u64::from(minimos.sesiones) {
        reto.discriminacion = correlacion(&suma.parejas);
    }
    let mut avisar = |si: bool, aviso: Aviso| {
        if si {
            reto.avisos.push(aviso);
        }
    };
    if let Some(p) = reto
        .primeras
        .parte()
        .filter(|_| reto.primeras.total >= minimos.ruedas)
    {
        avisar(p < MUY_DIFICIL, Aviso::MuyDificil);
        let alto = matches!(reto.nivel, Nivel::N2 | Nivel::N3);
        avisar(alto && p > DEMASIADO_FACIL, Aviso::DemasiadoFacil);
    }
    let negativa = reto.discriminacion.is_some_and(|d| d < 0.0);
    avisar(negativa, Aviso::Defectuoso);
    let de_los_suyos = tiempos.get(&(reto.tipo.como_str(), reto.nivel.como_str()));
    if let (Some(suyo), Some(normal)) = (reto.segundos, de_los_suyos) {
        let lento = con_tiempo >= minimos.ruedas && suyo > normal * VECES_MAS_LENTO;
        avisar(lento, Aviso::Lento);
    }
    let varias = reto.desconocidas >= minimos.desconocidas;
    avisar(varias, Aviso::RespuestaPorAnadir);
    reto
}

impl Informe {
    fn sumar_lamina(&mut self, guion: &str, vistos: u16, total: u16) {
        let suya = self.laminas.entry(guion.to_owned()).or_default();
        suya.cuantas += u32::from(vistos);
        suya.total += u32::from(total);
    }
}

/// Una sesión que nadie puede haber jugado: muchas ruedas en un minuto, o los retos más difíciles
/// acertados sin tiempo de leerlos. Así, un envío inventado no engaña a la calibración (R58).
fn imposible(sesion: &Sesion) -> bool {
    const RUEDAS_POR_MINUTO: usize = 30;
    const AL_INSTANTE: usize = 3;
    let ruedas: Vec<(u32, &Rueda)> = sesion
        .hechos
        .iter()
        .filter_map(|h| match &h.hecho {
            Hecho::Rueda(r) => Some((h.t.valor(), r)),
            _ => None,
        })
        .collect();
    let en_un_minuto = ruedas
        .windows(RUEDAS_POR_MINUTO + 1)
        .any(|v| v[RUEDAS_POR_MINUTO].0.abs_diff(v[0].0) < 60);
    let al_instante = ruedas.iter().filter(|(_, r)| {
        r.nivel == Nivel::N3 && r.resultado == ResultadoRueda::Acierto && r.tiempo_s.valor() == 0
    });
    en_un_minuto || al_instante.count() >= AL_INSTANTE
}

/// Practicar por gusto no dice cuánto cuesta un reto.
fn es_practica(contexto: Contexto) -> bool {
    matches!(
        contexto,
        Contexto::MesaDeTrabajo | Contexto::PracticarSinAlarma | Contexto::RevisionJefe
    )
}

/// La parada de un reto: `R05.1` y `PL05.1~2` son de la 5.
fn parada_de(reto: &IdReto) -> Option<u8> {
    let sin_letras = reto.como_str().trim_start_matches(['R', 'P', 'L']);
    sin_letras.get(..2)?.parse().ok()
}

/// El número de una parada. El Banco Central no tiene.
fn numero(parada: Parada) -> Option<u8> {
    parada.como_str().parse().ok()
}

/// `dificultad = aprendiz`.
fn decir_ajuste(ajuste: &AjusteDeJuego) -> String {
    let valor = serde_json::to_value(ajuste).unwrap_or_default();
    let clave = valor["clave"].as_str().unwrap_or_default();
    match &valor["valor"] {
        serde_json::Value::String(texto) => format!("{clave} = {texto}"),
        otro => format!("{clave} = {otro}"),
    }
}

fn mediana(mut lista: Vec<u32>) -> Option<u32> {
    if lista.is_empty() {
        return None;
    }
    lista.sort_unstable();
    let medio = lista.len() / 2;
    Some(match lista.len() % 2 {
        0 => (lista[medio - 1] + lista[medio]) / 2,
        _ => lista[medio],
    })
}

/// La correlación de Pearson. `None` si alguna de las dos no cambia: entonces no dice nada.
fn correlacion(parejas: &[(f64, f64)]) -> Option<f64> {
    let n = parejas.len() as f64;
    let media = |f: fn(&(f64, f64)) -> f64| parejas.iter().map(f).sum::<f64>() / n;
    let (mx, my) = (media(|p| p.0), media(|p| p.1));
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for (x, y) in parejas {
        xy += (x - mx) * (y - my);
        xx += (x - mx).powi(2);
        yy += (y - my).powi(2);
    }
    (xx > 1e-9 && yy > 1e-9).then(|| xy / (xx * yy).sqrt())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::ejemplo::{lote_de_100, uno_de_cada};

    /// Una rueda de primera vez, sin pistas, respondida en 20 s.
    fn rueda(reto: &str, resultado: ResultadoRueda) -> Rueda {
        let Some(Hecho::Rueda(modelo)) = uno_de_cada().into_iter().map(|h| h.hecho).nth(3) else {
            unreachable!("la cuarta es una rueda");
        };
        Rueda {
            reto: IdReto::nuevo(reto).unwrap(),
            revision: Acotado::nuevo(1).unwrap(),
            tipo_reto: TipoReto::T01,
            nivel: Nivel::N2,
            vez: Acotado::nuevo(1).unwrap(),
            resultado,
            eleccion: None,
            malentendido: None,
            seguridad: None,
            pista: Acotado::nuevo(0).unwrap(),
            modo_respuesta: None,
            tiempo_s: Redondeado::redondear(20),
            tanteo: false,
            intervalo: None,
            ..modelo
        }
    }

    fn sesion(hechos: Vec<Hecho>) -> Sesion {
        let en_orden = (1..).zip(hechos);
        Sesion {
            plataforma: Plataforma::Web,
            juego: lote_de_100().juego,
            inicio: None,
            hechos: en_orden
                .map(|(n, hecho)| HechoEnSesion {
                    n,
                    t: SegundosSesion::redondear(n * 30),
                    hecho,
                })
                .collect(),
        }
    }

    const POCOS: Minimos = Minimos {
        ruedas: 4,
        sesiones: 4,
        malas: 4,
        desconocidas: 2,
        celda: 1,
    };
    use ResultadoRueda::{Acierto, Desconocida, Fallo, NoLoSe};

    fn unica(ruedas: Vec<Rueda>) -> DelReto {
        let sesiones: Vec<Sesion> = ruedas
            .into_iter()
            .map(|r| sesion(vec![Hecho::Rueda(r)]))
            .collect();
        let mut retos = calcular(&sesiones, POCOS).retos;
        assert_eq!(retos.len(), 1);
        retos.remove(0)
    }

    /// Solo cuenta la primera vez, sin pistas y con una respuesta que se sabe si vale.
    #[test]
    fn el_acierto_al_primer_intento() {
        let con_pista = Rueda {
            pista: Acotado::nuevo(1).unwrap(),
            ..rueda("R05.1", Acierto)
        };
        let repetida = Rueda {
            vez: Acotado::nuevo(2).unwrap(),
            ..rueda("R05.1", Acierto)
        };
        let reto = unica(vec![
            rueda("R05.1", Fallo),
            rueda("R05.1", NoLoSe),
            rueda("R05.1", Fallo),
            rueda("R05.1", Fallo),
            con_pista,
            repetida,
            rueda("R05.1", Desconocida),
        ]);
        assert_eq!((reto.primeras.cuantas, reto.primeras.total), (0, 4));
        assert_eq!((reto.veces, reto.desconocidas), (7, 1));
        assert_eq!(reto.avisos, [Aviso::MuyDificil]);

        let facil = unica(vec![rueda("R05.1", Acierto); 4]);
        assert_eq!(facil.avisos, [Aviso::DemasiadoFacil]);
        // Que un N1 lo acierte todo el mundo es lo que se busca.
        let n1 = Rueda {
            nivel: Nivel::N1,
            ..rueda("R05.1", Acierto)
        };
        assert_eq!(unica(vec![n1; 4]).avisos, []);
        // Con menos casos no se dice nada.
        assert_eq!(unica(vec![rueda("R05.1", Fallo); 3]).avisos, []);
        let nadie_la_conoce = unica(vec![rueda("R05.1", Desconocida); 2]);
        assert_eq!(nadie_la_conoce.avisos, [Aviso::RespuestaPorAnadir]);
    }

    /// Un fallo en un programa que sí compila no enseña la ficha del Escribano: no cuenta ni como sin leer ni
    /// como vista de un vistazo.
    #[test]
    fn las_fichas_cuentan_solo_si_salieron() {
        let explicada = |ficha: Option<Ficha>, segundos: u32| {
            let explicacion = Explicacion {
                rueda: 1,
                ficha,
                ficha_s: Redondeado::redondear(segundos),
                guion: None,
                pasos_vistos: Acotado::nuevo(0).unwrap(),
                pasos_total: Acotado::nuevo(0).unwrap(),
                mensaje_original: false,
                inspectora: false,
            };
            sesion(vec![
                Hecho::Rueda(rueda("R05.1", Fallo)),
                Hecho::Explicacion(explicacion),
            ])
        };
        let sesiones = [
            explicada(Some(Ficha::Leida), 20),
            explicada(Some(Ficha::CerradaAntes), 0),
            explicada(None, 0),
        ];
        let informe = calcular(&sesiones, POCOS);
        let cuenta = |c: &Cuenta| (c.cuantas, c.total);
        assert_eq!(cuenta(&informe.fichas_tras_fallo), (1, 2));
        assert_eq!(cuenta(&informe.fichas_de_un_vistazo), (1, 2));
    }

    /// La práctica no mide el reto, y otra revisión es otro reto.
    #[test]
    fn la_practica_y_las_revisiones() {
        let practica = Hecho::CajaEmpieza(CajaEmpieza {
            caja: None,
            aspecto: None,
            contexto: Contexto::MesaDeTrabajo,
            repetida: false,
        });
        let nueva = Rueda {
            revision: Acotado::nuevo(2).unwrap(),
            ..rueda("R05.1", Fallo)
        };
        let sesiones = [
            sesion(vec![practica, Hecho::Rueda(rueda("R05.1", Acierto))]),
            sesion(vec![Hecho::Rueda(nueva)]),
        ];
        let informe = calcular(&sesiones, POCOS);
        let cuentas: Vec<(u16, u32)> = informe
            .retos
            .iter()
            .map(|r| (r.revision, r.primeras.total))
            .collect();
        assert_eq!(cuentas, [(1, 0), (2, 1)]);
        assert_eq!(informe.cajas["mesa_de_trabajo"].con_pista.total, 1);
        assert_eq!(informe.paradas[&5].primeras.total, 1);
    }

    #[test]
    fn las_opciones_que_no_tientan() {
        let eligio = |indice: u8| Rueda {
            eleccion: Some(Eleccion::nueva(vec![indice]).unwrap()),
            ..rueda("R05.1", Fallo)
        };
        let reto = unica([vec![eligio(1); 3], vec![eligio(2)]].concat());
        assert_eq!(reto.malas, 4);
        let equivocadas = [vec![1], vec![2], vec![3]];
        assert_eq!(reto.distractores_flojos(&equivocadas, POCOS), [&vec![3]]);
        let mas = Minimos { malas: 5, ..POCOS };
        assert!(reto.distractores_flojos(&equivocadas, mas).is_empty());
    }

    #[test]
    fn el_tiempo_se_compara_con_los_suyos() {
        let en = |reto: &str, segundos: u32| Rueda {
            tiempo_s: Redondeado::redondear(segundos),
            ..rueda(reto, Acierto)
        };
        let mut ruedas = vec![en("R05.1", 20); 9];
        ruedas.extend(vec![en("R05.2", 65); 4]);
        let sesiones: Vec<Sesion> = ruedas
            .into_iter()
            .map(|r| sesion(vec![Hecho::Rueda(r)]))
            .collect();
        let informe = calcular(&sesiones, POCOS);
        assert_eq!(informe.tiempos[&("T01", "N2")], 20);
        assert!(!informe.retos[0].avisos.contains(&Aviso::Lento));
        assert!(informe.retos[1].avisos.contains(&Aviso::Lento));
    }

    /// Un reto que solo aciertan quienes fallan lo demás está mal hecho.
    #[test]
    fn la_discriminacion() {
        let partida = |raro: ResultadoRueda, demas: [ResultadoRueda; 2]| {
            sesion(vec![
                Hecho::Rueda(rueda("R05.9", raro)),
                Hecho::Rueda(rueda("R05.1", demas[0])),
                Hecho::Rueda(rueda("R05.2", demas[1])),
            ])
        };
        let sesiones = [
            partida(Acierto, [Fallo, Fallo]),
            partida(Fallo, [Acierto, Acierto]),
            partida(Acierto, [Fallo, Acierto]),
            partida(Fallo, [Acierto, Acierto]),
        ];
        let informe = calcular(&sesiones, POCOS);
        let raro = informe.retos.iter().find(|r| r.reto.como_str() == "R05.9");
        let raro = raro.unwrap();
        assert!(raro.discriminacion.unwrap() < -0.8, "{raro:?}");
        assert!(raro.avisos.contains(&Aviso::Defectuoso));
        // Con el mínimo de los datos de uso, cuatro sesiones no dicen nada.
        let pocas = calcular(&sesiones, Minimos::DATOS_DE_USO);
        assert!(pocas.retos.iter().all(|r| r.discriminacion.is_none()));
        assert!(pocas.retos.iter().all(|r| r.avisos.is_empty()));
    }

    #[test]
    fn lo_general_de_una_sesion() {
        let general = Hecho::Alarma(Alarma {
            caja: None,
            piloto: Acotado::nuevo(3).unwrap(),
            general: true,
            silenciador: false,
        });
        let sigue = sesion(vec![general.clone(), Hecho::Rueda(rueda("R04.1", Fallo))]);
        let acaba = sesion(vec![Hecho::Rueda(rueda("R04.1", NoLoSe)), general]);
        let informe = calcular(&[sigue, acaba], POCOS);
        assert_eq!(
            informe.acaban_en_alarma,
            Cuenta {
                cuantas: 1,
                total: 2
            }
        );
        assert_eq!(
            informe.con_no_lo_se,
            Cuenta {
                cuantas: 1,
                total: 2
            }
        );

        let mut hechos = uno_de_cada();
        let Hecho::Inicio(inicio) = hechos.remove(0).hecho else {
            unreachable!("el primero es el inicio");
        };
        let una = Sesion {
            inicio: Some(inicio),
            hechos,
            ..sesion(Vec::new())
        };
        let informe = calcular(&[una], Minimos::UNA_PERSONA);
        assert_eq!((informe.sesiones, informe.hechos), (1, 17));
        assert_eq!(informe.duracion, Some(510));
        assert_eq!(informe.arranque_ms, Some(1250));
        assert_eq!(informe.taller["J03"].errores["E0382"], 1);
        assert_eq!(informe.taller["J03"].compilaciones, Some(4));
        assert_eq!(informe.ajustes["dificultad = aprendiz"], 1);
        assert_eq!(informe.paradas[&5].plan_segundos, Some(240));
        assert_eq!(informe.paradas[&5].terminada["8-30"], 1);
        // Empezó en un repaso: la caja que termina es ese sitio.
        assert_eq!(informe.cajas["repaso"].abiertas.cuantas, 1);
        assert_eq!(
            informe.repasos_a_medias,
            Cuenta {
                cuantas: 0,
                total: 1
            }
        );
        assert_eq!(informe.errores.len(), 1);
    }

    #[test]
    fn las_sesiones_imposibles_no_cuentan() {
        let mut volando = sesion(vec![Hecho::Rueda(rueda("R05.1", Fallo)); 40]);
        for h in &mut volando.hechos {
            h.t = SegundosSesion::redondear(10);
        }
        let al_instante = Rueda {
            nivel: Nivel::N3,
            tiempo_s: Redondeado::redondear(0),
            ..rueda("R05.1", Acierto)
        };
        let adivina = sesion(vec![Hecho::Rueda(al_instante); 3]);
        let normal = sesion(vec![Hecho::Rueda(rueda("R05.1", Acierto)); 40]);
        let informe = calcular(&[volando, adivina, normal], POCOS);
        assert_eq!((informe.sesiones, informe.descartadas), (1, 2));
    }

    #[test]
    fn medianas() {
        assert_eq!(mediana(vec![]), None);
        assert_eq!(mediana(vec![9, 1, 5]), Some(5));
        assert_eq!(mediana(vec![10, 20]), Some(15));
    }
}
