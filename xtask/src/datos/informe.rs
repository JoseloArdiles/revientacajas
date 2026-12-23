//! El informe, en Markdown: lo que dicen los datos, con lo que se espera al lado (plan 7.6.8).
//!
//! No sale ninguna cifra con menos casos detrás de los que pide [`Minimos::celda`]: con los datos de uso
//! son 10, para que nadie se pueda reconocer; en tu propio diario, 1.

use std::collections::BTreeMap;
use std::fmt::Write;

use datos_uso::metricas::{Aviso, Cuenta, DelReto, Informe, Minimos};
use nucleo::Reto;
use nucleo::medida::equivocadas;

/// Lo que hay que saber además de las cuentas.
pub struct Cabecera<'a> {
    pub titulo: String,
    /// De dónde sale: una línea.
    pub origen: String,
    pub minimos: Minimos,
    /// Un reto por su id, con el contenido de ahora: para decir qué opción es la que no tienta.
    pub reto: &'a dyn Fn(&str) -> Option<Reto>,
}

/// Lo que se espera de una señal (la tabla de «Métricas y umbrales», 7.6.8).
enum Espera {
    AlMenos(u32),
    ComoMucho(u32),
    Entre(u32, u32),
    Nada,
}

impl Espera {
    fn decir(&self) -> String {
        match self {
            Espera::AlMenos(n) => format!("al menos el {n} %"),
            Espera::ComoMucho(n) => format!("como mucho el {n} %"),
            Espera::Entre(a, b) => format!("entre el {a} y el {b} %"),
            Espera::Nada => "—".into(),
        }
    }

    fn cumple(&self, parte: f64) -> bool {
        let por_ciento = parte * 100.0;
        match self {
            Espera::AlMenos(n) => por_ciento >= f64::from(*n),
            Espera::ComoMucho(n) => por_ciento <= f64::from(*n),
            Espera::Entre(a, b) => (f64::from(*a)..=f64::from(*b)).contains(&por_ciento),
            Espera::Nada => true,
        }
    }
}

/// Lo que se va escribiendo, con el mínimo de casos que hace falta para decir algo.
struct Hoja {
    texto: String,
    celda: u32,
}

impl Hoja {
    fn linea(&mut self, linea: &str) {
        self.texto.push_str(linea);
        self.texto.push('\n');
    }

    fn apartado(&mut self, titulo: &str) {
        let _ = write!(self.texto, "\n## {titulo}\n\n");
    }

    /// `62 % de 40`, o una raya si hay pocos casos.
    fn parte(&self, cuenta: Cuenta) -> String {
        match cuenta.parte() {
            Some(parte) if cuenta.total >= self.celda => {
                format!("{} % de {}", por_ciento(parte), cuenta.total)
            }
            _ => "—".into(),
        }
    }

    fn veces(&self, cuantas: u32) -> String {
        match cuantas {
            0 => "0".into(),
            n if n < self.celda => format!("menos de {}", self.celda),
            n => n.to_string(),
        }
    }

    /// Una tabla con las filas que tienen casos de sobra. Dice cuántas se han quedado fuera.
    fn tabla(&mut self, titulos: &[&str], filas: Vec<(u32, Vec<String>)>) {
        let todas = filas.len();
        let caben: Vec<_> = filas.into_iter().filter(|f| f.0 >= self.celda).collect();
        let fuera = todas - caben.len();
        if caben.is_empty() {
            self.linea("Todavía no hay casos suficientes.");
            return;
        }
        self.linea(&format!("| {} |", titulos.join(" | ")));
        self.linea(&format!("|{}", "---|".repeat(titulos.len())));
        for (_, celdas) in caben {
            self.linea(&format!("| {} |", celdas.join(" | ")));
        }
        if fuera > 0 {
            let filas = if fuera == 1 { "fila" } else { "filas" };
            self.linea("");
            self.linea(&format!(
                "Se callan {fuera} {filas} con menos de {} casos.",
                self.celda
            ));
        }
    }

    /// Un recuento con nombres, de más a menos.
    fn recuento(&mut self, titulo: &str, cuentas: &BTreeMap<impl ToString + Ord, u32>) {
        let mut filas: Vec<_> = cuentas
            .iter()
            .map(|(que, n)| (*n, vec![que.to_string(), n.to_string()]))
            .collect();
        filas.sort_by_key(|f| std::cmp::Reverse(f.0));
        self.tabla(&[titulo, "Veces"], filas);
    }
}

fn por_ciento(parte: f64) -> u32 {
    (parte * 100.0).round() as u32
}

