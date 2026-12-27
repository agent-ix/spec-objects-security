# =============================================================================
# spec-objects-security
# =============================================================================
# The types are defined once, in typespec/main.tsp, and emitted to JSON Schema
# by the official TypeSpec emitter. The tests are Rust: `cargo test` runs the
# Quire CLI over the fixture corpus. Node is used only to run the emitter and
# to install the pinned Quoin and upstream modules from npm. The process module
# comes from its repository at a commit. Cargo builds the pinned Quire CLI from
# source.
# =============================================================================

CARGO ?= cargo

# The Quire CLI the tests run (FR-005).
QUIRE_CLI_REV := c831e652ec21cf0d15dcfb9856b80dcec3897984

# The quire-rs the pinned CLI is built with, ahead of the one it names: the
# endpoint tests of FR-080 need quire-rs FR-105. Cargo.toml names the same
# commit for the tests.
QUIRE_RS_REV := 721ade58f61593df7cf92a15ef63964aea8f5df3

# The process module at a commit: no release accepts the producer name that the
# package consumer writes into the documents it generates.
PROCESS_MODULE_REV := 73565ca659bc7f74c7316bdd8822ed9eb23629d8
FCD_REV := 61ab19b32f6691bc7c6a79107a999f8fc2219ca8
FCD_REPOSITORY ?= https://github.com/agent-ix/filament-core-data.git
FCD_DIR := tools/native
NATIVE_BIN := tools/native-bin
MODULE_PACKAGE := $(NATIVE_BIN)/bin/module-package

# The US health-law pack whose clause sets the US device profile names (FR-021).
US_HEALTH_PACK_REV := 577b1097ac9dbbb6dea1e17296e83ca5fd6c7563

# The programs that `make modules` does not install (FR-070).
FSL_BIN ?= $(shell command -v fsl)
PANDOC ?= $(shell command -v pandoc)
ENGINEERING_ASSURANCE ?= $(shell command -v engineering-assurance)
MMDR ?= $(shell command -v mmdr)
export FSL_BIN PACKAGE_CONSUMER PANDOC ENGINEERING_ASSURANCE MMDR

# $(call need,VARIABLE,program): stop unless the variable names an executable file.
need = test -f "$($(1))" && test -x "$($(1))" || { echo "$(1) must name the $(2) executable; it is '$($(1))'" >&2; exit 2; }

.PHONY: help
help:
	@echo "make install        - npm ci: the pinned TypeSpec compiler, emitter and semantic-core"
	@echo "make schemas        - emit spec_objects_security/schemas/ from typespec/main.tsp"
	@echo "make schemas-check  - fail when the committed schemas differ from the source"
	@echo "make modules        - install the pinned Quire CLI, upstream modules and US health-law clause sets into tools/"
	@echo "make test           - cargo test: Quire and Quoin over the module, and the monitor rules with fsl."
	@echo "                      FSL_BIN names the fsl; without it, the fsl on the PATH is used"
	@echo "make consumer-acceptance - the ignored tests: submission packages made with the package consumer"
	@echo "                      that PACKAGE_CONSUMER names, exported to DOCX. PANDOC,"
	@echo "                      ENGINEERING_ASSURANCE and MMDR name the export tools, or they are"
	@echo "                      taken from the PATH. Tests that wait for an engine change, or for the"
	@echo "                      modules of CLAUSE_MODULES_DIR, are left out"
	@echo "make lint           - schemas-check, cargo fmt --check and clippy"
	@echo "make monitor-integration - only the suites of make test that run the monitor rules with fsl"
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs"
	@echo "make pack           - npm pack --dry-run"
	@echo "make clean          - remove installed tools and build output"
	@echo "make native-setup   - build the pinned native compiler and install its dependencies"
	@echo "make native-lower   - check native declarations and samples"

.PHONY: install
install:
	npm ci --no-audit --no-fund

.PHONY: schemas
schemas:
	node scripts/generate-schemas.mjs

