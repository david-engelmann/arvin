# Arvin Examples

Every example in this directory runs inside a temporary directory cleaned up on exit and requires zero live model credentials unless you explicitly connect an HTTPS provider.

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

## 2. Python CLI supervisor loop (`supervisor_loop.py`)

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

## 3. Recorded escalation replay (`escalation_recording.rs`)

Replays recorded System One consultation fixtures offline against the `arvin` evaluation engine.

```sh
cargo run -q --example escalation_recording
```

## 4. Standalone System One HTTPS judge (`decision_judge.py`)

Standard-library Python adapter connecting `arvin stage --judge` to TypeSafe (`jev-1.14.0`), Google (`gemini-decision-1`), OpenAI (`gpt-6-luna`), Perplexity (`pplx-decider-v1.3`), or Cloudflare (`@cf/cloudflare/clef`) while keeping the Rust core free of network dependencies.

```sh
TYPESAFE_API_KEY='SYNTHETIC-TEST-VALUE-key' \
  arvin --state runs.json stage run-42 \
  --judge python3 \
  --judge-arg examples/decision_judge.py \
  --judge-arg=--provider \
  --judge-arg typesafe
```
