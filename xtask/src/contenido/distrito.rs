//! `distrito.toml` (plan 6.6.4): los metadatos de un distrito, sus cajas y sus ranuras.
//!
//! Aquí están los tipos y las reglas que se pueden comprobar mirando solo este archivo. Lo que cita
//! (retos, conceptos, otros distritos) se comprueba en [`super::referencias`].

use std::collections::BTreeSet;

use nucleo::Parada;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Problemas;
use super::fuente::*;
use super::leer::Distrito;
use super::textos::{self, TerminoProhibido};
use super::validar::coincide;

/// Los metadatos de un distrito. Un archivo `distrito.toml` por carpeta de `contenido/distritos/`.
/// Plan maestro 6.6.4.
///
/// Muchos campos son obligatorios, pero aquí son opcionales a propósito: mientras el distrito no está
/// publicado, lo que falta es un aviso y no impide probar los retos que ya haya.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "Distrito de Revientacajas")]
pub struct DistritoFuente {
    /// Igual que el nombre de la carpeta: `05-el-puerto`.
    #[schemars(regex(pattern = PATRON_DISTRITO))]
    pub id: String,
    /// La parada de la Línea 1, de 0 a 15, o `"banco"` para el Banco Central.
    #[schemars(with = "ParadaEsquema")]
    pub parada: Parada,
    /// El nombre del canon (c.1), hasta 32 caracteres: «El Puerto».
    #[schemars(length(min = 1, max = 32))]
    pub nombre: String,
    /// `false` hasta que el distrito está terminado: la versión publicada no trae sus cajas y su
    /// parada sale «Sin servicio todavía». Con `true`, lo que falta deja de ser un aviso y es un error.
    pub publicado: bool,
    /// Las secciones del Libro que cubre: `["4.1"]`.
    #[serde(default)]
    #[schemars(inner(regex(pattern = PATRON_LIBRO)))]
    pub capitulos_libro: Vec<String>,
    /// Los capítulos del temario que cubre. Los retos `R05.x` necesitan el capítulo 5. El Banco Central
    /// no tiene: es el proyecto final.
    #[serde(default)]
    pub capitulos_temario: Vec<u32>,
    /// Todas las llaves de esos capítulos, sin faltar ninguna.
    #[serde(default)]
    #[schemars(inner(regex(pattern = PATRON_CONCEPTO)))]
    pub conceptos: Vec<String>,
    /// La etapa del juego de terminal que usa lo aprendido: `etapa07_struct_caja`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_ETAPA))]
    pub etapa_relacionada: Option<String>,
    /// El plan del Jefe, un archivo Markdown junto a este: `plan.md`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    /// Qué distritos hay que terminar antes. En el prólogo, `{ tras = [] }`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desbloqueo: Option<Desbloqueo>,
    /// El texto grabado en el pestillo que retira, hasta 28 caracteres. El prólogo y el Banco
    /// Central no llevan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1, max = 28))]
    pub pestillo: Option<String>,
    /// La insignia de terminar el distrito: `una_llave_un_dueno`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_INSIGNIA))]
    pub insignia: Option<String>,
    /// Las cajas, en el orden en que se juegan: 3 obligatorias y como mucho una blindada.
    #[serde(default)]
    pub cajas: Vec<CajaFuente>,
    /// La caja que termina el distrito.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caja_del_distrito: Option<CajaDelDistrito>,
    /// Solo en el Archivo Municipal: las cajas que cierran una sala sin retirar el pestillo (`J06`).
    #[serde(default)]
    pub cajas_de_sala: Vec<CajaDeSala>,
    /// Solo en el Banco Central, en vez de `[[cajas]]`: las fases del proyecto final que hay que terminar
    /// para que se abra la cámara. La última (`PF6`) es la `[caja_del_distrito]`.
    #[serde(default)]
    pub fases: Vec<FaseFuente>,
}