fn segundos(cuantos: Option<u32>) -> String {
    match cuantos {
        None => "—".into(),
        Some(s) if s < 120 => format!("{s} s"),
        Some(s) => format!("{} min", (s + 30) / 60),
    }
}

/// Escribe el informe entero.
pub fn redactar(informe: &Informe, cabecera: &Cabecera) -> String {
    let mut hoja = Hoja {
        texto: format!("# {}\n\n", cabecera.titulo),
        celda: cabecera.minimos.celda,
    };
    hoja.linea(&cabecera.origen);
    hoja.linea("");
    resumen(&mut hoja, informe);
    que_mirar(&mut hoja, informe, cabecera);
    senales(&mut hoja, informe);
    por_parada(&mut hoja, informe);
    por_caja(&mut hoja, informe);
    lo_demas(&mut hoja, informe);
    hoja.texto
}

fn resumen(hoja: &mut Hoja, informe: &Informe) {
    // O salen todos los sitios o ninguno: el que falta se sabría restando.
    let sitios = &informe.por_plataforma;
    let reparto = match sitios.values().all(|n| *n >= hoja.celda) {
        true if !sitios.is_empty() => {
            let cada: Vec<String> = sitios.iter().map(|(s, n)| format!("{s}: {n}")).collect();
            format!(" ({})", cada.join(", "))
        }
        _ => String::new(),
    };
    hoja.linea(&format!("- Sesiones: {}{reparto}.", informe.sesiones));
    hoja.linea(&format!("- Hechos: {}.", informe.hechos));
    if informe.descartadas > 0 {
        hoja.linea(&format!(
            "- Fuera de las cuentas, por imposibles: {}. Nadie responde tan deprisa.",
            informe.descartadas
        ));
    }
    if informe.sesiones >= hoja.celda {
        let dura = segundos(informe.duracion);
        hoja.linea(&format!("- Una sesión normal dura {dura}."));
        if let Some(ms) = informe.arranque_ms {
            hoja.linea(&format!("- La primera pantalla tarda {ms} ms."));
        }
    }
    hoja.linea("");
    if hoja.celda > 1 {
        hoja.linea(&format!(
            "No sale ninguna cifra con menos de {} casos detrás.",
            hoja.celda
        ));
    }
    hoja.linea(
        "Un aviso dice qué mirar, no qué cambiar: un reto se toca cuando lo confirma lo que se ha visto \
         jugando (R61).",
    );
}

fn que_mirar(hoja: &mut Hoja, informe: &Informe, cabecera: &Cabecera) {
    hoja.apartado("Qué mirar");
    let con_aviso: Vec<&DelReto> = informe
        .retos
        .iter()
        .filter(|r| !r.avisos.is_empty())
        .collect();
    let mut flojas = Vec::new();
    for medido in &informe.retos {
        let Some(reto) = (cabecera.reto)(medido.reto.como_str()) else {
            continue;
        };
        // Si el reto ha cambiado desde entonces, sus opciones ya no son las mismas.
        if reto.revision != u32::from(medido.revision) {
            continue;
        }
        let malas = equivocadas(&reto);
        let puestos: Vec<Vec<u8>> = malas.iter().map(|m| m.0.clone()).collect();
        for floja in medido.distractores_flojos(&puestos, cabecera.minimos) {
            let dice = malas.iter().find(|m| m.0 == *floja).map(|m| m.1.as_str());
            flojas.push((medido, dice.unwrap_or_default().replace('\n', " ⏎ ")));
        }
    }
    if con_aviso.is_empty() && flojas.is_empty() {
        hoja.linea("Nada: ningún reto cruza un umbral.");
        return;
    }
    if !con_aviso.is_empty() {
        let titulos = [
            "Reto",
            "Revisión",
            "Tipo y nivel",
            "A la primera",
            "Mediana",
            "Qué pasa",
        ];
        let filas = con_aviso
            .into_iter()
            .map(|r| {
                let porque: Vec<String> = r.avisos.iter().map(|a| decir_aviso(*a, r)).collect();
                let celdas = vec![
                    r.reto.to_string(),
                    r.revision.to_string(),
                    format!("{} {}", r.tipo.como_str(), r.nivel.como_str()),
                    hoja.parte(r.primeras),
                    segundos(r.segundos),
                    porque.join(" "),
                ];
                // Un aviso ya pide más casos que cualquier celda, menos el de las respuestas nuevas.
                (hoja.celda, celdas)
            })
            .collect();
        hoja.tabla(&titulos, filas);
    }
    if !flojas.is_empty() {
        hoja.linea("");
        hoja.linea("Opciones que casi nadie elige (menos del 3 % de los fallos):");
        hoja.linea("");
        for (medido, dice) in flojas {
            hoja.linea(&format!("- {}: «{dice}».", medido.reto));
        }
    }
}

