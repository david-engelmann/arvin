# Benchmarks

Reproduce every number locally using synthetic in-memory fixtures with zero disk or network I/O.

```sh
cargo run --release --example bench
```

## Measured release performance

| Benchmark | Mean latency | Throughput |
| --- | --- | --- |
| `validate_state_bytes (1 run)` | `9.67 us` | `103,410 ops/s` |
| `validate_state_bytes (100 runs)` | `681.82 us` | `1,467 ops/s` |
| `explain_state_bytes (warm step-down)` | `7.90 us` | `126,646 ops/s` |
| `simulate_stage_json + vignette` | `23.27 us` | `42,978 ops/s` |
| `detect_provider + openai codec` | `12.40 us` | `80,676 ops/s` |

All runs execute over the strict duplicate-key parser and complete `DM-8` invariant checks defined in `CONTRACT.md`.