/// La forma de `parada` para el esquema: `nucleo::Parada` no conoce `schemars`, que no debe llegar
/// al WASM.
#[derive(JsonSchema)]
#[serde(untagged)]
#[allow(dead_code, reason = "solo sirve para generar el esquema")]
enum ParadaEsquema {
    Numero(#[schemars(range(min = 0, max = 15))] u8),
    Banco(BancoEsquema),
}

#[derive(JsonSchema)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code, reason = "solo sirve para generar el esquema")]
enum BancoEsquema {
    Banco,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Desbloqueo {
    /// Las carpetas de los distritos que hay que terminar: `["04-cocheras-del-tranvia"]`.
    #[schemars(inner(regex(pattern = PATRON_DISTRITO)))]
    pub tras: Vec<String>,
}

/// Una caja con ruedas (o la taquilla de la estación).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CajaFuente {
    /// Único en el distrito; sale en la dirección de la página: `consigna`.
    #[schemars(regex(pattern = PATRON_SLUG))]
    pub id: String,
    /// Título de frase, hasta 40 caracteres: «La consigna del muelle», no «Caja 1».
    #[schemars(length(min = 1, max = 40))]
    pub nombre: String,
    /// El arte de la cerradura.
    pub aspecto: Aspecto,
    /// `blindada` es opcional para quien juega y va siempre con `aspecto = "caja_blindada"`.
    pub clase: ClaseFuente,
    /// Solo en el Archivo Municipal: `p06a` («Ventanillas de consulta») o `p06b` («Sala de
    /// recortes»).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sala: Option<Sala>,
    /// Ruedas de paradas anteriores que se intercalan al jugar, de 0 a 2.
    #[serde(default)]
    #[schemars(range(max = 2))]
    pub intercaladas: u8,
    /// De 4 a 6 ranuras, una por rueda; 6 en la blindada. La taquilla no lleva.
    #[serde(default)]
    pub ranuras: Vec<RanuraFuente>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Aspecto {
    /// La taquilla de la estación, solo en el prólogo: el juego clásico, sin retos.
    Taquilla,
    Hucha,
    CajaFuerte,
    CajaBlindada,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ClaseFuente {
    Obligatoria,
    Blindada,
}

/// Las salas del Archivo Municipal, el único distrito que tiene dos.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Sala {
    P06a,
    P06b,
}

impl Sala {
    pub const TODAS: [Sala; 2] = [Sala::P06a, Sala::P06b];

    pub fn nombre(self) -> &'static str {
        match self {
            Sala::P06a => "p06a",
            Sala::P06b => "p06b",
        }
    }
}

/// Una ranura: la llave y el nivel de una rueda, y los retos que pueden salir en ella.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RanuraFuente {
    /// La llave principal de todas sus variantes.
    #[schemars(regex(pattern = PATRON_CONCEPTO))]
    pub concepto: String,
    /// `N1`, `N2` o `N3`: el de todas sus variantes.
    pub nivel: Nivel,
    /// Al menos 2 retos, mejor de tipos distintos: tras un fallo, la rueda vuelve con otro.
    #[schemars(length(min = 1), inner(regex(pattern = PATRON_RETO)))]
    pub variantes: Vec<String>,
}

/// La caja que termina el distrito y retira su pestillo. Su nombre es el título del montaje.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CajaDelDistrito {
    /// El reto de escribirla entera en el taller: `J05`. No lo llevan `J00`, `J01` ni `J02`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_RETO))]
    pub reto: Option<String>,
    /// El montaje del mismo programa, por pasos: `J05m`.
    #[schemars(regex(pattern = PATRON_RETO))]
    pub montaje: String,
}

/// Una caja que cierra una sala del Archivo Municipal sin terminar el distrito.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CajaDeSala {
    pub sala: Sala,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = PATRON_RETO))]
    pub reto: Option<String>,
    #[schemars(regex(pattern = PATRON_RETO))]
    pub montaje: String,
    /// Siempre `false`: el pestillo lo retira la caja del distrito.
    pub retira_pestillo: bool,
}

/// Una fase del proyecto final: se monta en la web y se escribe en el taller.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FaseFuente {
    /// El reto de escribirla: `PF1`.
    #[schemars(regex(pattern = PATRON_RETO))]
    pub reto: String,
    /// Su montaje por pasos: `PF1m`.
    #[schemars(regex(pattern = PATRON_RETO))]
    pub montaje: String,
}

/// Cuántas fases hay antes de abrir la cámara. Con la última, son seis.
const FASES_ANTES_DE_LA_CAMARA: usize = 5;

impl DistritoFuente {
    /// ¿Se reparte en salas? Solo el Archivo Municipal.
    pub fn con_salas(&self) -> bool {
        self.cajas.iter().any(|c| c.sala.is_some()) || !self.cajas_de_sala.is_empty()
    }

