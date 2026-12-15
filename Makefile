SHELL := /bin/bash
export PATH := $(HOME)/.cargo/bin:$(PATH)

.DEFAULT_GOAL := help

WEB_DIR       := web
PROGRESSO_PY  := docs/progresso/update_roadmap.py
WIN_TARGET    := x86_64-pc-windows-msvc
CORE_CRATES   := -p dsp -p motor -p presets -p dispositivos
# Crates com código `cfg(windows)`, conferidos no target Windows a partir do Linux/WSL.
# `dsp` e `motor` ficam de fora: o `tract-linalg` (IA de ruído) monta assembly com o `ml64`
# do MSVC, que só existe no Windows; lá eles compilam normalmente (e na CI do tópico 20).
WIN_CRATES    := -p dispositivos -p presets
# App Tauri: no Linux/WSL precisa das bibliotecas GTK/WebKit (ver docs/ops).
APP_CRATES    := -p mixerx
BINDINGS      := $(WEB_DIR)/src/bindings/index.ts

.PHONY: help \
	install install-web \
	dev dev-web build build-web clean \
	test test-all bench \
	fmt fmt-check clippy lint-web fix check \
	doc progresso push release bindings bindings-check

help: ## Listar todos os comandos disponíveis
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'

# ══════════════════════════════════════════════════
# DEPENDÊNCIAS
# ══════════════════════════════════════════════════

install: install-web ## Instalar dependências do frontend (npm) e baixar crates (Cargo)
	cargo fetch

install-web: ## Instalar dependências npm do frontend (web/)
	npm --prefix $(WEB_DIR) install

# ══════════════════════════════════════════════════
# DESENVOLVIMENTO E BUILD
# ══════════════════════════════════════════════════

dev: ## Iniciar aplicação completa em modo dev (Tauri + React)
	npx --prefix $(WEB_DIR) tauri dev

dev-web: ## Iniciar apenas o servidor Vite do frontend (127.0.0.1:5173)
	npm --prefix $(WEB_DIR) run dev

build: ## Gerar build e instalador de produção do Tauri
	npx --prefix $(WEB_DIR) tauri build

build-web: ## Gerar bundle de produção do frontend (web/dist)
	npm --prefix $(WEB_DIR) run build

clean: ## Limpar artefatos de compilação do Cargo e do frontend
	cargo clean
	rm -rf $(WEB_DIR)/dist

# ══════════════════════════════════════════════════
# TESTES E QUALIDADE DE CÓDIGO
# ══════════════════════════════════════════════════

test: ## Rodar testes dos crates de núcleo com cargo-nextest (fallback: cargo test) + doc-tests
	@if cargo nextest --version >/dev/null 2>&1; then \
		cargo nextest run $(CORE_CRATES) $(APP_CRATES); \
	else \
		echo "cargo-nextest não instalado; usando cargo test"; \
		cargo test $(CORE_CRATES) $(APP_CRATES) --lib --tests; \
	fi
	cargo test $(CORE_CRATES) --doc

test-all: ## Rodar testes em todo o workspace Cargo
	cargo test --workspace

bench: ## Executar benchmarks de DSP (relatório em target/criterion/)
	cargo bench -p dsp

fmt: ## Formatar código Rust (rustfmt) e Frontend (Biome)
	cargo fmt --all
	npm --prefix $(WEB_DIR) run format

fmt-check: ## Verificar formatação do Rust sem alterar arquivos
	cargo fmt --all -- --check

clippy: ## Clippy sem warnings: núcleo com testes/benches (nativo) e código Windows no target Windows
	cargo clippy $(CORE_CRATES) $(APP_CRATES) --all-targets -- -D warnings
	cargo clippy $(WIN_CRATES) --target $(WIN_TARGET) -- -D warnings

lint-web: ## Validar tipos TypeScript e lint/formatação Biome em web/
	npm --prefix $(WEB_DIR) run validate

fix: ## Formatar e corrigir lints automaticamente (Rust + Frontend)
	cargo fmt --all
	npm --prefix $(WEB_DIR) run check:fix

bindings: ## Gerar os bindings TypeScript (comandos, eventos e tipos) a partir do Rust
	cargo run -q -p mixerx --features exportar-bindings --bin exportar_bindings

bindings-check: ## Falhar se os bindings estiverem desatualizados em relação ao Rust
	@cp $(BINDINGS) $(BINDINGS).antes
	@cargo run -q -p mixerx --features exportar-bindings --bin exportar_bindings >/dev/null
	@if cmp -s $(BINDINGS) $(BINDINGS).antes; then rm $(BINDINGS).antes; \
	else mv $(BINDINGS).antes $(BINDINGS); \
		echo "Bindings desatualizados: rode 'make bindings' e confira o diff."; exit 1; fi

check: fmt-check clippy test bindings-check lint-web ## Executar todas as validações (Rust + Frontend)

# ══════════════════════════════════════════════════
# DOCUMENTAÇÃO, ROADMAP E GIT
# ══════════════════════════════════════════════════

doc: ## Gerar documentação HTML dos crates internos (cargo doc)
	cargo doc --no-deps $(CORE_CRATES)

progresso: ## Sincronizar ROADMAP.md com docs/progresso/
	python3 $(PROGRESSO_PY)

COMMIT_WIZARD_FLAGS ?=

release: ## Nova versão: make release VERSAO=1.2.0 (muda as versões, commit e tag; a CI publica)
	./scripts/release.sh $(VERSAO)

push: ## Adicionar alterações, rodar commit-wizard e enviar para origin main
	git add .
	commit-wizard $(COMMIT_WIZARD_FLAGS)
	git push origin main
