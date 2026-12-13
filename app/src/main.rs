// Evita abrir janela extra de console no Windows em builds de release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mixerx_lib::executar();
}