    /// Apunta algo que falta por hacer: un aviso, o un error si el distrito ya está publicado.
    pub(super) fn falta(
        &self,
        ruta: &str,
        donde: impl Into<String>,
        mensaje: impl Into<String>,
        problemas: &mut Problemas,
    ) {
        if self.publicado {
            problemas.error(ruta, donde, mensaje);
        } else {
            problemas.aviso(ruta, donde, mensaje);
        }
    }
}

/// El reparto de niveles de cada caja (canon d.2), en tantos por ciento: N1, N2 y N3.
fn curva(aspecto: Aspecto, puesto: usize) -> [u32; 3] {
    match (aspecto, puesto) {
        (Aspecto::CajaBlindada, _) => [0, 30, 70],
        (Aspecto::CajaFuerte, 2..) => [0, 50, 50],
        (Aspecto::CajaFuerte, _) => [20, 60, 20],
        _ => [60, 40, 0],
    }
}

/// Cuánto se puede alejar una caja de su curva antes de avisar.
const MARGEN_DE_LA_CURVA: u32 = 15;

/// Comprueba lo que se puede saber mirando solo `distrito.toml` y su carpeta.
pub fn validar(distrito: &Distrito, terminos: &[TerminoProhibido], problemas: &mut Problemas) {
    let f = &distrito.fuente;
    let ruta = distrito.ruta.as_str();
    // Son 15 pestillos, de la parada 1 a la 15: ni el prólogo ni el Banco Central tienen (canon b.2).
    let con_pestillo = matches!(f.parada, Parada::Numero(1..));

    if f.id != distrito.carpeta {
        problemas.error(
            ruta,
            "id",
            format!(
                "dice «{}», pero la carpeta se llama «{}»: tienen que ser iguales",
                f.id, distrito.carpeta
            ),
        );
    }
    if !coincide(PATRON_DISTRITO, &f.id) {
        problemas.error(
            ruta,
            "id",
            "formato «05-el-puerto»: dos cifras, guion y minúsculas sin tildes",
        );
    }
    match parada_de(&f.id) {
        Some(parada) if parada != f.parada => problemas.error(
            ruta,
            "parada",
            format!(
                "es {}, pero por el nombre de la carpeta sería {}",
                describir(f.parada),
                describir(parada)
            ),
        ),
        _ => {}
    }
    if matches!(f.parada, Parada::Numero(16..)) {
        problemas.error(ruta, "parada", "las paradas van de 0 a 15");
    }
    if f.capitulos_temario.is_empty() && f.parada != Parada::Banco {
        problemas.error(ruta, "capitulos_temario", "falta al menos un capítulo");
    }

    textos::corto(&f.nombre, 32, ruta, "nombre", problemas);
    let mut visibles = vec![("nombre".to_string(), f.nombre.as_str())];
    if let Some(pestillo) = &f.pestillo {
        textos::corto(pestillo, 28, ruta, "pestillo", problemas);
        visibles.push(("pestillo".into(), pestillo));
        if !con_pestillo {
            problemas.error(
                ruta,
                "pestillo",
                "sobra: ni el prólogo ni el Banco Central retiran ninguno",
            );
        }
    } else if con_pestillo && !distrito.solo_apuntado() {
        f.falta(
            ruta,
            "pestillo",
            "falta el texto del pestillo que retira",
            problemas,
        );
    }
    match &f.insignia {
        None if distrito.solo_apuntado() => {}
        None => f.falta(
            ruta,
            "insignia",
            "falta la insignia de terminar el distrito",
            problemas,
        ),
        Some(i) if !coincide(PATRON_INSIGNIA, i) => problemas.error(
            ruta,
            "insignia",
            format!("«{i}»: minúsculas, cifras y «_», sin tildes (una_llave_un_dueno)"),
        ),
        Some(_) => {}
    }
    if distrito.solo_apuntado() {
        // Un aviso basta: no hace falta uno por cada cosa que le falta.
        problemas.aviso(ruta, "", "solo está apuntado: le falta todo lo demás");
        textos::revisar_terminos(
            &f.nombre,
            &distrito.texto,
            terminos,
            ruta,
            "nombre",
            problemas,
        );
        return;
    }
    if f.capitulos_libro.is_empty() {
        f.falta(
            ruta,
            "capitulos_libro",
            "faltan las secciones del Libro",
            problemas,
        );
    }
    match &f.plan {
        None => f.falta(
            ruta,
            "plan",
            "falta el plan del Jefe (`plan = \"plan.md\"`)",
            problemas,
        ),
        Some(plan) => {
            // Un nombre suelto: ni carpetas ni `..`.
            if plan.contains(['/', '\\']) || !distrito.disco.join(plan).is_file() {
                problemas.error(ruta, "plan", format!("no existe «{plan}» en esta carpeta"));
            }
        }
    }
    if f.desbloqueo.is_none() {
        f.falta(
            ruta,
            "desbloqueo",
            "falta decir qué distritos van antes: `desbloqueo = { tras = [...] }`",
            problemas,
        );
    }

    validar_cajas(f, ruta, problemas);
    for caja in &f.cajas {
        let campo = format!("[[cajas]] {}", caja.id);
        textos::corto(
            &caja.nombre,
            40,
            ruta,
            &format!("{campo}.nombre"),
            problemas,
        );
        visibles.push((campo, &caja.nombre));
    }
    for (campo, texto) in visibles {
        textos::revisar_terminos(texto, &distrito.texto, terminos, ruta, &campo, problemas);
    }
}

