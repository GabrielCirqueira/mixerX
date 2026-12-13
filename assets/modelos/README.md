# Modelos de IA

| Arquivo | Origem | Licença | SHA-256 |
| :--- | :--- | :--- | :--- |
| `DeepFilterNet3_onnx.tar.gz` | [DeepFilterNet](https://github.com/Rikorose/DeepFilterNet), tag `v0.5.6`, `models/DeepFilterNet3_onnx.tar.gz` (sem alterações) | MIT ou Apache-2.0 (Hendrik Schröter) | `c94d91f70911001c946e0fabb4aa9adc37045f45a03b56008cb0c8244cb63616` |

O modelo é embutido no executável (`include_bytes!` em `crates/dsp/src/ruido/modelo.rs`) e nunca
é baixado em execução. Para trocar de versão, substitua o arquivo, atualize a tabela e a tag do
`deep_filter` no `Cargo.toml` do workspace juntos (ver `docs/decisoes/003-deepfilternet.md`).