fn decir_aviso(aviso: Aviso, reto: &DelReto) -> String {
    match aviso {
        Aviso::MuyDificil => "Lo acierta muy poca gente.".into(),
        Aviso::DemasiadoFacil => "Lo acierta todo el mundo.".into(),
        Aviso::Defectuoso => format!(
            "Quien lo acierta suele fallar lo demás ({:.2}): puede estar mal hecho.",
            reto.discriminacion.unwrap_or_default()
        ),
        Aviso::Lento => "Se tarda más del triple que en los suyos.".into(),
        Aviso::RespuestaPorAnadir => {
            "Llegan respuestas que no se conocían: mira si alguna vale.".into()
        }
    }
}

fn senales(hoja: &mut Hoja, informe: &Informe) {
    hoja.apartado("Las señales del juego");
    let del_principio = informe
        .cajas
        .iter()
        .filter(|(caja, _)| es_del_principio(caja))
        .fold(Cuenta::default(), |suma, (_, c)| juntar(suma, c.abiertas));
    let con_pista = informe
        .cajas
        .values()
        .fold(Cuenta::default(), |suma, c| juntar(suma, c.con_pista));
    let compras = informe.compras.values().sum();
    let pronto: u32 = ["0-30", "31-60", "61-90"]
        .iter()
        .filter_map(|tramo| informe.compras.get(tramo))
        .sum();
    let filas = [
        (
            "Cajas de las paradas 0 y 1 que se abren",
            del_principio,
            Espera::AlMenos(60),
        ),
        (
            "Aciertos a la primera escribiendo, en las paradas 1 y 2",
            informe.escribiendo,
            Espera::AlMenos(50),
        ),
        ("Ruedas con alguna pista", con_pista, Espera::ComoMucho(50)),
        (
            "Fichas del Escribano leídas tras un fallo",
            informe.fichas_tras_fallo,
            Espera::AlMenos(80),
        ),
        (
            "Fichas cerradas en menos de 3 s",
            informe.fichas_de_un_vistazo,
            Espera::Nada,
        ),
        (
            "Sesiones en las que se prueba al azar",
            informe.con_tanteo,
            Espera::ComoMucho(10),
        ),
        (
            "Sesiones de antes del Puerto con «No lo sé todavía»",
            informe.con_no_lo_se,
            Espera::AlMenos(60),
        ),
        (
            "Sesiones que acaban tras una alarma general",
            informe.acaban_en_alarma,
            Espera::ComoMucho(10),
        ),
        (
            "Sesiones de partidas que vuelven otro día",
            informe.vuelven,
            Espera::AlMenos(33),
        ),
        (
            "Aciertos en el repaso tras una semana o más",
            informe.retencion,
            Espera::AlMenos(60),
        ),
        (
            "Repasos que se dejan a medias",
            informe.repasos_a_medias,
            Espera::Nada,
        ),
        (
            "Compras en los primeros 90 minutos",
            Cuenta {
                cuantas: pronto,
                total: compras,
            },
            Espera::Nada,
        ),
        (
            "Compras después de las que sobran 3000 monedas",
            informe.con_monedas_de_sobra,
            Espera::Nada,
        ),
    ];
    let filas = filas
        .into_iter()
        .filter(|(_, cuenta, _)| cuenta.total > 0)
        .map(|(que, cuenta, espera)| {
            let como = match (cuenta.parte(), &espera) {
                (_, Espera::Nada) => "—",
                (Some(parte), _) if espera.cumple(parte) => "bien",
                _ => "**mirar**",
            };
            let celdas = vec![
                que.to_string(),
                hoja.parte(cuenta),
                espera.decir(),
                como.to_string(),
            ];
            (cuenta.total, celdas)
        })
        .collect();
    hoja.tabla(&["Señal", "Sale", "Se espera", ""], filas);
}

fn juntar(a: Cuenta, b: Cuenta) -> Cuenta {
    Cuenta {
        cuantas: a.cuantas + b.cuantas,
        total: a.total + b.total,
    }
}

/// Una caja de las dos primeras paradas: `J00`, `01-los-casilleros/...`.
fn es_del_principio(caja: &str) -> bool {
    let numero = caja.trim_start_matches('J').get(..2);
    matches!(numero, Some("00" | "01"))
}

