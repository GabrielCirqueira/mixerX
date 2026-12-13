SHELL := /bin/bash
export PATH := $(HOME)/.cargo/bin:$(PATH)

.DEFAULT_GOAL := help

WEB_DIR       := web
PROGRESSO_PY  := docs/progresso/update_roadmap.py
WIN_TARGET    := x86_64-pc-windows-msvc
CORE_CRATES   := -p dsp -p motor -p presets -p dispositivos

.PHONY: help \
	install install-web \
	dev dev-web build build-web clean \
	test test-all bench \
	fmt fmt-check clippy lint-web fix check \
	doc progresso push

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

test: ## Rodar testes dos crates de núcleo (dsp, motor, presets e dispositivos)
	cargo test $(CORE_CRATES)

test-all: ## Rodar testes em todo o workspace Cargo
	cargo test --workspace

bench: ## Executar benchmarks de DSP
	cargo bench -p dsp

fmt: ## Formatar código Rust (rustfmt) e Frontend (Biome)
	cargo fmt --all
	npm --prefix $(WEB_DIR) run format

fmt-check: ## Verificar formatação do Rust sem alterar arquivos
	cargo fmt --all -- --check

clippy: ## Executar análise estática do Rust (Clippy sem warnings)
	cargo clippy $(CORE_CRATES) --target $(WIN_TARGET) -- -D warnings

lint-web: ## Validar tipos TypeScript e lint/formatação Biome em web/
	npm --prefix $(WEB_DIR) run validate

fix: ## Formatar e corrigir lints automaticamente (Rust + Frontend)
	cargo fmt --all
	npm --prefix $(WEB_DIR) run check:fix

check: fmt-check clippy test lint-web ## Executar todas as validações (Rust + Frontend)

# ══════════════════════════════════════════════════
# DOCUMENTAÇÃO, ROADMAP E GIT
# ══════════════════════════════════════════════════

doc: ## Gerar documentação HTML dos crates internos (cargo doc)
	cargo doc --no-deps $(CORE_CRATES)

progresso: ## Sincronizar ROADMAP.md com docs/progresso/
	python3 $(PROGRESSO_PY)

COMMIT_WIZARD_FLAGS ?=

push: ## Adicionar alterações, rodar commit-wizard e enviar para origin main
	git add .
	commit-wizard $(COMMIT_WIZARD_FLAGS)
	git push origin main