/// El Banco Central: ni cajas con ruedas ni salas. Tiene las fases del proyecto final.
fn validar_fases(f: &DistritoFuente, ruta: &str, problemas: &mut Problemas) {
    if !f.cajas.is_empty() || !f.cajas_de_sala.is_empty() {
        let mensaje = "sobran: el Banco Central tiene `[[fases]]`";
        problemas.error(ruta, "[[cajas]]", mensaje);
    }
    if f.fases.len() != FASES_ANTES_DE_LA_CAMARA {
        let mensaje = format!(
            "hay {} y tiene que haber {FASES_ANTES_DE_LA_CAMARA} antes de la caja del distrito",
            f.fases.len()
        );
        f.falta(ruta, "[[fases]]", mensaje, problemas);
    }
    if f.caja_del_distrito.is_none() {
        let mensaje = "falta la última fase, que termina el juego";
        f.falta(ruta, "[caja_del_distrito]", mensaje, problemas);
    }
}

fn validar_cajas(f: &DistritoFuente, ruta: &str, problemas: &mut Problemas) {
    if f.parada == Parada::Banco {
        return validar_fases(f, ruta, problemas);
    }
    if !f.fases.is_empty() {
        let mensaje = "solo el Banco Central tiene fases: aquí van `[[cajas]]`";
        problemas.error(ruta, "[[fases]]", mensaje);
    }
    let mut ids = BTreeSet::new();
    for caja in &f.cajas {
        let campo = format!("[[cajas]] {}", caja.id);
        if !coincide(PATRON_SLUG, &caja.id) {
            problemas.error(ruta, &campo, "`id` en minúsculas y con guiones, sin tildes");
        }
        if !ids.insert(&caja.id) {
            problemas.error(ruta, &campo, "hay dos cajas con este `id`");
        }
        let blindada = caja.clase == ClaseFuente::Blindada;
        if blindada != (caja.aspecto == Aspecto::CajaBlindada) {
            problemas.error(
                ruta,
                &campo,
                "`clase = \"blindada\"` y `aspecto = \"caja_blindada\"` van siempre juntas",
            );
        }
        if caja.intercaladas > 2 {
            problemas.error(ruta, &campo, "`intercaladas` va de 0 a 2");
        }
        if caja.intercaladas > 0 && f.parada < Parada::Numero(6) {
            problemas.error(
                ruta,
                &campo,
                "las ruedas intercaladas empiezan en la parada 6",
            );
        }
        if caja.sala.is_some() != f.con_salas() {
            problemas.error(
                ruta,
                &campo,
                "si el distrito tiene salas, cada caja dice la suya (`sala = \"p06a\"`)",
            );
        }
        if caja.aspecto == Aspecto::Taquilla {
            if f.parada != Parada::Numero(0) {
                problemas.error(ruta, &campo, "la taquilla solo está en el prólogo");
            }
            if !caja.ranuras.is_empty() {
                problemas.error(
                    ruta,
                    &campo,
                    "la taquilla es el juego clásico: no lleva ranuras",
                );
            }
            continue;
        }
        let bien = if blindada {
            caja.ranuras.len() == 6
        } else {
            (4..=6).contains(&caja.ranuras.len())
        };
        if !bien {
            f.falta(
                ruta,
                &campo,
                format!(
                    "tiene {} ranuras y lleva {}",
                    caja.ranuras.len(),
                    if blindada { "6" } else { "de 4 a 6" }
                ),
                problemas,
            );
        }
    }

    for sala in salas(f) {
        let suyas = || f.cajas.iter().filter(move |c| c.sala == sala);
        let donde = sala.map_or(String::new(), |s| format!(" en la sala {}", s.nombre()));
        let obligatorias = suyas()
            .filter(|c| c.clase == ClaseFuente::Obligatoria)
            .count();
        if obligatorias != 3 {
            f.falta(
                ruta,
                "[[cajas]]",
                format!("hay {obligatorias} cajas obligatorias{donde} y tiene que haber 3"),
                problemas,
            );
        }
        for (puesto, caja) in suyas().enumerate() {
            avisar_de_la_curva(caja, puesto, ruta, problemas);
        }
    }
    let blindadas = f
        .cajas
        .iter()
        .filter(|c| c.clase == ClaseFuente::Blindada)
        .count();
    if blindadas > 1 {
        problemas.error(
            ruta,
            "[[cajas]]",
            "como mucho una caja blindada por distrito",
        );
    }

    if f.caja_del_distrito.is_none() {
        f.falta(
            ruta,
            "[caja_del_distrito]",
            "falta la caja que termina el distrito",
            problemas,
        );
    }
    for caja in &f.cajas_de_sala {
        let campo = format!("[[cajas_de_sala]] {}", caja.montaje);
        if f.parada != Parada::Numero(6) {
            problemas.error(ruta, &campo, "solo el Archivo Municipal tiene salas");
        }
        if caja.retira_pestillo {
            problemas.error(
                ruta,
                &campo,
                "una caja de sala no retira el pestillo: lo hace la de `[caja_del_distrito]`",
            );
        }
        if caja.sala == Sala::P06b {
            problemas.error(
                ruta,
                &campo,
                "la segunda sala la cierra la caja del distrito, en `[caja_del_distrito]`",
            );
        }
    }
}

