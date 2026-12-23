//! # Enviar los datos de uso (plan maestro 6.11.6)
//!
//! Solo existe con la *feature* `datos-uso`, y la interfaz solo lo llama si la partida comparte. La
//! dirección está escrita aquí: la interfaz no puede elegir otra. Antes de salir, el lote pasa por el
//! mismo validador que usa el servidor, que no admite ningún texto libre.

use std::time::Duration;

use datos_uso::{Lote, PeticionBorrar};
use reqwest::Client;
use reqwest::header::CONTENT_TYPE;
use reqwest::redirect::Policy;
use serde::Serialize;

const LOTES: &str = "https://revientacajas.joseardiles.online/datos/v1/lotes";
const BORRAR: &str = "https://revientacajas.joseardiles.online/datos/v1/borrar";
const ESPERA: Duration = Duration::from_secs(15);

/// Lo que contestó el servidor. Qué hacer con cada código lo decide la interfaz, que lleva la cola.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Contestacion {
    pub codigo: u16,
    /// Los segundos que pide esperar (`Retry-After`).
    pub esperar: Option<u32>,
}

/// Envía un lote. Falla si no hay conexión. A un lote que no vale se le contesta aquí mismo, con el código
/// que daría el servidor: así la interfaz lo descarta en vez de volver a intentarlo.
#[tauri::command]
pub async fn datos_uso_enviar(lote: String) -> Result<Contestacion, String> {
    match lote_revisado(&lote) {
        Ok(lote) => enviar(LOTES, lote).await,
        Err(_) => Ok(Contestacion {
            codigo: 400,
            esperar: None,
        }),
    }
}

/// «Borrar lo enviado»: hasta 100 sesiones cada vez.
#[tauri::command]
pub async fn datos_uso_borrar(peticion: String) -> Result<Contestacion, String> {
    let peticion = PeticionBorrar::desde_json(peticion.as_bytes()).map_err(|e| e.to_string())?;
    enviar(BORRAR, en_json(&peticion)?).await
}

/// El lote que sale no es el texto que llegó, sino lo que el validador ha entendido de él: no puede
/// colarse nada más.
fn lote_revisado(texto: &str) -> Result<Vec<u8>, String> {
    let lote = Lote::desde_json(texto.as_bytes()).map_err(|e| e.to_string())?;
    en_json(&lote)
}

fn en_json(que: &impl Serialize) -> Result<Vec<u8>, String> {
    serde_json::to_vec(que).map_err(|e| e.to_string())
}

async fn enviar(direccion: &str, cuerpo: Vec<u8>) -> Result<Contestacion, String> {
    let sin_conexion = |e: reqwest::Error| format!("No se han podido enviar: {}", e.without_url());
    // Sin seguir redirecciones: lo que se comparte no va a ningún otro sitio.
    let cliente = Client::builder()
        .https_only(true)
        .redirect(Policy::none())
        .timeout(ESPERA)
        .build()
        .map_err(sin_conexion)?;
    let respuesta = cliente
        .post(direccion)
        .header(CONTENT_TYPE, "application/json")
        .body(cuerpo)
        .send()
        .await
        .map_err(sin_conexion)?;
    let esperar = respuesta.headers().get("retry-after");
    Ok(Contestacion {
        codigo: respuesta.status().as_u16(),
        esperar: esperar.and_then(|v| v.to_str().ok()?.parse().ok()),
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_sale_lo_que_entiende_el_validador() {
        let lote = datos_uso::ejemplo::lote_de_100();
        let texto = serde_json::to_string_pretty(&lote).unwrap();
        assert_eq!(
            lote_revisado(&texto).unwrap(),
            serde_json::to_vec(&lote).unwrap()
        );
        let con_codigo = texto.replacen('{', "{\"codigo\":\"fn main() {}\",", 1);
        assert!(lote_revisado(&con_codigo).is_err());
        assert!(lote_revisado("").is_err());
    }
}
