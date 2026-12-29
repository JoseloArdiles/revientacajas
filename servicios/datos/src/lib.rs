//! # El Worker de datos de uso (`revientacajas-datos`)
//!
//! Recibe los lotes de hechos, los valida con el *crate* `datos-uso` y los guarda en D1 (plan
//! maestro 6.11.6, «El Worker de datos»). Spike S12.
//!
//! | Ruta | Qué hace |
//! |---|---|
//! | `POST /datos/v1/lotes` | Valida el lote y lo guarda en una transacción (un `batch`) |
//! | `POST /datos/v1/borrar` | Borra hasta 100 sesiones en dos pasos |
//! | Cron diario | Suma los totales de los meses que han terminado y borra lo que tiene más de 180 días |
//!
//! Reglas que cumple el código: solo lee `Content-Type`, `Content-Length` y `Origin`
//! ([`cabeceras`]); no escribe registros (ni `console_log!` ni nada parecido); no ejecuta nada de lo
//! que recibe; sin CORS; con `RECOGIDA` distinto de `"abierta"` responde `410` a todo lote.

mod cabeceras;
pub mod consultas;

use cabeceras::{Cabecera, leer};
use consultas::*;
use datos_uso::dias::dia_utc;
use datos_uso::{Hecho, Lote, MAX_BYTES, MAX_LOTES, PeticionBorrar};
use serde::Deserialize;
use serde_json::json;
use worker::wasm_bindgen::JsValue;
use worker::*;

const RUTA_LOTES: &str = "/datos/v1/lotes";
const RUTA_BORRAR: &str = "/datos/v1/borrar";
const BASE: &str = "DATOS";

#[event(fetch)]
async fn atender(mut peticion: Request, env: Env, _ctx: Context) -> Result<Response> {
    let ruta = peticion.path();
    if ruta != RUTA_LOTES && ruta != RUTA_BORRAR {
        return responder(404, json!({ "error": "ruta" }), &[]);
    }
    if peticion.method() != Method::Post {
        return responder(405, json!({ "error": "metodo" }), &[("allow", "POST")]);
    }
    // Sin CORS: una petición de otro origen del navegador se rechaza. El escritorio no manda Origin.
    if let Some(origen) = leer(&peticion, Cabecera::Origin)
        && !origenes_permitidos(&env).contains(&origen)
    {
        return responder(403, json!({ "error": "origen" }), &[]);
    }
    if ruta == RUTA_LOTES && texto_de(&env, "RECOGIDA").as_deref() != Some("abierta") {
        return responder(410, json!({ "recogida": "cerrada" }), &[]);
    }
    let cuerpo = match leer_cuerpo(&mut peticion).await? {
        Ok(cuerpo) => cuerpo,
        Err(respuesta) => return Ok(respuesta),
    };
    let base = env.d1(BASE)?;
    let ahora = Date::now().as_millis() as i64;
    let resultado = if ruta == RUTA_LOTES {
        recibir_lote(&base, &cuerpo, ahora).await
    } else {
        borrar(&base, &cuerpo).await
    };
    match resultado {
        Ok(respuesta) => Ok(respuesta),
        Err(error) => error_de_base(&error, ahora),
    }
}

#[event(scheduled)]
async fn retencion(_evento: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    // Sin registros: si algo falla, el Cron de mañana lo vuelve a intentar. Van aparte porque lo que
    // caduca se borra aunque no se haya podido sumar.
    let _ = sumar_los_meses(&env).await;
    let _ = borrar_lo_antiguo(&env).await;
}

/// Comprueba el tipo y el tamaño antes de leer el cuerpo. `Err` lleva la respuesta de rechazo.
async fn leer_cuerpo(peticion: &mut Request) -> Result<std::result::Result<Vec<u8>, Response>> {
    let tipo = leer(peticion, Cabecera::ContentType).unwrap_or_default();
    let es_json = tipo
        .split(';')
        .next()
        .is_some_and(|t| t.trim().eq_ignore_ascii_case("application/json"));
    if !es_json {
        return Ok(Err(responder(415, json!({ "error": "tipo" }), &[])?));
    }
    let Some(longitud) =
        leer(peticion, Cabecera::ContentLength).and_then(|l| l.trim().parse::<usize>().ok())
    else {
        return Ok(Err(responder(411, json!({ "error": "longitud" }), &[])?));
    };
    if longitud > MAX_BYTES {
        return Ok(Err(responder(413, json!({ "error": "tamano" }), &[])?));
    }
    let cuerpo = peticion.bytes().await?;
    if cuerpo.len() > MAX_BYTES {
        return Ok(Err(responder(413, json!({ "error": "tamano" }), &[])?));
    }
    Ok(Ok(cuerpo))
}

