# Benchmarks

Reproduce every number locally using synthetic in-memory fixtures with zero disk or network I/O.

```sh
cargo run --release --example bench
```

## Measured release performance

| Benchmark | Mean latency | Throughput |
| --- | --- | --- |
| `validate_state_bytes (1 run)` | `8.30 us` | `120,464 ops/s` |
| `validate_state_bytes (100 runs)` | `804.98 us` | `1,242 ops/s` |
| `explain_state_bytes (warm step-down)` | `8.98 us` | `111,310 ops/s` |
| `detect_provider + openai codec` | `14.70 us` | `68,038 ops/s` |

All runs execute over the strict duplicate-key parser and complete `DM-8` invariant checks defined in `CONTRACT.md`.