/// Las salas de un distrito, o una sola «sin sala».
pub fn salas(f: &DistritoFuente) -> Vec<Option<Sala>> {
    if f.con_salas() {
        Sala::TODAS.map(Some).to_vec()
    } else {
        vec![None]
    }
}

/// Avisa si el reparto de niveles se aleja del canon (d.2). Es una guía, no una regla.
fn avisar_de_la_curva(caja: &CajaFuente, puesto: usize, ruta: &str, problemas: &mut Problemas) {
    let total = caja.ranuras.len() as u32;
    if total == 0 {
        return;
    }
    let esperado = curva(caja.aspecto, puesto);
    let real = [Nivel::N1, Nivel::N2, Nivel::N3]
        .map(|n| caja.ranuras.iter().filter(|r| r.nivel == n).count() as u32 * 100 / total);
    if real
        .iter()
        .zip(&esperado)
        .any(|(r, e)| r.abs_diff(*e) > MARGEN_DE_LA_CURVA)
    {
        let mostrar = |[n1, n2, n3]: [u32; 3]| format!("N1 {n1} %, N2 {n2} % y N3 {n3} %");
        problemas.aviso(
            ruta,
            format!("[[cajas]] {}", caja.id),
            format!(
                "el reparto de niveles es {}, y en esta caja se busca {}",
                mostrar(real),
                mostrar(esperado)
            ),
        );
    }
}

/// La parada que le toca a un distrito por el nombre de su carpeta.
pub fn parada_de(id: &str) -> Option<Parada> {
    if id == "banco-central" {
        return Some(Parada::Banco);
    }
    id.get(..2)?.parse().ok().map(Parada::Numero)
}

/// Como se escribe en `distrito.toml`.
pub fn describir(parada: Parada) -> String {
    match parada {
        Parada::Numero(numero) => numero.to_string(),
        Parada::Banco => "\"banco\"".into(),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_parada_sale_del_nombre_de_la_carpeta() {
        assert_eq!(parada_de("05-el-puerto"), Some(Parada::Numero(5)));
        assert_eq!(parada_de("banco-central"), Some(Parada::Banco));
        assert_eq!(parada_de("ñu"), None);
    }
}
