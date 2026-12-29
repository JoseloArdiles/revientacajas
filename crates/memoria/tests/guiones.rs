//! Los guiones de `contenido/distritos/*/guiones/`: que están bien escritos y las instantáneas de
//! cada paso (plan 6.9.6: «cada paso de cada guion tiene una instantánea de su disposición a 480 y a
//! 320»).
//!
//! Las instantáneas son texto, para que un cambio se lea en la revisión como un *diff* normal.
//! Si cambias el motor a propósito: `cargo insta review` (o `INSTA_UPDATE=always cargo test -p
//! memoria`) y revisa el *diff* antes de aceptarlo.

mod comun;

use std::fmt::Write;

use comun::guiones;
use memoria::disponer::{Disposicion, Marca, Pieza};
use memoria::escena::{Contenido, Escena, EstadoCasillero, EstadoTaquilla, FormaTaquilla};
use memoria::{preparar, resolver, validar};

#[test]
fn los_guiones_estan_bien_escritos() {
    let todos = guiones();
    assert!(
        todos.len() >= 2,
        "están G05-mover-string y el de &mut doble"
    );
    for (nombre, guion) in todos {
        let problemas = validar(&guion);
        assert!(
            problemas.is_empty(),
            "{nombre}:\n- {}",
            problemas.join("\n- ")
        );
        resolver(&guion).unwrap_or_else(|e| panic!("{nombre}: {e}"));
    }
}

#[test]
fn instantaneas_de_las_escenas() {
    for (nombre, guion) in guiones() {
        let resuelto = resolver(&guion).unwrap();
        let mut texto = String::new();
        for paso in &resuelto.pasos {
            writeln!(texto, "── Paso {} · línea {}", paso.numero, paso.linea).unwrap();
            if paso.despues_del_error {
                writeln!(texto, "   (lo que vendría después)").unwrap();
            }
            writeln!(texto, "   {}", paso.texto_equivalente).unwrap();
            describir_escena(&paso.escena, &mut texto);
        }
        for cinta in &resuelto.cintas {
            writeln!(
                texto,
                "cinta {} ({:?}, {:?}): líneas {} a {}{}",
                cinta.pase,
                cinta.variable,
                cinta.tipo,
                cinta.desde,
                cinta.hasta,
                (cinta.hilo.as_ref()).map_or(String::new(), |hilo| format!(
                    ", atada con {hilo} a {}",
                    cinta.atado.join(" y ")
                ))
            )
            .unwrap();
        }
        insta::assert_snapshot!(format!("{nombre}-escenas"), texto);
    }
}

/// Los dos anchos que pide la web.
#[test]
fn instantaneas_de_la_disposicion_a_480_y_320() {
    instantaneas_de_la_disposicion(&[480, 320]);
}

/// Los demás del plan (6.9.6): el primero que pone las zonas lado a lado, el de una tableta y el de un escritorio.
#[test]
fn instantaneas_de_la_disposicion_a_360_768_y_1280() {
    instantaneas_de_la_disposicion(&[360, 768, 1280]);
}

fn instantaneas_de_la_disposicion(anchos: &[i32]) {
    for (nombre, guion) in guiones() {
        for &ancho in anchos {
            let lamina = preparar(&guion, ancho).unwrap();
            let mut texto = format!(
                "{} a {} de ancho, {} de alto\n",
                lamina.id, lamina.ancho, lamina.alto
            );
            for paso in &lamina.pasos {
                writeln!(texto, "── Paso {} · línea {}", paso.numero, paso.linea).unwrap();
                describir_disposicion(&paso.disposicion, &mut texto);
            }
            insta::assert_snapshot!(format!("{nombre}-disposicion-{ancho}"), texto);
        }
    }
}

#[test]
fn resolver_es_determinista() {
    for (nombre, guion) in guiones() {
        let a = preparar(&guion, 480).unwrap();
        let b = preparar(&guion, 480).unwrap();
        assert_eq!(a, b, "{nombre}");
    }
}

#[test]
fn las_piezas_conservan_su_id_entre_pasos() {
    // La llave de `botin` es la misma pieza cuando pasa a `maleta`: solo cambian sus coordenadas.
    let (_, guion) = guiones()
        .into_iter()
        .find(|(n, _)| n == "G05-mover-string")
        .unwrap();
    let lamina = preparar(&guion, 480).unwrap();
    let llave = |paso: usize| {
        lamina.pasos[paso]
            .disposicion
            .nodos
            .iter()
            .find(|n| matches!(n.pieza, Pieza::Llave { .. }))
            .map(|n| (n.id.clone(), n.x, n.y))
            .unwrap()
    };
    let (id_antes, _, y_antes) = llave(1);
    let (id_despues, _, y_despues) = llave(2);
    assert_eq!(id_antes, id_despues, "la misma llave");
    assert!(
        y_despues > y_antes,
        "baja del casillero de `botin` al de `maleta`"
    );
}

