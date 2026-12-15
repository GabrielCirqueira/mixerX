#!/usr/bin/env bash
# Prepara uma nova versão do MixerX e cria a tag que dispara a release no GitHub.
#
# Uso: make release VERSAO=1.2.0
#
# 1. Confere se o CHANGELOG.md tem a seção "## [1.2.0]".
# 2. Troca a versão em Cargo.toml, app/tauri.conf.json e web/package.json (e os locks).
# 3. Faz o commit "chore(release): v1.2.0" e cria a tag v1.2.0.
# 4. Mostra o comando para enviar: a CI gera os instaladores e publica a release.
set -euo pipefail

versao="${1:-}"
if [[ ! "$versao" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "Use: make release VERSAO=1.2.0  (formato X.Y.Z, opcionalmente -beta.1)" >&2
  exit 1
fi
raiz="$(cd "$(dirname "$0")/.." && pwd)"
cd "$raiz"

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Há alterações sem commit. Rode 'make push' antes de criar a versão." >&2
  exit 1
fi
if git rev-parse -q --verify "refs/tags/v$versao" >/dev/null; then
  echo "A tag v$versao já existe." >&2
  exit 1
fi
if ! grep -q "^## \[$versao\]" CHANGELOG.md; then
  echo "O CHANGELOG.md não tem a seção '## [$versao] — AAAA-MM-DD'. Escreva as novidades antes." >&2
  exit 1
fi

sed -i -E "0,/^version = \"[^\"]+\"/s//version = \"$versao\"/" Cargo.toml
sed -i -E "0,/\"version\": \"[^\"]+\"/s//\"version\": \"$versao\"/" app/tauri.conf.json
(cd web && npm version "$versao" --no-git-tag-version --allow-same-version >/dev/null)
cargo update --workspace --quiet

git add Cargo.toml Cargo.lock app/tauri.conf.json web/package.json web/package-lock.json
git commit --quiet -m "chore(release): v$versao"
git tag -a "v$versao" -m "MixerX v$versao"

echo "Versão v$versao pronta (commit e tag criados)."
echo "Para publicar no GitHub (gera os instaladores e a página da release):"
echo "  git push origin main && git push origin v$versao"
