# spec-objects-security

## Commands

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_objects_security/schemas/ from typespec/main.tsp
make schemas-check  # fail when the committed schemas differ from the source
make modules        # the pinned Quire CLI, Quoin and upstream modules, in tools/
make test           # cargo test: Quire, Quoin and fsl (FSL_BIN or PATH) over the module
make consumer-acceptance  # the ignored tests, with the PACKAGE_CONSUMER executable
make lint           # schemas-check, cargo fmt --check, clippy
make format         # cargo fmt
```

Types live only in `typespec/main.tsp`; never hand-edit `schemas/`. The
manifest, clause sets and source profiles are hand-written. Tests are Rust
(`tests/*.rs`) over the fixture corpus in `tests/fixtures/`. There is no
Python in this repository.
