# Build e instalador

## Gerar

```powershell
npm --prefix web ci
cd app
npx --prefix ../web tauri build --bundles nsis
```

Saída: `target/release/bundle/nsis/MixerX_1.0.0_x64-setup.exe`. A CI gera o mesmo arquivo como artefato e, em tags `v*`, publica a release.

## O que o instalador faz (`app/tauri.conf.json` → `bundle`)

| Item | Valor |
| :--- | :--- |
| Formato | NSIS, instalação por usuário (`installMode: currentUser`, sem administrador) |
| Idioma | Português do Brasil |
| Nome e ícone | "MixerX", `icons/icon.ico` |
| Menu Iniciar | Pasta "MixerX" |
| Modelo de IA | Embutido no executável (`include_bytes!` de `assets/modelos/DeepFilterNet3_onnx.tar.gz`): nada a copiar |
| WebView2 | Baixado pelo instalador se faltar (padrão do Tauri) |
| Desinstalar | Remove o app; a caixa "Apagar dados do aplicativo" apaga `%APPDATA%\com.cirqueirax.mixerx` (presets e configuração) |

O VB-Cable **não** é empacotado (licença da VB-Audio): o primeiro uso detecta e leva ao download oficial.

## Versão

Única para o workspace: `Cargo.toml` (`[workspace.package] version`), `app/tauri.conf.json` (`version`) e `web/package.json`. Ao lançar:

1. Atualize as três e o `CHANGELOG.md`.
2. `git tag v1.0.0 && git push origin v1.0.0`.
