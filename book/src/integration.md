# Shell Completions and Defense-in-Depth Integration

## Installing shell completions

Generate completion scripts directly from the `arvin` binary for your shell.

```sh
arvin completions bash > ~/.local/share/bash-completion/completions/arvin
arvin completions zsh > ~/.zfunc/_arvin
arvin completions fish > ~/.config/fish/completions/arvin.fish
arvin completions powershell > arvin.ps1
```

## Browser WebAssembly Playground

Inspect `deadman-state/1` documents, step deterministic evaluations, and inspect System One wire requests locally inside the zero-server [WebAssembly Playground](https://david-engelmann.github.io/arvin/playground/).

## Composing `arvin` with `ironpost`, `nightlatch`, and `mayflybox`

Arvin carries zero dependencies on sibling tools and signals no OS process directly. Hosts wire evaluated stages to enforcement actions across sibling layers.

- `ironpost` gates proposed tool calls before execution.
- `nightlatch` holds encrypted credentials and revokes active tokens when `arvin` reaches `cut budget` or `kill`.
- `mayflybox` runs tasks inside disposable sandboxes torn down cleanly on cutoff.

```python
import subprocess
import arvin

report = arvin.stage("runs.json", "agent-42", "2031-05-04T12:05:00+00:00")
stage = report["stage"]

if stage in ("cut budget", "kill"):
    subprocess.run(
        ["nightlatch", "--state", "vault.json", "cutoff", "--run", "agent-42"],
        check=True,
    )
if stage == "kill":
    raise SystemExit("agent-42 reached latched kill")
```

For a complete runnable walkthrough verified end to end on Ubuntu 24.04 uniting `arvin`, `ironpost`, `nightlatch`, and `mayflybox`, see [Four-Tool Suite Composition](https://david-engelmann.github.io/mayflybox/suite-composition.html) and [`examples/suite-composition/run.py`](https://github.com/david-engelmann/mayflybox/blob/main/examples/suite-composition/run.py).
