# NERC CIP consumer acceptance

The Rust contract tests in `tests/nerc_cip.rs` run normally. The real Quoin
consumer test is ignored in routine CI because it needs an explicitly pinned
source-built CLI and installed Quire executable. It stages the module under a
temporary path, installs defaults and that module under its own temporary
config root, clears inherited Git/config environment for child commands, and
uses an isolated home. It does not edit the checkout or shared module manifest.

## Consumer setup and run

Build Quoin from source commit
`c403977303ab05acf75799846fbd01d89fce6d86` in a source archive outside another
Git checkout. The source commit is the peeled target of tag `v0.45.1`. Because
the archive has no `.git` metadata, the binary's `--version` reports its Cargo
package fallback, `0.45.0`; cite the exact source commit and peeled tag alongside
that fallback. Run the repository's `make build-inputs` target with a
ticket-local `CARGO_TARGET_DIR`, then build the Rust workspace through
`ix-build run` with `--units 4 --memory 12GB`, Cargo `-j 4`. Set `QUOIN` to that
built executable and `QUIRE` to a task-local executable of the Quire CLI that
`tools/package.json` pins.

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
generates utility and supplier `DOS-PKG.md` packages. Utility export asserts
its four applicable clause sections and utility verification gaps; supplier
export asserts product-evidence, SBOM and signed-release prompts without a
utility-plan or verification gap.
It also exports the generated release-record document to DOCX. The generated
`DOS-PKG.md` is a submission package report; `submission-package` is not a
selectable dossier kind for DOCX export. The check asserts package applicability
and all gaps directly in DOS-PKG Markdown and the Quoin JSON report, then uses a
registered release-record kind for the DOCX path.
