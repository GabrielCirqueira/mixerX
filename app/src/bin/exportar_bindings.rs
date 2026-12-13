//! Gera `web/src/bindings/index.ts` a partir dos comandos, eventos e tipos do Rust.
//!
//! Uso: `make bindings`.

use std::path::Path;
use std::process::ExitCode;

use specta_typescript::Typescript;
use tracing::{error, info};

fn main() -> ExitCode {
    tracing_subscriber::fmt().init();
    let destino = Path::new(env!("CARGO_MANIFEST_DIR")).join("../web/src/bindings/index.ts");
    let typescript =
        Typescript::default().header("// Gerado por `make bindings`. Não edite à mão.\n");
    match mixerx_lib::especificacao().export(typescript, &destino) {
        Ok(()) => {
            info!(destino = %destino.display(), "bindings.gerados");
            ExitCode::SUCCESS
        }
        Err(erro) => {
            error!(%erro, "bindings.falhou");
            ExitCode::FAILURE
        }
    }
}
