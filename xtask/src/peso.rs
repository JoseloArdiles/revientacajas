//! Cuánto pesa un archivo comprimido con brotli, tal como lo sirve Cloudflare. Los presupuestos del
//! plan (6.12.1 y canon d.17) se miden así.
//!
//! **Rust que se ve aquí:** en [`con_brotli`], el bloque `{ }` está para que `escritor` termine
//! antes. Al salir de ámbito escribe lo que le quedaba y devuelve el `&mut`; hasta entonces no se
//! puede mirar cuánto mide `comprimido` (paradas 5 y 6).

use std::io::Write;

/// Bytes de `datos` comprimidos. Calidad 11 y ventana 22: lo que usa Cloudflare para los archivos
/// estáticos.
pub fn con_brotli(datos: &[u8]) -> Result<u64, String> {
    let mut comprimido = Vec::new();
    {
        let mut escritor = brotli::CompressorWriter::new(&mut comprimido, 4096, 11, 22);
        escritor.write_all(datos).map_err(|e| e.to_string())?;
    }
    Ok(comprimido.len() as u64)
}

/// `154.0 KB`.
pub fn kb(bytes: u64) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}