#[derive(Deserialize)]
struct Estado {
    dia: Option<String>,
    lotes: Option<i64>,
    filas: Option<i64>,
    sesiones: Option<i64>,
}

/// `POST /datos/v1/lotes`: dos llamadas a D1, una lectura y un `batch` (una transacción).
async fn recibir_lote(base: &D1Database, cuerpo: &[u8], ahora: i64) -> Result<Response> {
    let lote = match Lote::desde_json(cuerpo) {
        Ok(lote) => lote,
        // El cliente descarta el lote: es un fallo del juego. No se dice qué falló.
        Err(_) => return responder(400, json!({ "error": "esquema" }), &[]),
    };
    let hoy = dia_utc(ahora);
    let sesion = lote.sesion.como_str();

    // 1. El estado de la sesión y el cupo del día.
    let lectura = base
        .prepare(LEER_ESTADO)
        .bind(&[sesion.into(), hoy.as_str().into()])?
        .all()
        .await?;
    let tamano = lectura.meta()?.and_then(|m| m.size_after).unwrap_or(0) as u64;
    let estado: Estado = lectura.results()?.into_iter().next().unwrap_or(Estado {
        dia: None,
        lotes: None,
        filas: None,
        sesiones: None,
    });
    let nueva = estado.dia.is_none();
    if estado.lotes.unwrap_or(0) >= MAX_LOTES as i64 {
        return responder(400, json!({ "error": "limite" }), &[]);
    }
    if tamano > TOPE_BYTES_BASE
        || estado.filas.unwrap_or(0) >= CUPO_FILAS
        || (nueva && estado.sesiones.unwrap_or(0) >= CUPO_SESIONES)
    {
        return cupo_agotado(ahora);
    }
    let dia = estado.dia.unwrap_or_else(|| hoy.clone());

    // 2. La sesión, los hechos y el cupo, en un solo batch.
    let inicio = lote.hechos.iter().find_map(|h| match &h.hecho {
        Hecho::Inicio(i) => serde_json::to_string(i).ok(),
        _ => None,
    });
    let hechos = hechos_a_guardar(&lote.hechos);
    let mut sentencias = Vec::with_capacity(2 + hechos.len() / HECHOS_POR_SENTENCIA + 1);
    sentencias.push(base.prepare(GUARDAR_SESION).bind(&[
        sesion.into(),
        dia.as_str().into(),
        lote.esquema.into(),
        lote.consentimiento.into(),
        lote.plataforma.como_str().into(),
        lote.juego.como_str().into(),
        lote.contenido.como_str().into(),
        inicio.map(JsValue::from).unwrap_or(JsValue::NULL),
    ])?);
    for insercion in insertar_hechos(&hechos) {
        let mut parametros: Vec<JsValue> = vec![dia.as_str().into(), sesion.into()];
        parametros.extend(
            insercion
                .parametros
                .into_iter()
                .map(|p| p.map(JsValue::from).unwrap_or(JsValue::NULL)),
        );
        sentencias.push(base.prepare(insercion.sql).bind(&parametros)?);
    }
    let filas = hechos.len() + 2; // los hechos, la sesión y el cupo
    sentencias.push(base.prepare(SUMAR_CUPO).bind(&[
        hoy.as_str().into(),
        (filas as f64).into(),
        (nueva as u8 as f64).into(),
    ])?);
    base.batch(sentencias).await?;

    responder(202, json!({ "recibidos": lote.hechos.len() }), &[])
}

#[derive(Deserialize)]
struct SesionGuardada {
    id: String,
    dia: String,
}

/// `POST /datos/v1/borrar`: primero el día de cada sesión, después un `batch` que borra por clave.
async fn borrar(base: &D1Database, cuerpo: &[u8]) -> Result<Response> {
    let peticion = match PeticionBorrar::desde_json(cuerpo) {
        Ok(p) => p,
        Err(_) => return responder(400, json!({ "error": "esquema" }), &[]),
    };
    let ids: Vec<JsValue> = peticion
        .sesiones
        .iter()
        .map(|s| JsValue::from(s.como_str()))
        .collect();
    let encontradas: Vec<SesionGuardada> = base
        .prepare(buscar_sesiones(ids.len()))
        .bind(&ids)?
        .all()
        .await?
        .results()?;
    if encontradas.is_empty() {
        return responder(200, json!({ "borradas": 0 }), &[]);
    }
    let mut sentencias = Vec::with_capacity(encontradas.len() + 1);
    for s in &encontradas {
        sentencias.push(
            base.prepare(BORRAR_HECHOS_DE_SESION)
                .bind(&[s.dia.as_str().into(), s.id.as_str().into()])?,
        );
    }
    let ids: Vec<JsValue> = encontradas
        .iter()
        .map(|s| JsValue::from(s.id.as_str()))
        .collect();
    sentencias.push(base.prepare(borrar_sesiones(ids.len())).bind(&ids)?);
    base.batch(sentencias).await?;
    responder(200, json!({ "borradas": encontradas.len() }), &[])
}

