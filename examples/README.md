# Arvin Examples

Every example in this directory runs cleanly with synthetic fixtures and requires zero live model credentials unless you explicitly connect an HTTPS provider.

## 1. Rust library quickstart (`quickstart.rs`)

Registers `demo-run` and `consult-run`, reports spend past `soft_ceiling`, evaluates deterministic and offline `jev-1.14.0` consultations, inspects standing runs via `runs()`, pulls `demo-run` to `kill`, and verifies the decision log.

```sh
cargo run -q --example quickstart
```

```text
1. registered demo-run
2. demo-run stage=cut budget reasons=["soft ceiling"]
3. consult-run model=jev-1.14.0 stage=throttle
4. standing runs=2
5. demo-run pulled to kill (log entries=5)
```

## 2. Synthetic core benchmarks (`bench.rs`)

Measures in-memory strict state validation, deterministic stage explanation, and System One provider codec round-trips.

```sh
cargo run --release --example bench
```

```text
validate_state_bytes (1 run)           5000 iters      8.30 us/op      120464 ops/s
validate_state_bytes (100 runs)         200 iters    804.98 us/op        1242 ops/s
explain_state_bytes (warm step-down)   5000 iters      8.98 us/op      111310 ops/s
detect_provider + openai codec         5000 iters     14.70 us/op       68038 ops/s
```

## 3. Python CLI supervisor loop (`supervisor_loop.py`)

Drives the `arvin` binary through registration, progress proof, missed-proof `warn` escalation, non-mutating `runs` inspection, operator `pull` to `kill`, and decision log verification.

```sh
cargo build -q --bin arvin
python3 examples/supervisor_loop.py
```

```text
1. registered loop-run
2. proved loop-run
3. stage warn / reason missed proofs
4. runs -> loop-run stage=warn killed=false ...
5. pulled -> stage kill
6. verified 4 log records
```

## 4. Recorded escalation replay (`escalation_recording.rs`)

Replays recorded System One consultation fixtures offline against the `arvin` evaluation engine.

```sh
cargo run -q --example escalation_recording
```

## 5. Standalone System One HTTPS judge (`decision_judge.py`)

Standard-library Python adapter connecting `arvin stage --judge` to TypeSafe (`jev-1.14.0`), Google (`gemini-decision-1`), OpenAI (`gpt-6-luna`), Perplexity (`pplx-decider-v1.3`), or Cloudflare (`@cf/cloudflare/clef`) while keeping the Rust core free of network dependencies.

```sh
TYPESAFE_API_KEY=$TYPESAFE_API_KEY \
  arvin --state runs.json stage run-42 \
  --judge python3 \
  --judge-arg examples/decision_judge.py \
  --judge-arg=--provider \
  --judge-arg typesafe
```

## 6. Fail-closed Claude Code hook (`hooks/claude-pre-tool-use.py`)

Blocks agent tool calls that attempt raw state edits, `.lock` tampering, or forged `arvin prove` calls inside the watched shell.

```sh
printf '{"tool_name":"Bash","tool_input":{"command":"arvin validate runs.json"}}\n' | python3 examples/hooks/claude-pre-tool-use.py
```
