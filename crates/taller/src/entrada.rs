//! La entrada de un programa que se juega línea a línea, como en la terminal.
//!
//! Las etapas de `examples/` leen el teclado. En vez de dejar el programa parado esperando, el taller
//! lo ejecuta con lo que se ha escrito **hasta ahora**. Cuando pide una línea que todavía no existe,
//! se corta ahí ([`FinPrograma::EsperaEntrada`]) y se enseña lo que lleva escrito. Al llegar otra
//! línea se ejecuta de nuevo desde el principio, con una línea más. Como el azar y los relojes son
//! fijos, repite exactamente lo mismo y sigue: quien juega no nota la diferencia.
//!
//! [`FinPrograma::EsperaEntrada`]: crate::ejecutar::FinPrograma::EsperaEntrada

use bytes::Bytes;
use tokio::io::AsyncRead;
use wasmtime_wasi::async_trait;
use wasmtime_wasi::cli::{IsTerminal, StdinStream};
use wasmtime_wasi::p2::pipe::MemoryInputPipe;
use wasmtime_wasi::p2::{InputStream, Pollable, StreamError};

/// El programa ha pedido más entrada de la que hay.
#[derive(Debug)]
pub(crate) struct FaltaEntrada;

impl std::fmt::Display for FaltaEntrada {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("el programa espera que escribas algo")
    }
}

impl std::error::Error for FaltaEntrada {}

/// Lo escrito hasta ahora. Las copias comparten por dónde va la lectura.
#[derive(Clone)]
pub(crate) struct EntradaViva(MemoryInputPipe);

impl EntradaViva {
    pub fn nueva(texto: Vec<u8>) -> EntradaViva {
        EntradaViva(MemoryInputPipe::new(texto))
    }
}

impl IsTerminal for EntradaViva {
    fn is_terminal(&self) -> bool {
        false
    }
}

impl StdinStream for EntradaViva {
    fn async_stream(&self) -> Box<dyn AsyncRead + Send + Sync> {
        Box::new(self.0.clone())
    }

    fn p2_stream(&self) -> Box<dyn InputStream> {
        Box::new(self.clone())
    }
}

#[async_trait]
impl InputStream for EntradaViva {
    fn read(&mut self, cuantos: usize) -> Result<Bytes, StreamError> {
        match self.0.read(cuantos) {
            // Se acabó lo escrito: se corta el programa entero en lugar de decirle «fin».
            Err(StreamError::Closed) => Err(StreamError::Trap(FaltaEntrada.into())),
            otro => otro,
        }
    }
}

#[async_trait]
impl Pollable for EntradaViva {
    async fn ready(&mut self) {}
}