/// Un resumen de la escena, una pieza por línea.
fn describir_escena(e: &Escena, texto: &mut String) {
    for b in &e.bandejas {
        writeln!(texto, "   bandeja {} de {}", b.id, b.funcion).unwrap();
        for (i, a) in b.ambitos.iter().enumerate() {
            if i > 0 {
                writeln!(texto, "     bloque {} (línea {})", a.id, a.linea_apertura).unwrap();
            }
            for c in &a.casilleros {
                let estado = match c.estado {
                    EstadoCasillero::SinValor => "sin valor".to_string(),
                    EstadoCasillero::Vivo => "vivo".to_string(),
                    EstadoCasillero::Movido { linea } => format!("movido en la línea {linea}"),
                };
                let contenido = match &c.contenido {
                    Contenido::Nada => "gancho vacío".to_string(),
                    Contenido::Valor { texto } => format!("valor {texto}"),
                    Contenido::Llave { llave, taquilla } => format!("llave {llave} de {taquilla}"),
                    Contenido::Pase { pase } => format!("pase {pase}"),
                    otro => e.escrito(otro),
                };
                writeln!(
                    texto,
                    "     {} {}{}: {}{}, {estado}, {contenido}",
                    c.id,
                    if c.mutable { "mut " } else { "" },
                    c.nombre,
                    c.tipo,
                    if c.tapado { " (tapado)" } else { "" }
                )
                .unwrap();
            }
        }
    }
    for t in &e.taquillas {
        let estado = match t.estado {
            EstadoTaquilla::Ocupada => "ocupada".to_string(),
            EstadoTaquilla::Vaciada { linea } => format!("vaciada en la línea {linea}"),
        };
        let contenido = match &t.forma {
            FormaTaquilla::Texto { texto } => format!("«{texto}»"),
            FormaTaquilla::Estante { elementos } => {
                let elementos: Vec<String> = elementos.iter().map(|c| e.escrito(c)).collect();
                format!("[{}]", elementos.join(", "))
            }
            FormaTaquilla::Guardarropa { perchas } => {
                let perchas = perchas
                    .iter()
                    .map(|p| format!("{}: {}", e.escrito(&p.clave), e.escrito(&p.valor)));
                format!("{{{}}}", perchas.collect::<Vec<_>>().join(", "))
            }
        };
        writeln!(
            texto,
            "   taquilla {} n.º {:02}: {contenido}, {} de {:?}, {estado}",
            t.id, t.numero, t.ocupado, t.capacidad
        )
        .unwrap();
    }
    for p in &e.pases {
        writeln!(
            texto,
            "   pase {} {:?} sobre {:?}, titular {:?}, cinta {}-{}{}",
            p.id,
            p.tipo,
            p.sobre,
            p.titular,
            p.desde,
            p.ultimo_uso,
            if p.vivo { "" } else { ", caducado" }
        )
        .unwrap();
    }
    for t in &e.talleres {
        let copia = |si: bool| if si { " (fotocopia)" } else { "" };
        let entra = t.entra.iter().map(|(v, si)| format!("{v}{}", copia(*si)));
        writeln!(
            texto,
            "   taller {} de {} ({}) -> «{}»: entra [{}], sale {:?}",
            t.id,
            t.nombre,
            t.ventanillas.join(", "),
            t.retorno,
            entra.collect::<Vec<_>>().join(", "),
            t.sale.as_ref().map(|c| e.escrito(c))
        )
        .unwrap();
    }
    for (de, a) in &e.viajes {
        writeln!(texto, "   viaje de {de} a {a}").unwrap();
    }
    if let Some(error) = &e.conflicto {
        writeln!(
            texto,
            "   ✕ {} en la línea {}, relacionadas {:?}, culpable {:?}, piezas {:?}",
            error.codigo,
            error.linea,
            error.relacionadas,
            error.culpable,
            error.piezas_relacionadas
        )
        .unwrap();
    }
}

