# Simplification Theory — Reference Implementation

Theory and original implementation by **Nima Amin**.

This repository contains the Rust simulation core and WebAssembly adapter for [Simplification Theory](https://simplificationtheory.org/).

The goal is to implement a testable, reproducible computational model of the proposed *Escentron* particle dynamics. This is an exploratory scientific model, not an established description of nature.

## Theory

Start with [Principles of the Escentron](docs/escentron-principles.md). The two hypotheses describe the scope of the model. Four principles define energy and fields. Five principles of dynamics describe work, the feedback loops, the shared clock, finite fields and composite Escentrons. The final section identifies the physical and numerical choices behind the current solver.

## Status

**3.1-alpha.1** keeps the V3 acceleration law and reservoir shares. The solver evaluates the two ends of each step symmetrically, including moving sources. Read the [equations and regression results](docs/v3-core.md) and [browser interface](docs/wasm-interface.md). The [3.0 baseline](https://github.com/simplification-theory/core/tree/32c19c4d0858351393a3ad2538dc9399553a9f33) and [Alpha 7 archive](docs/archive/alpha7/README.md) remain available for comparison.

## Design goals

- Keep the mathematical model independent from rendering and UI.
- Support native execution and browser simulations through WebAssembly.
- Make model assumptions, units, constants, and numerical integration methods explicit.
- Add tests and reproducible examples as the model evolves.

## Repository structure

- `crates/escentron-core`: current Version 3 dynamics, shared types and historical APIs.
- `crates/escentron-wasm`: WebAssembly adapter for Version 3.

The [earlier data contract](docs/data-contract.md) covers legacy APIs. Use the quadratic energies in the [V3 specification](docs/v3-core.md) for this release.

## Build

Install a recent stable Rust toolchain and run:

```sh
cargo test --workspace
```

## Licensing

Copyright © 2026 Nima Amin. All rights reserved.

The code is available under the [PolyForm Strict License 1.0.0](LICENSE). This is **source-available**, not OSI-approved open-source software. The standard license allows specified noncommercial uses but does **not** authorize distribution, changes, derivative works, or commercial use. Those activities require separate permission from the rights holder.

See [LICENSING.md](LICENSING.md) and [CONTRIBUTING.md](CONTRIBUTING.md).
