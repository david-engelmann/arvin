# arvin

![arvin overview](docs/assets/hero.svg)

A staged cutoff for agent runs, where a run keeps its tools, budget, and sandbox only while it keeps proving progress. Three triggers move the stage, an operator pull, a budget ceiling, and missed proofs.

Arvin is a staged cutoff carried by a Rust library with a command line and a thin Python binding. A host registers a run against one state file, posts progress proofs and spend reports while the run works, and polls the stage of the run. Arvin walks the stage down its ladder as the triggers trip, and every evaluation and decision stands in the decision log of the run in the same file. Arvin signals no process itself. The host reads the stage and enforces it against its own processes.

[![CI](https://github.com/david-engelmann/arvin/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/arvin/actions/workflows/ci.yml) [![Portability](https://github.com/david-engelmann/arvin/actions/workflows/portability.yml/badge.svg)](https://github.com/david-engelmann/arvin/actions/workflows/portability.yml) [![Crates.io](https://img.shields.io/crates/v/arvin.svg)](https://crates.io/crates/arvin) [![PyPI](https://img.shields.io/pypi/v/arvin.svg)](https://pypi.org/project/arvin/) [![Docs.rs](https://docs.rs/arvin/badge.svg)](https://docs.rs/arvin) [![Handbook](https://img.shields.io/badge/handbook-mdBook-f97316.svg)](https://david-engelmann.github.io/arvin/) [![Release v0.3.0](https://img.shields.io/github/v/release/david-engelmann/arvin)](https://github.com/david-engelmann/arvin/releases/tag/v0.3.0) [![License MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[Install](#install) | [Quickstart](#quickstart) | [Architecture](#architecture) | [Usage](#usage) | [Guides and examples](#guides-and-examples) | [Operator Guide](docs/GUIDE.md) | [Contributing](CONTRIBUTING.md) | [Contract](CONTRACT.md)

```
$ arvin --state state.json register --proof-interval 3 --missed-limit 5 --soft-ceiling 100 --hard-ceiling 200 demo-run
registered demo-run
$ arvin --state state.json prove --note "first proof posted" demo-run
proved demo-run
$ sleep 4
$ arvin --state state.json stage demo-run
stage warn
reason missed proofs
```

## Run it

From a fresh clone, the bundled example runs inside a temporary directory it removes on exit. It registers a run, posts a proof, reports spend past the soft ceiling, consults the decision model over an offline recorded transport, lists the standing runs, pulls a run to kill, and reads the decision log back. It needs a Rust toolchain, and the first build fetches the crate dependencies. It needs no model access.

```
git clone https://github.com/david-engelmann/arvin.git
cd arvin
cargo run -q --example quickstart
```

```
1. registered demo-run
2. demo-run stage=cut budget reasons=["soft ceiling"]
3. consult-run model=jev-1.14.0 stage=throttle
4. standing runs=2
5. demo-run pulled to kill (log entries=5)
```

The output is the same on every run.

## Scope and boundaries

| arvin does | arvin does not |
| --- | --- |
| Walk a run down the ladder none, warn, throttle, cut tools, cut budget, kill on missed proofs and spend ceilings | Signal, pause, or kill any process, which the host does against its own processes |
| Latch kill on an operator pull | Move a stage on its own, because a stage moves only when a host calls an evaluation or pulls the run |
| Keep a decision log per run in the same state file, with records for registration, proofs, spend reports, pulls, and recorded stage decisions | Run a daemon, a watcher, or a network service |
| Consult a decision model at the seats the contract names, one step at most and never to kill | Bundle model access, so a live consultation needs a transport or judge program from the operator |
| Offer the same operations through the command line and a thin Python binding | Share state across machines, since the state is one file for callers on one filesystem |

## Related repos

Arvin depends on none of these. The [Optional composition](#optional-composition) section shows how a host can combine them.

- [ironpost](https://github.com/david-engelmann/ironpost), the ironpost tool call firewall, decides whether each proposed call may run while the stage allows tools.
- [nightlatch](https://github.com/david-engelmann/nightlatch), the nightlatch secrets broker, can cut off every credential grant of a run when its stage reaches cut budget or kill.
- [mayflybox](https://github.com/david-engelmann/mayflybox), the mayfly sandbox, runs one command in a disposable directory that a host tears down when kill latches.
- [hookdoctor](https://github.com/david-engelmann/hookdoctor) reports which hooks in an agent harness fire, stay silent, or fire without effect.

## Docs

- [Operator Handbook](https://david-engelmann.github.io/arvin/) ([docs/README.md](docs/README.md) and [docs/GUIDE.md](docs/GUIDE.md)), the operator and integration guide.
- [CONTRACT.md](CONTRACT.md), the obligations the staged cutoff and the model seat meet.
- [ROADMAP.md](ROADMAP.md), the decision model doctrine the seat implements.
- [examples/README.md](examples/README.md), the Rust quickstart, the Python supervisor loop, the escalation recording, and the HTTPS judge adapter.
- [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md), and [SECURITY.md](SECURITY.md).

## Install

Install the `arvin` CLI from Crates.io (or with `cargo-binstall` or the checksum-verifying `install.sh` script), install the Python binding from PyPI with `pip`, or download a prebuilt archive or `cp39-abi3` wheel from [the v0.3.0 GitHub Release](https://github.com/david-engelmann/arvin/releases/tag/v0.3.0) (shown below for Linux `x86_64` alongside `SHA256SUMS.txt`).

```
cargo install arvin
pip install arvin
cargo binstall arvin
curl -fsSL https://raw.githubusercontent.com/david-engelmann/arvin/v0.3.0/install.sh | sh
curl -fsSL https://github.com/david-engelmann/arvin/releases/download/v0.3.0/arvin-v0.3.0-x86_64-unknown-linux-gnu.tar.gz | tar -xzf -
pip install https://github.com/david-engelmann/arvin/releases/download/v0.3.0/arvin-0.3.0-cp39-abi3-manylinux_2_34_x86_64.whl
```

From a local checkout, install the binary and generate shell completions (`bash`, `zsh`, `fish`, or `powershell`).

```
git clone https://github.com/david-engelmann/arvin.git
cd arvin
cargo install --path .
arvin completions zsh > ~/.zfunc/_arvin
```

## Quickstart

The smallest complete run registers a run with a three second proof interval, posts a proof, lets the interval lapse so the stage rises on missed proofs, then posts proofs again so two clean evaluations walk the stage back down.

```
$ arvin --state state.json register --proof-interval 3 --missed-limit 5 --soft-ceiling 100 --hard-ceiling 200 demo-run
registered demo-run
$ arvin --state state.json prove --note "first proof posted" demo-run
proved demo-run
$ sleep 4
$ arvin --state state.json stage demo-run
stage warn
reason missed proofs
$ arvin --state state.json prove --note "back on track" demo-run
proved demo-run
$ arvin --state state.json stage demo-run
stage warn
$ arvin --state state.json prove --note "still on track" demo-run
proved demo-run
$ arvin --state state.json stage demo-run
stage none
```

## Architecture

![arvin architecture](docs/assets/architecture.svg)

Every mutating operation holds an exclusive advisory lock on `<state>.lock`, appends a gapless log entry, and publishes `deadman-state/1` by atomic rename, while `stage` and `stage_with_model` evaluate deterministic triggers and optional System One consultations to advance or lower the stage.

| Stage | Upward warrant | Recovery rule | Host enforcement action |
| --- | --- | --- | --- |
| `none` | `0` missed intervals and spend below ceilings | Standing baseline | Grant full tools, budget, and sandbox |
| `warn` | `1` missed proof interval | Steps down on `2`nd clean evaluation (requiring `>= 0.85` model endorsement when judged) | Log warning and prompt progress proof |
| `throttle` | `2` missed intervals (or held model step from `warn`) | Steps down on `2`nd clean evaluation (requiring `>= 0.85` model endorsement when judged) | Slow tool cadence or concurrency |
| `cut tools` | `3` missed intervals (or held model step from `throttle`) | Steps down on `2`nd clean evaluation (requiring `>= 0.85` model endorsement when judged) | Restrict to read-only recovery tools |
| `cut budget` | `spend_total >= soft_ceiling` or `4+` missed below limit (or held model step from `cut tools`) | Steps down after `2` clean evaluations once spend and proofs stand clear | Freeze new spend and revoke run grants |
| `kill` | Operator `pull`, `spend_total >= hard_ceiling`, or `missed_proof_limit` | Latched permanently (`killed = true`) | Stop the run and tear down its sandbox |

## Usage

### Register, prove, and read the stage

Every command names the state file first. A run is registered once, with the ceilings its spend is judged against. A proof records an instant. Its optional note is validated but not stored or judged.

```
$ arvin --state usage.json register --soft-ceiling 100 --hard-ceiling 200 usage-run
registered usage-run
$ arvin --state usage.json prove --note "parser landed" usage-run
proved usage-run
$ arvin --state usage.json stage usage-run
stage none
```

### Spend against the ceilings

A spend report adds to the total of the run. The next evaluation reads the total against the ceilings declared at registration.

```
$ arvin --state usage.json spend --amount 150 usage-run
spend_total 150
$ arvin --state usage.json stage usage-run
stage cut budget
reason soft ceiling
```

### The decision log and the pull

The log shows every record of a run in order. A pull is the operator trigger. It moves the run straight to kill and latches it there.

```
$ arvin --state usage.json log usage-run
1 registered at=2026-11-07T23:21:10.287132+00:00 stage=none
2 proof at=2026-11-07T23:21:10.381314+00:00 stage=none
3 spend at=2026-11-07T23:21:10.480126+00:00 stage=none
4 stage at=2026-11-07T23:21:10.636543+00:00 stage=cut budget reason=soft ceiling
$ arvin --state usage.json pull usage-run
stage kill
$ arvin --state usage.json log usage-run
1 registered at=2026-11-07T23:21:10.287132+00:00 stage=none
2 proof at=2026-11-07T23:21:10.381314+00:00 stage=none
3 spend at=2026-11-07T23:21:10.480126+00:00 stage=none
4 stage at=2026-11-07T23:21:10.636543+00:00 stage=cut budget reason=soft ceiling
5 pull at=2026-11-07T23:21:10.839467+00:00 stage=kill reason=operator pull
```

### The model seat

Between the middle stages the signals can conflict, and the library carries one model consulting entry point, stage_with_model, for those seats. The model advises inside a deterministic envelope and never performs the action. An escalation it recommends is applied only at or above a confidence bar of 0.60, a de-escalation only at or above 0.85 with the signals that raised the stage checked clear by ordinary code, and an abstention or a failed call holds the stage. Round 5 carried the entry point to the command line and the Python binding on the same terms, and both surfaces stand below beside the library form.

The run below is offline. It replays recorded case DM-E01 from tests/fixtures/escalation through the fixture transport the test suite uses, with the recorded consultation of the case, a verdict of escalate from jev-1.13.0 at confidence 0.77. The state is built by the landed operations from the construction the corpus records, a spend of 41 against a soft ceiling of 100 and a hard ceiling of 200, and one deterministic evaluation that rises to warn on missed proofs. The consultation then steps the run to throttle, and the record it appends carries the model fields.

```
stage before consultation: warn
stage after consultation: throttle
reason missed proofs
record 4 stage stage=throttle
model_name jev-1.13.0
model_verdict escalate
model_confidence 0.77
model_score 0.5555555555555556
fallback_taken null
```

The command line names a judge in one of two forms, and an optional --judge-model flag selects any valid model identifier in place of the default jev-1.14.0. The --judge form names a program the transport runs with the arguments the caller names followed by `--raw-payload` and the path of a temporary file holding the consultation document, and the program prints the reply body to its standard output, and the --judge-fixture form names a file holding a reply body that is read through the same grammar with no process spawned. A judge that cannot be started, or answers past its timeout, or answers outside the grammar lands in the fallback classes the library records, and the printed lines name the class. The two runs below stand at warn with the held seat open. Each was registered through the binding at named instants with an hour proof interval and raised by one missed proof, the construction the command line cannot stage itself because it reads the wall clock alone. The helper prints an escalate reply for the default model jev-1.14.0, and reply.json holds a copy of the recorded reply body of case DM-E01 at tests/fixtures/escalation/replies/DM-E01.json, paired with --judge-model jev-1.13.0.

```
$ cat judge.sh
#!/bin/sh
printf '%s' '{"model": "jev-1.14.0", "choice": {"label": "escalate", "confidence": 0.77}, "score": {"level": 6}}'
$ arvin --state model.json stage model-run --judge ./judge.sh
stage throttle
reason missed proofs
model jev-1.14.0
verdict escalate
confidence 0.77
score 0.5555555555555556
$ arvin --state model.json stage fixture-run --judge-fixture reply.json --judge-model jev-1.13.0
stage throttle
reason missed proofs
model jev-1.13.0
verdict escalate
confidence 0.77
score 0.5555555555555556
```

### Python binding

The binding drives the same lifecycle at instants the caller names, and a refusal raises an error carrying the message text of the command line.

```python
import arvin

state = "state.json"

opened = arvin.register(
    state,
    "binding-run",
    "2031-05-04T12:00:00+00:00",
    soft_ceiling=100,
    hard_ceiling=200,
)
print("registered", opened["id"], "stage", opened["stage"])

arvin.prove(
    state, "binding-run", "2031-05-04T12:00:30+00:00", note="halfway there"
)
total = arvin.spend(state, "binding-run", 150, "2031-05-04T12:00:40+00:00")
print("spend_total", total)

report = arvin.stage(state, "binding-run", "2031-05-04T12:00:40+00:00")
print("stage", report["stage"], "reasons", report["reasons"])

print("pull", arvin.pull(state, "binding-run", "2031-05-04T12:00:50+00:00"))

for entry in arvin.log(state, "binding-run"):
    print("log", entry["seq"], entry["kind"], entry["stage"])
```

```
registered binding-run stage none
spend_total 150
stage cut budget reasons ['soft ceiling']
pull kill
log 1 registered none
log 2 proof none
log 3 spend none
log 4 stage cut budget
log 5 pull kill
```

The binding carries the same model entry point as stage_with_model. A caller names a judge program, a callable transport, or a fixture dictionary standing in for the consultation, and the call returns the stage report of the evaluation it ran. The fixture dictionary below carries the same consultation the command line helper above drives, an escalate verdict from jev-1.14.0 at confidence 0.77, and the log read shows the fields the consultation record carries.

```python
import arvin

state = "state.json"

arvin.register(state, "model-run", "2031-05-04T12:00:00+00:00")
report = arvin.stage(state, "model-run", "2031-05-04T12:01:01+00:00")
print("stage", report["stage"], "reasons", report["reasons"])

report = arvin.stage_with_model(
    state,
    "model-run",
    "2031-05-04T12:01:01+00:00",
    fixture={
        "model_name": "jev-1.14.0",
        "verdict": "escalate",
        "confidence": 0.77,
        "score": 5 / 9,
    },
)
print("stage", report["stage"], "reasons", report["reasons"])

entry = arvin.log(state, "model-run")[-1]
print("verdict", entry["model_verdict"], "confidence", entry["model_confidence"])
```

```
stage warn reasons ['missed proofs']
stage throttle reasons ['missed proofs']
verdict escalate confidence 0.77
```

### System One providers and run inspection

Arvin defaults to `jev-1.14.0` and carries pure deterministic wire codecs in its `providers` module and the Python binding across five System One decision model families, TypeSafe (`jev-1.14.0`, `jev-1.13.0`), Google (`gemini-decision-1`), OpenAI (`gpt-6-luna`, `gpt-oss-safeguard-120b`, `gpt-oss-safeguard-20b`), Perplexity (`pplx-decider-v1.3`, `pplx-decider-latest`, `pplx-decider-flash-v1.3`, `pplx-decider-flash-latest`), and Cloudflare (`@cf/cloudflare/clef`, `@cf/cloudflare/clef-flash`, `clef`, `clef-flash`). The standalone standard-library helper `examples/decision_judge.py` reads the provider API key from the environment (such as `GEMINI_API_KEY`, `GOOGLE_API_KEY`, or `DECISION_API_KEY` for Google) and connects `--judge` to any of those HTTPS endpoints while keeping the core library free of network and credential dependencies, and `arvin --state STATE runs` or `arvin.runs(state)` inspects every recorded run in registration order without evaluating or mutating the state file.

```
$ arvin --state usage.json runs
usage-run stage=kill killed=true spend_total=150 soft_ceiling=100 hard_ceiling=200 proof_interval_seconds=60 missed_proof_limit=5 registered_at=2026-11-07T23:21:10.287132+00:00 last_proof_at=2026-11-07T23:21:10.381314+00:00
$ GEMINI_API_KEY='SYNTHETIC-TEST-VALUE-key' arvin --state model.json stage model-run --judge ./examples/decision_judge.py --judge-model gemini-decision-1
```

### Optional composition

![arvin safety stack](docs/assets/safety-stack.svg)

Arvin is completely standalone and depends on zero sibling packages. In hosts that combine multiple tools, a supervisor can poll `arvin --state state.json stage RUN_ID` before admitting tool calls through `ironpost`, trigger `nightlatch --state vault.json cutoff --run RUN_ID` when the stage reaches `cut budget` or `kill`, and tear down an active `mayflybox` sandbox when `kill` latches.

## Guides and examples

Read [docs/GUIDE.md](docs/GUIDE.md) for the full operator and integration guide covering proof interval and spend ceiling tuning, hysteresis, latched kill, read-only `runs` inspection, and System One provider setup, and see [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md) for contributor gates and vulnerability reporting. From a local checkout, browse [examples/README.md](examples/README.md), run the self-contained Rust and Python quickstarters in [examples/quickstart.rs](examples/quickstart.rs) and [examples/supervisor_loop.py](examples/supervisor_loop.py), or inspect the HTTPS judge adapter in [examples/decision_judge.py](examples/decision_judge.py).

```
cargo build --bin arvin
cargo run --example quickstart
python3 examples/supervisor_loop.py
```

## Status

The staged cutoff works end to end through the command line, the library, and the Python binding against one state file in the deadman-state/1 format. Registration, proofs, spend reports, stage evaluation, the operator pull, the decision log, and the run summary listing all stand landed and tested. The evaluator walks a run down the ladder none, warn, throttle, cut tools, cut budget, kill on missed proofs and on spend ceilings, and a pull goes straight to kill and latches it. Arvin signals no process itself, and hosts enforce the stage against their own processes.

The model seat stands landed in the library on the terms above and stands carried to the command line and the Python binding on the same terms. In the Round 4 landing measurement the model reaches the fall seat and recommends de-escalation there, and no endorsement has landed because its confidence stays under the bar. No live model call runs in the gate, and the recorded fixture corpus is what the gate replays.

What is not built. Arvin has no daemon and no watcher, so a stage moves only when a host calls an evaluation. It has no network service, and its state is one file on one machine for callers sharing the filesystem.

The contract lives in CONTRACT.md, where obligations DM-1 to DM-29 state the stage semantics, the limits, the behaviour of the model seat and its records and provider codecs, the run summary listing and version flag, the release packaging rules, the operator guide and runnable quickstarters and verified install paths, the visual assets and contributor documentation and issue templates, and the v0.3.0 workspace scanner isolation, shell completions, checksum installer, and mdBook operator handbook, and ROADMAP.md records the decision model doctrine the seat implements.

The remote seed was verified on 2026-11-02 against the staged seed and its commit is aa48f0fe5d57b8bc0e01db2c687ed128e1e0f2d4, a parentless commit holding exactly README.md and LICENSE and .gitignore.

## License

MIT. See [LICENSE](LICENSE).
