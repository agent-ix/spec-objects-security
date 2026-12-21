# NERC CIP consumer acceptance

The Rust contract tests in `tests/nerc_cip.rs` run normally. The real Quoin
consumer test is ignored in routine CI because it needs an explicitly pinned
source-built CLI and installed Quire executable. It stages the module under a
temporary path, installs defaults and that module under its own temporary
config root, clears inherited Git/config environment for child commands, and
uses an isolated home. It does not edit the checkout or shared module manifest.

## Consumer setup and run

Build Quoin from source commit
`89ecee649c7e5b597223b382a70dfde6af0e4945` in a source archive outside another
Git checkout. Run the repository's `make build-inputs` target with a
ticket-local `CARGO_TARGET_DIR`, then build the Rust workspace through
`ix-build run` with `--units 4 --memory 12GB`, Cargo `-j 4`. Set
`GIT_CEILING_DIRECTORIES` to the source archive root so Cargo does not infer
version information from an enclosing checkout. Set `QUOIN` to that built
0.44.0 executable and `QUIRE` to the installed Quire executable.

Run the regular tests with Cargo through ix-build:

```sh
QUOIN=/absolute/path/to/quoin QUIRE=/absolute/path/to/quire \
  CARGO_HOME=/absolute/path/to/task-cargo-home \
  ix-build run --class point --units 4 --memory 12GB --ticket PLAT-2386 \
  cargo test --locked --test nerc_cip -j 4 -- --test-threads=4
```

Then run only the ignored consumer test:

```sh
QUOIN=/absolute/path/to/quoin QUIRE=/absolute/path/to/quire \
  CARGO_HOME=/absolute/path/to/task-cargo-home \
  ix-build run --class point --units 4 --memory 12GB --ticket PLAT-2386 \
  cargo test --locked --test nerc_cip utility_consumer_exports_applicability_and_missing_evidence \
  -j 4 -- --ignored --exact --test-threads=4
```

The check evaluates actual utility and supplier contexts, verifies that all
CIP Responsible Entity clauses are not binding for supplier context, then
generates `DOS-PKG.md` with utility applicability and asserts its four section
rows, clause coverage, concrete baseline/release and client evidence gaps.
It also exports the release-record document to DOCX. Quire 0.69 rejects the
submission package document kind for DOCX, so that DOCX check selects the
registered release-record kind while package applicability and gaps are
verified directly in the generated package markdown and Quoin JSON report.