/// El Cron: los totales de los últimos meses completos que falten (WE07).
async fn sumar_los_meses(env: &Env) -> Result<()> {
    let base = env.d1(BASE)?;
    let hoy = dia_utc(Date::now().as_millis() as i64);
    for atras in 1..=MESES_POR_SUMAR {
        let mes = mes_de_hace(&hoy, atras);
        let desde = format!("{mes}-01");
        let hasta = format!("{}-01", mes_de_hace(&hoy, atras - 1));
        base.prepare(SUMAR_MES)
            .bind(&[mes.into(), desde.into(), hasta.into()])?
            .run()
            .await?;
    }
    Ok(())
}

/// El Cron: hechos y sesiones de hace más de 180 días; el cupo, de hace más de 7; los totales, de hace
/// más de 3 años.
async fn borrar_lo_antiguo(env: &Env) -> Result<()> {
    let base = env.d1(BASE)?;
    let ahora = Date::now().as_millis() as i64;
    let limite = dia_utc(ahora - DIAS_RETENCION * 86_400_000);
    let limite_cupo = dia_utc(ahora - DIAS_CUPO * 86_400_000);
    let primer_mes = mes_de_hace(&dia_utc(ahora), MESES_DE_TOTALES);
    let mut sentencias = RETENCION
        .iter()
        .map(|sql| base.prepare(*sql).bind(&[limite.as_str().into()]))
        .collect::<Result<Vec<_>>>()?;
    sentencias.push(
        base.prepare(RETENCION_CUPO)
            .bind(&[limite_cupo.as_str().into()])?,
    );
    sentencias.push(
        base.prepare(RETENCION_TOTALES)
            .bind(&[primer_mes.as_str().into()])?,
    );
    base.batch(sentencias).await?;
    Ok(())
}

/// Un error de D1. Si parece el de la cuota diaria, `503 {"error": "cupo"}` hasta las 00:00 UTC
/// [sin verificar: el texto exacto del error de cuota de D1; en local no se puede provocar].
fn error_de_base(error: &Error, ahora: i64) -> Result<Response> {
    let texto = error.to_string().to_ascii_lowercase();
    if texto.contains("exceeded") || texto.contains("limit") || texto.contains("quota") {
        cupo_agotado(ahora)
    } else {
        responder(503, json!({ "error": "base" }), &[("retry-after", "60")])
    }
}

fn cupo_agotado(ahora: i64) -> Result<Response> {
    let espera = segundos_hasta_medianoche(ahora).to_string();
    responder(
        503,
        json!({ "error": "cupo" }),
        &[("retry-after", espera.as_str())],
    )
}

/// Todas las respuestas: JSON, sin caché y sin adivinar el tipo (regla 8 del Worker).
fn responder(estado: u16, cuerpo: serde_json::Value, extra: &[(&str, &str)]) -> Result<Response> {
    let mut respuesta = Response::builder()
        .with_status(estado)
        .with_header("content-type", "application/json")?
        .with_header("cache-control", "no-store")?
        .with_header("x-content-type-options", "nosniff")?;
    for (nombre, valor) in extra {
        respuesta = respuesta.with_header(nombre, valor)?;
    }
    Ok(respuesta.fixed(cuerpo.to_string().into_bytes()))
}

fn texto_de(env: &Env, nombre: &str) -> Option<String> {
    env.var(nombre).ok().map(|v| v.to_string())
}

/// Los orígenes del juego (`ORIGENES`, separados por comas). Sin la variable, ninguno.
fn origenes_permitidos(env: &Env) -> Vec<String> {
    texto_de(env, "ORIGENES")
        .map(|v| {
            v.split(',')
                .map(|o| o.trim().to_owned())
                .filter(|o| !o.is_empty())
                .collect()
        })
        .unwrap_or_default()
}