fn por_parada(hoja: &mut Hoja, informe: &Informe) {
    if informe.paradas.is_empty() {
        return;
    }
    hoja.apartado("Parada a parada");
    let espera = Espera::Entre(70, 85);
    let filas = informe
        .paradas
        .iter()
        .map(|(numero, parada)| {
            let casos = parada
                .primeras
                .total
                .max(parada.plan_saltado.total)
                .max(parada.terminada.values().sum());
            let fuera = parada.primeras.total >= hoja.celda
                && parada.primeras.parte().is_some_and(|p| !espera.cumple(p));
            let con_plan = parada.plan_saltado.total >= hoja.celda;
            let cuando: Vec<String> = parada
                .terminada
                .iter()
                .filter(|(_, n)| **n >= hoja.celda)
                .map(|(tramo, n)| format!("{tramo}: {n}"))
                .collect();
            let celdas = vec![
                numero.to_string(),
                format!(
                    "{}{}",
                    hoja.parte(parada.primeras),
                    if fuera { " **mirar**" } else { "" }
                ),
                hoja.parte(parada.plan_saltado),
                segundos(parada.plan_segundos.filter(|_| con_plan)),
                hoja.parte(parada.plan_preguntas),
                match cuando.is_empty() {
                    true => "—".into(),
                    false => cuando.join(", "),
                },
            ];
            (casos, celdas)
        })
        .collect();
    let titulos = [
        "Parada",
        "A la primera (70-85 %)",
        "Se salta el plan",
        "El plan se lee en",
        "Preguntas del plan",
        "Días hasta terminarla",
    ];
    hoja.tabla(&titulos, filas);
}

fn por_caja(hoja: &mut Hoja, informe: &Informe) {
    if informe.cajas.is_empty() {
        return;
    }
    hoja.apartado("Caja a caja");
    let filas = informe
        .cajas
        .iter()
        .map(|(nombre, caja)| {
            let celdas = vec![
                nombre.replace('_', " "),
                hoja.parte(caja.abiertas),
                hoja.parte(caja.con_pista),
                hoja.veces(caja.alarmas),
                segundos(caja.segundos.filter(|_| caja.abiertas.total >= hoja.celda)),
            ];
            (caja.abiertas.total.max(caja.con_pista.total), celdas)
        })
        .collect();
    let titulos = ["Caja", "Se abre", "Ruedas con pista", "Alarmas", "Mediana"];
    hoja.tabla(&titulos, filas);
}

