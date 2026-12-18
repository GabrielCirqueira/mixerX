# Build e instalador

## Gerar

```powershell
npm --prefix web ci
cd app
npx --prefix ../web tauri build --bundles nsis
```

Saída no Windows: `target/release/bundle/nsis/MixerX_X.Y.Z_x64-setup.exe`. No Linux a CI gera `MixerX_X.Y.Z_amd64.deb` e `MixerX_X.Y.Z_amd64.AppImage`. Em tags `v*`, publica a release. O app instalado também se atualiza sozinho: [ATUALIZACAO.md](../funcionalidades/ATUALIZACAO.md).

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

1. Escreva a seção `## [X.Y.Z]` no `CHANGELOG.md`.
2. `make release VERSAO=X.Y.Z` troca as três, faz o commit e cria a tag.
3. `git push origin main && git push origin vX.Y.Z`.
