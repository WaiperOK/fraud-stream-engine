# fraud-stream-engine

Rust streaming fraud decision core based on velocity and anomaly heuristics.

## Architecture Intent

A deterministic feature accumulator computes per-account risk from transaction patterns and emits approve/review/decline decisions.

## Implemented Vertical Slice

- Deterministic core decision engine
- Small API/CLI surface for integration
- Unit tests for regression safety
- CI workflow for every push/PR

## Quickstart

```bash
cargo run
```

## Tests

```bash
cargo test
```
