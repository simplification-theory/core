# Alpha 7 — archived reference core

Frozen source snapshot from main commit [0beebf7](https://github.com/nimamin/simplification-theory-core/tree/0beebf7081b396a8d6b077b0e3024c1969cbca39), immediately before Version 3 integration.

- `core/`: exact Alpha 7 dynamics modules (energy, fields, work, evolution).
- `wasm/lib.rs`: exact Alpha 7 WebAssembly adapter.
- The linked commit preserves the complete former workspace, including shared types, dependencies, tests and build configuration.

These copies are documentation artifacts, not compiled modules. The original Rust module is retained as a historical API for compatibility and regression comparisons; the active WASM adapter uses Version 3.
