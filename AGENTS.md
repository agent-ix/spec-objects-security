# spec-objects-security

## Commands

```bash
make install        # npm ci: TypeSpec compiler, JSON Schema emitter, semantic-core
make schemas        # emit spec_objects_security/schemas/ from typespec/main.tsp
make schemas-check  # fail when the committed schemas differ from the source
make modules        # npm ci in tools/: the pinned Quire CLI and upstream modules
make test           # cargo test: Quire over tests/fixtures, the skeletons and clause sets
make lint           # schemas-check, cargo fmt --check, clippy
make format         # cargo fmt
```

Types live only in `typespec/main.tsp`; never hand-edit `schemas/`. The
manifest, clause sets and source profiles are hand-written. Tests are Rust
(`tests/*.rs`) over the fixture corpus in `tests/fixtures/`. There is no
Python in this repository.
