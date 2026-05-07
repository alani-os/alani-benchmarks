# alani-benchmarks

Benchmark scenarios and reporting for scheduler, syscalls, memory, IPC, filesystem, cognition, and devices.

| Field | Value |
|---|---|
| Tier | MVK required |
| Owner | Performance team |
| Aliases | None |
| Architectural dependencies | `alani-abi`, `alani-ipc`, `alani-storage`, `alani-filesystem`, `alani-cognition`, `alani-memory`, `alani-sim` |

## Quick start

```bash
cargo fmt -- --check
cargo test --all-features
cargo test --no-default-features
cargo check --no-default-features
cargo clippy --all-features -- -D warnings
```

## Scope

`alani-benchmarks` is the performance evidence boundary for Alani. The current skeleton is dependency-free and provides:

- built-in scenario contracts for scheduler latency, syscall overhead, memory allocation, IPC round trip, filesystem metadata, device throughput, and inference latency;
- typed metric samples, measurement windows, and fixed-capacity metric sets;
- baseline thresholds and pass/warn/fail regression comparison;
- fixed-capacity benchmark reports with reproducibility metadata and release-gate summaries.

The crate is `no_std` when built without the default `std` feature. Sibling architectural dependencies remain in Cargo metadata until their public APIs are intentionally wired.

Keep public API changes synchronized with `docs/repositories/alani-benchmarks.md`, Doc 44, Doc 42, and Doc 43 in `alani-spec`.
