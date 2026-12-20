//! El único sitio que lee cabeceras de la petición (regla 1 del Worker, 6.11.6).
//!
//! El Worker solo lee `Content-Type`, `Content-Length` y `Origin`. No lee `CF-Connecting-IP`,
//! `User-Agent`, `Accept-Language`, `Referer`, *cookies* ni el objeto `cf` (país, ciudad, red). Para
//! que no se pueda leer otra por descuido, la cabecera es un enum cerrado y nadie más llama a
//! `Request::headers()`: lo comprueban `pruebas/codigo.test.mjs` (que busca en el código) y
//! `pruebas/worker.test.mjs` (que espía las lecturas de verdad con el Worker en marcha).

use worker::Request;

/// Las tres cabeceras que el Worker puede leer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cabecera {
    ContentType,
    ContentLength,
    Origin,
}

impl Cabecera {
    fn nombre(self) -> &'static str {
        match self {
            Cabecera::ContentType => "content-type",
            Cabecera::ContentLength => "content-length",
            Cabecera::Origin => "origin",
        }
    }
}

/// Lee una de las tres cabeceras permitidas.
pub fn leer(peticion: &Request, cabecera: Cabecera) -> Option<String> {
    peticion.headers().get(cabecera.nombre()).ok().flatten()
}