fn lo_demas(hoja: &mut Hoja, informe: &Informe) {
    let cuentas = |mapa: &BTreeMap<&'static str, Cuenta>, hoja: &Hoja| -> Vec<_> {
        mapa.iter()
            .map(|(que, c)| (c.total, vec![que.replace('_', " "), hoja.parte(*c)]))
            .collect()
    };
    if !informe.laminas.is_empty() {
        hoja.apartado("Láminas, por lo que se ve de ellas");
        let mut suyas: Vec<_> = informe.laminas.iter().collect();
        suyas.sort_by(|a, b| {
            let parte = |c: &Cuenta| c.parte().unwrap_or(1.0);
            parte(a.1).total_cmp(&parte(b.1))
        });
        let filas = suyas
            .into_iter()
            .map(|(id, c)| (c.total, vec![id.clone(), hoja.parte(*c)]))
            .collect();
        hoja.tabla(&["Lámina", "Pasos vistos"], filas);
    }
    if !informe.seguridad.is_empty() {
        hoja.apartado("¿Se sabe cuándo se sabe?");
        let filas = cuentas(&informe.seguridad, hoja);
        hoja.tabla(&["Antes de responder", "Luego estaba bien"], filas);
    }
    if !informe.ayudas.is_empty() {
        hoja.apartado("Ayudas ofrecidas");
        let filas = cuentas(&informe.ayudas, hoja);
        hoja.tabla(&["Ayuda", "Se acepta"], filas);
    }
    if !informe.compras.is_empty() {
        hoja.apartado("Cuándo se compra");
        hoja.recuento("Minutos de partida", &informe.compras);
    }
    if !informe.insignias.is_empty() {
        hoja.apartado("Insignias");
        hoja.recuento("Insignia", &informe.insignias);
    }
    if !informe.ajustes.is_empty() {
        hoja.apartado("Ajustes que se cambian");
        hoja.recuento("Ajuste", &informe.ajustes);
    }
    if !informe.taller.is_empty() {
        hoja.apartado("El taller");
        let filas = informe
            .taller
            .iter()
            .map(|(reto, t)| {
                let casos = t.resueltos.total;
                let errores: Vec<String> = t
                    .errores
                    .iter()
                    .filter(|(_, n)| **n >= hoja.celda)
                    .map(|(codigo, n)| format!("{codigo} ({n})"))
                    .collect();
                let compila = t.compilaciones.map_or("—".into(), |n| n.to_string());
                let celdas = vec![
                    reto.clone(),
                    hoja.parte(t.resueltos),
                    compila,
                    match errores.is_empty() {
                        true => "—".into(),
                        false => errores.join(", "),
                    },
                    hoja.veces(t.cortados),
                ];
                (casos, celdas)
            })
            .collect();
        let titulos = [
            "Reto",
            "Se resuelve",
            "Compilaciones",
            "Errores",
            "Cortados por un límite",
        ];
        hoja.tabla(&titulos, filas);
    }
    if !informe.errores.is_empty() {
        hoja.apartado("Errores del juego");
        // Un error es un fallo del juego y no dice nada de nadie: salen todos, aunque haya uno solo.
        let filas = informe
            .errores
            .iter()
            .map(|((error, juego), n)| {
                (
                    hoja.celda,
                    vec![error.clone(), juego.clone(), n.to_string()],
                )
            })
            .collect();
        hoja.tabla(&["Error", "Versión del juego", "Veces"], filas);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use datos_uso::ejemplo::{lote_de_100, uno_de_cada};
    use datos_uso::metricas::{Sesion, calcular};
    use datos_uso::{Hecho, HechoEnSesion};

    fn sesion(hechos: Vec<HechoEnSesion>) -> Sesion {
        let lote = lote_de_100();
        let inicio = hechos.iter().find_map(|h| match &h.hecho {
            Hecho::Inicio(inicio) => Some(inicio.clone()),
            _ => None,
        });
        Sesion {
            plataforma: lote.plataforma,
            juego: lote.juego,
            inicio,
            hechos: hechos
                .into_iter()
                .filter(|h| !matches!(h.hecho, Hecho::Inicio(_)))
                .collect(),
        }
    }

    fn informe(sesiones: &[Sesion], minimos: Minimos) -> String {
        let cabecera = Cabecera {
            titulo: "Prueba".into(),
            origen: "De unas sesiones inventadas.".into(),
            minimos,
            reto: &|_| None,
        };
        redactar(&calcular(sesiones, minimos), &cabecera)
    }

    /// Con los datos de uso, de una sola persona no se puede leer nada.
    #[test]
    fn con_pocos_casos_no_se_dice_nada_de_nadie() {
        let una = [sesion(uno_de_cada())];
        let texto = informe(&una, Minimos::DATOS_DE_USO);
        let ejemplo = &una[0];
        let suyos = ejemplo.hechos.iter().filter_map(|h| match &h.hecho {
            Hecho::Rueda(r) => Some(r.reto.to_string()),
            Hecho::Lamina(l) => Some(l.guion.to_string()),
            Hecho::Insignia(i) => Some(i.logro.to_string()),
            Hecho::Taller(t) => Some(t.reto.to_string()),
            _ => None,
        });
        for id in suyos {
            assert!(!texto.contains(&id), "sale {id}:\n{texto}");
        }
        assert!(texto.contains("No sale ninguna cifra con menos de 10 casos"));
        assert!(texto.contains("Sesiones: 1"));
    }

    /// En tu diario sale todo: es tuyo.
    #[test]
    fn en_el_diario_sale_todo() {
        let texto = informe(&[sesion(uno_de_cada())], Minimos::UNA_PERSONA);
        assert!(!texto.contains("menos de 10"));
        assert!(!texto.contains("Se callan"));
        for apartado in ["## Caja a caja", "## El taller", "## Insignias"] {
            assert!(texto.contains(apartado), "falta {apartado}:\n{texto}");
        }
    }

    /// Con diez veces lo mismo ya se dice, y las tablas salen enteras.
    #[test]
    fn con_casos_de_sobra() {
        let muchas = vec![sesion(uno_de_cada()); 12];
        let texto = informe(&muchas, Minimos::DATOS_DE_USO);
        assert!(texto.contains(" % de 12"), "{texto}");
        for tabla in texto.split("\n\n").filter(|t| t.starts_with('|')) {
            let columnas = |l: &str| l.matches('|').count();
            let primera = columnas(tabla.lines().next().unwrap());
            assert!(tabla.lines().all(|l| columnas(l) == primera), "{tabla}");
        }
    }

    #[test]
    fn las_paradas_del_principio() {
        assert!(es_del_principio("J00") && es_del_principio("01-los-casilleros/hucha"));
        assert!(!es_del_principio("J10") && !es_del_principio("repaso"));
    }
}