.PHONY: schemas-check
schemas-check:
	node scripts/generate-schemas.mjs --check

.PHONY: modules
modules:
	npm ci --prefix tools --no-audit --no-fund
	rm -rf tools/spec-artifacts-process
	git init -q tools/spec-artifacts-process
	git -C tools/spec-artifacts-process fetch -q --depth 1 https://github.com/agent-ix/spec-artifacts-process $(PROCESS_MODULE_REV)
	git -C tools/spec-artifacts-process checkout -q FETCH_HEAD
	cp -R tools/spec-artifacts-process/spec_artifacts_process tools/node_modules/@agent-ix/spec-artifacts-process
	rm -rf tools/quire-rs
	git init -q tools/quire-rs
	git -C tools/quire-rs fetch -q --depth 1 https://github.com/agent-ix/quire-rs $(QUIRE_RS_REV)
	git -C tools/quire-rs checkout -q FETCH_HEAD
	$(CARGO) install --force --git https://github.com/agent-ix/quire-cli --rev $(QUIRE_CLI_REV) --root tools/quire-cli \
		--config "patch.'https://github.com/agent-ix/quire-rs'.quire-rs.path='$(CURDIR)/tools/quire-rs'" quire-cli
	rm -rf tools/spec-clauses-us-health
	git init -q tools/spec-clauses-us-health
	git -C tools/spec-clauses-us-health fetch -q --depth 1 https://github.com/agent-ix/spec-clauses-us-health $(US_HEALTH_PACK_REV)
	git -C tools/spec-clauses-us-health checkout -q FETCH_HEAD

.PHONY: native-compiler
native-compiler:
	test -d $(FCD_DIR)/.git || git init --quiet $(FCD_DIR)
	git -C $(FCD_DIR) fetch --quiet --depth 1 $(FCD_REPOSITORY) $(FCD_REV)
	git -C $(FCD_DIR) checkout --quiet --detach $(FCD_REV)
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false CARGO_TARGET_DIR=target $(CARGO) install --locked \
		--path crates/semantic-compiler --root $(CURDIR)/$(NATIVE_BIN)

.PHONY: native-setup
native-setup: install modules native-compiler
	cd $(FCD_DIR) && pnpm install --frozen-lockfile
	cd $(FCD_DIR) && poetry env use python3.13 && poetry install
	cd $(FCD_DIR) && CARGO_NET_OFFLINE=false $(CARGO) fetch --locked --manifest-path crates/module-dataclass/Cargo.toml

.PHONY: native-lower
native-lower: install modules native-compiler
	$(MODULE_PACKAGE) check --repository . --module spec_objects_security

.PHONY: test
test:
	@$(call need,FSL_BIN,fsl)
	$(CARGO) test --locked --features monitor-integration

.PHONY: consumer-acceptance
consumer-acceptance:
	@$(call need,PACKAGE_CONSUMER,package consumer)
	@$(call need,PANDOC,Pandoc)
	@$(call need,ENGINEERING_ASSURANCE,Engineering Assurance)
	@$(call need,MMDR,mmdr)
	$(CARGO) test --locked -j 4 --no-fail-fast -- --ignored --test-threads=4 --skip has_a_publishable_module

.PHONY: monitor-integration
monitor-integration:
	@$(call need,FSL_BIN,fsl)
	$(CARGO) test --locked --features monitor-integration --test access_logging_monitor --test sink_monitor --test reading_monitor --test rule_properties -j 4 -- --test-threads=4

.PHONY: lint
lint: schemas-check
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --features monitor-integration --all-targets -- -D warnings

.PHONY: format
format:
	$(CARGO) fmt --all

.PHONY: ci
ci: install modules lint test

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf node_modules tools/node_modules tools/quire-cli tools/spec-artifacts-process tools/spec-clauses-us-health tools/quire-rs target $(FCD_DIR) $(NATIVE_BIN)
