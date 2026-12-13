//! Supressão de ruído por IA (DeepFilterNet3).
//!
//! A inferência aloca a cada quadro, então [`modelo::ModeloRuido`] **nunca** roda no
//! callback de áudio: o motor a executa numa thread dedicada (`motor::inferencia`).

pub mod modelo;
