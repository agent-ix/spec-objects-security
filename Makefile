# =============================================================================
# spec-objects-security
# =============================================================================
# The types are defined once, in typespec/main.tsp, and emitted to JSON Schema
# by the official TypeSpec emitter. The tests are Rust: `cargo test` runs the
# Quire CLI over the fixture corpus. Node is used only to run the emitter and
# to install the pinned upstream modules from npm. Cargo builds the pinned
# Quire CLI from source.
# =============================================================================

CARGO ?= cargo

# The Quire CLI the tests run (FR-005).
QUIRE_CLI_REV := d7eb315ecfd19ada14623551002f7b03dad276f2

.PHONY: help
help:
	@echo "make install        - npm ci: the pinned TypeSpec compiler, emitter and semantic-core"
	@echo "make schemas        - emit spec_objects_security/schemas/ from typespec/main.tsp"
	@echo "make schemas-check  - fail when the committed schemas differ from the source"
	@echo "make modules        - install the pinned Quire CLI and upstream modules into tools/"
	@echo "make test           - cargo test: strict Quire validation of the fixture corpus"
	@echo "make lint           - schemas-check, cargo fmt --check and clippy"
	@echo "make monitor-integration - the FR-055 cases, the generated rules of FR-064 and the recorded verdicts, with"
	@echo "                      the fsl named by FSL_BIN. It needs make modules. Run by hand: no workflow runs it."
	@echo "                      Run it after a change of a rule file, of the generator or of a recorded verdict;"
	@echo "                      make test cannot see that a recorded verdict is stale."
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs"
	@echo "make pack           - npm pack --dry-run"
	@echo "make clean          - remove installed tools and build output"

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
	$(CARGO) install --locked --git https://github.com/agent-ix/quire-cli --rev $(QUIRE_CLI_REV) --root tools/quire-cli quire-cli

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: monitor-integration
monitor-integration:
	@test -n "$(FSL_BIN)" || { echo "FSL_BIN must name the fsl executable" >&2; exit 2; }
	$(CARGO) test --locked --features monitor-integration --test access_logging_monitor --test sink_monitor --test reading_monitor -j 4 -- --test-threads=4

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
	rm -rf node_modules tools/node_modules tools/quire-cli target
