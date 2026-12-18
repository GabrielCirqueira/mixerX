# Como publicar uma versão

As versões aparecem na aba **Releases** do GitHub, com os instaladores anexados:

| Arquivo | Para quem |
| :--- | :--- |
| `MixerX_X.Y.Z_x64-setup.exe` | Windows (precisa do VB-Audio Virtual Cable) |
| `MixerX_X.Y.Z_amd64.deb` | Debian, Ubuntu, Mint, Pop!_OS |
| `MixerX_X.Y.Z_amd64.AppImage` | Qualquer outra distro Linux |

## Passo a passo

1. Escreva as novidades no `CHANGELOG.md`, numa seção `## [X.Y.Z] — AAAA-MM-DD`. Esse texto vira a página da release.
2. Envie tudo: `make push COMMIT_WIZARD_FLAGS=--yes`.
3. Crie a versão: `make release VERSAO=X.Y.Z`. O comando troca a versão em `Cargo.toml`, `app/tauri.conf.json` e `web/package.json`, faz o commit e cria a tag `vX.Y.Z`.
4. Publique: `git push origin main && git push origin vX.Y.Z`.

Para obrigar quem já tem o app instalado a atualizar, coloque na seção a linha `Atualização obrigatória: sim`. Sem ela, o sino fica marcado e a pessoa pode deixar para depois. Detalhe em [ATUALIZACAO.md](../funcionalidades/ATUALIZACAO.md).

A partir da tag, a CI (`.github/workflows/ci.yml`):

1. Verifica o projeto no Windows e no Linux.
2. Confere se a tag bate com a versão do projeto.
3. Cria a release como rascunho, com as notas daquela versão tiradas do `CHANGELOG.md` e as instruções de instalação.
4. Gera, em paralelo, o instalador do Windows e os pacotes do Linux, e anexa todos à release.
5. Tira a release do rascunho.

Leva de 20 a 40 minutos. Se algo falhar, a release fica como rascunho e não aparece para ninguém; corrija, apague a tag (`git push origin :vX.Y.Z` e `git tag -d vX.Y.Z`) e repita.

Versões com hífen (`1.2.0-beta.1`) saem marcadas como *pré-lançamento*.
