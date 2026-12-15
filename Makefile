SHELL := /bin/bash
export PATH := $(HOME)/.cargo/bin:$(PATH)

.DEFAULT_GOAL := help

WEB_DIR       := web
PROGRESSO_PY  := docs/progresso/update_roadmap.py
WIN_TARGET    := x86_64-pc-windows-msvc
CORE_CRATES   := -p dsp -p motor -p presets -p dispositivos
WIN_CRATES    := -p dispositivos -p presets
APP_CRATES    := -p mixerx
BINDINGS      := $(WEB_DIR)/src/bindings/index.ts

.PHONY: help \
	install install-web \
	dev dev-web build build-web clean \
	test test-all bench \
	fmt fmt-check clippy lint-web fix check \
	doc progresso push release bindings bindings-check

help:
	@grep -E '^[a-zA-Z_-]+:' $(MAKEFILE_LIST) | awk -F: '{printf "\033[36m%s\033[0m\n", $$1}' | sort -u

install: install-web
	cargo fetch

install-web:
	npm --prefix $(WEB_DIR) install

dev:
	$(WEB_DIR)/node_modules/.bin/tauri dev

dev-web:
	npm --prefix $(WEB_DIR) run dev

build:
	$(WEB_DIR)/node_modules/.bin/tauri build

build-web:
	npm --prefix $(WEB_DIR) run build

clean:
	cargo clean
	rm -rf $(WEB_DIR)/dist

test:
	@if cargo nextest --version >/dev/null 2>&1; then \
		cargo nextest run $(CORE_CRATES) $(APP_CRATES); \
	else \
		echo "cargo-nextest não instalado; usando cargo test"; \
		cargo test $(CORE_CRATES) $(APP_CRATES) --lib --tests; \
	fi
	cargo test $(CORE_CRATES) --doc

test-all:
	cargo test --workspace

bench:
	cargo bench -p dsp

fmt:
	cargo fmt --all
	npm --prefix $(WEB_DIR) run format

fmt-check:
	cargo fmt --all -- --check

clippy:
	cargo clippy $(CORE_CRATES) $(APP_CRATES) --all-targets -- -D warnings
	cargo clippy $(WIN_CRATES) --target $(WIN_TARGET) -- -D warnings

lint-web:
	npm --prefix $(WEB_DIR) run validate

fix:
	cargo fmt --all
	npm --prefix $(WEB_DIR) run check:fix

bindings:
	cargo run -q -p mixerx --features exportar-bindings --bin exportar_bindings

bindings-check:
	@cp $(BINDINGS) $(BINDINGS).antes
	@cargo run -q -p mixerx --features exportar-bindings --bin exportar_bindings >/dev/null
	@if cmp -s $(BINDINGS) $(BINDINGS).antes; then rm $(BINDINGS).antes; \
	else mv $(BINDINGS).antes $(BINDINGS); \
		echo "Bindings desatualizados: rode 'make bindings' e confira o diff."; exit 1; fi

check: fmt-check clippy test bindings-check lint-web

doc:
	cargo doc --no-deps $(CORE_CRATES)

progresso:
	python3 $(PROGRESSO_PY)

COMMIT_WIZARD_FLAGS ?=

release:
	./scripts/release.sh $(VERSAO)

push:
	git add .
	commit-wizard $(COMMIT_WIZARD_FLAGS)
	git push origin main
