//! Binário principal do aplicativo desktop MixerX.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mixerx_lib::executar();
}
