# Shell Completions and Defense-in-Depth Integration

## Installing shell completions

Generate completion scripts directly from the `arvin` binary for your shell.

```sh
arvin completions bash > ~/.local/share/bash-completion/completions/arvin
arvin completions zsh > ~/.zfunc/_arvin
arvin completions fish > ~/.config/fish/completions/arvin.fish
arvin completions powershell > arvin.ps1
```

## Composing `arvin` with `ironpost`, `nightlatch`, and `mayflybox`

Arvin carries zero dependencies on sibling tools and works in any agent loop. When paired with the sibling safety tools, a supervisor wires each stage to concrete enforcement.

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
