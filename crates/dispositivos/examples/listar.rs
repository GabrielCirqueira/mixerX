//! Lista microfones, saídas e o VB-Cable: `cargo run -p dispositivos --example listar`.

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "exemplo de linha de comando para diagnóstico, não é código de produção"
)]

use dispositivos::{
    backend_padrao, detectar_cabo_virtual, escolher_configuracao, listar_entradas, listar_saidas,
    ErroDispositivo, InfoDispositivo, Preferencia,
};

fn imprimir(titulo: &str, dispositivos: &[InfoDispositivo]) {
    println!("\n== {titulo} ({}) ==", dispositivos.len());
    for dispositivo in dispositivos {
        let marca = if dispositivo.padrao { " [padrão]" } else { "" };
        println!("- {}{marca}", dispositivo.nome);
        println!("    id:       {}", dispositivo.id);
        println!("    taxas:    {:?} Hz", dispositivo.taxas_suportadas_hz);
        println!("    canais:   {:?}", dispositivo.canais);
        println!("    formatos: {:?}", dispositivo.formatos);
        match escolher_configuracao(dispositivo, Preferencia::para(dispositivo.tipo)) {
            Ok(escolhida) => println!(
                "    escolhida: {} Hz, {} canal(is), {:?}",
                escolhida.taxa_hz, escolhida.canais, escolhida.formato
            ),
            Err(erro) => println!("    escolhida: {erro}"),
        }
    }
}

fn executar() -> Result<(), ErroDispositivo> {
    println!("Backend: {}", backend_padrao());
    imprimir("Microfones (sem o VB-Cable)", &listar_entradas()?);
    imprimir("Saídas", &listar_saidas()?);
    match detectar_cabo_virtual() {
        Ok(cabo) => println!("\nVB-Cable: {} ({})", cabo.nome, cabo.id),
        Err(erro) => println!("\nVB-Cable: {erro}"),
    }
    Ok(())
}

fn main() {
    if let Err(erro) = executar() {
        eprintln!("Erro: {erro}");
    }
}