/// La disposición, una pieza por línea: id, clase, caja, halo y marca.
fn describir_disposicion(d: &Disposicion, texto: &mut String) {
    for n in &d.nodos {
        let clase = match &n.pieza {
            Pieza::Zona { titulo, .. } => format!("zona «{titulo}»"),
            Pieza::Bandeja { funcion } => format!("bandeja de {funcion}"),
            Pieza::Ambito { linea } => format!("bloque de la línea {linea}"),
            Pieza::Casillero {
                nombre,
                estado,
                molde,
                posicion,
                ..
            } => {
                let pie = molde.as_ref().map_or(String::new(), |m| {
                    let regla = m.regla.as_ref().map_or(String::new(), |r| {
                        let aguja = r.aguja.map_or(String::new(), |a| format!(", aguja en {a}"));
                        format!("; regla de {} en {}{aguja}", r.ancho, r.x)
                    });
                    format!(" [{}{regla}]", m.renglones.join(" / "))
                });
                let dial = posicion.map_or(String::new(), |(cual, de)| {
                    format!(" [posición {} de {de}]", cual + 1)
                });
                format!("casillero {nombre} {estado:?}{pie}{dial}")
            }
            Pieza::Taquilla { numero, celdas, .. } => {
                let letras: String = celdas.iter().map(|c| c.texto.as_str()).collect();
                format!(
                    "taquilla {numero:02} «{letras}» ({} casillas)",
                    celdas.len()
                )
            }
            Pieza::Llave { taquilla } => format!("llave de la {taquilla:02}"),
            Pieza::Pase { tipo, vivo, .. } => {
                format!("pase {tipo:?}{}", if *vivo { "" } else { " caducado" })
            }
            Pieza::Campo { nombre, valor, .. } => format!("campo {nombre} {valor:?}"),
            Pieza::Ventanilla { tipo } => format!("ventanilla {tipo:?}"),
            Pieza::Rotulo { texto, celdas } if celdas.is_empty() => format!("rótulo «{texto}»"),
            Pieza::Rotulo { texto, celdas } => format!("cinta «{texto}» ({})", celdas.len()),
            Pieza::Casilla {
                etiqueta,
                tipo,
                valor,
            } => {
                let tipo = tipo.as_ref().map_or(String::new(), |t| format!(" {t}"));
                let valor = valor.as_deref().unwrap_or("no existe");
                format!("casilla {etiqueta}{tipo}: {valor}")
            }
            Pieza::Bascula {
                ruedas, renglones, ..
            } => format!("báscula {} «{}»", ruedas.concat(), renglones.join(" / ")),
            Pieza::Puesto {
                entrada,
                rotulo,
                valor,
                copia,
            } => {
                let cual = if *entrada { "entrada" } else { "salida" };
                let copia = if *copia { " (fotocopia)" } else { "" };
                format!("{cual} «{rotulo}» {valor:?}{copia}")
            }
            Pieza::Selector {
                titulo,
                posiciones,
                actual,
                ..
            } => {
                let marcada = |n| if *actual == Some(n) { "▸" } else { "" };
                let posiciones = posiciones.iter().enumerate();
                let posiciones: Vec<String> = posiciones
                    .map(|(n, p)| format!("{}{}", marcada(n), p.texto))
                    .collect();
                format!("selector {titulo}: {}", posiciones.join(" · "))
            }
            Pieza::Boca { rotulo, valor } => format!("boca «{rotulo}» {valor:?}"),
            Pieza::Rampa {
                estado,
                titulo,
                detalle,
                ..
            } => format!(
                "rampa {estado:?} «{}» {}",
                titulo.join(" "),
                detalle.join(" ")
            ),
            Pieza::Salida { de_largo } => format!("salida del tubo ({de_largo})"),
            Pieza::Ficha { valor } => format!("ficha {valor}"),
            Pieza::Despacho {
                despacho,
                nombre,
                nota,
                publico,
                estado,
            } => {
                let publico = if *publico { " pub" } else { "" };
                let nota = nota.as_ref().map_or(String::new(), |n| format!(" ({n})"));
                format!("{despacho:?}{publico} {nombre}{nota} {estado:?}")
            }
            Pieza::Gremio {
                gremio,
                titulo,
                nota,
                lista,
                estado,
            } => {
                let lista = lista.iter().map(|h| {
                    let activa = if h.activa { "»" } else { "" };
                    format!(" [{activa}{} {:?}]", h.nombre, h.como)
                });
                format!(
                    "{gremio:?} {titulo} ({nota}) {estado:?}{}",
                    lista.collect::<String>()
                )
            }
            Pieza::Firma {
                titulo,
                cabos,
                salida,
                sellos,
                estado,
            } => {
                let cabos = cabos.iter().chain(salida).map(|c| {
                    let sale = match c.sale {
                        Some(true) => " sale",
                        Some(false) => " sale ✕",
                        None => "",
                    };
                    format!(" [{} {}{sale}]", c.texto, c.hilos.join(" "))
                });
                format!(
                    "firma {titulo} {estado:?}{} {sellos:?}",
                    cabos.collect::<String>()
                )
            }
            Pieza::Camino { puntos, cortado } => {
                let puntos = puntos.iter().map(|p| format!("{},{}", p.x, p.y));
                let final_ = if *cortado { "✕" } else { "→" };
                format!("camino {} {final_}", puntos.collect::<Vec<_>>().join(" "))
            }
            Pieza::Tarjeta {
                tarjeta, titulo, ..
            } => format!("tarjeta {tarjeta:?} «{}»", titulo.join(" ")),
        };
        let marca = match n.marca {
            Marca::Ninguna => "",
            Marca::Culpable => " ✕",
            Marca::Relacionada => " realce",
            Marca::Alumbrada => " linterna",
        };
        writeln!(
            texto,
            "   {:<14} {:<42} ({}, {}) {}×{}{}{marca}",
            n.id,
            clase,
            n.x,
            n.y,
            n.ancho,
            n.alto,
            if n.halo { " halo" } else { "" }
        )
        .unwrap();
    }
    for c in &d.conectores {
        writeln!(
            texto,
            "   {:<14} {:?}: ({}, {}) → ({}, {})",
            c.id, c.clase, c.desde.x, c.desde.y, c.hasta.x, c.hasta.y
        )
        .unwrap();
    }
}
