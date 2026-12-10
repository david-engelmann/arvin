# Quickstart

Drive a full deterministic lifecycle in thirty seconds with zero external services.

## 1. Register a bounded run

```sh
arvin --state runs.json register agent-01 \
  --proof-interval 60 \
  --missed-limit 5 \
  --soft-ceiling 500 \
  --hard-ceiling 900
```

## 2. Validate without mutating or creating lock files

```sh
arvin validate runs.json
```

Read-only inspection refuses symbolic links and never creates a companion `.lock` file when the target path is absent.

## 3. Record progress and spend

```sh
arvin --state runs.json prove agent-01 --note "indexed workspace"
arvin --state runs.json spend --amount 550 agent-01
```

Once spend meets or exceeds `soft_ceiling` (`500`), evaluating the run warrants `cut budget`.

## 4. Dry-run explain before advancing state

```sh
arvin explain runs.json agent-01 2031-05-04T12:03:00+00:00
```

`arvin explain` projects missed proof intervals, active trigger labels, staleness against the DM-19 reference instant, hysteresis clear streak, and any open System One consultation seat without touching `runs.json`.

## 5. Emergency cutoff

```sh
arvin --state runs.json pull agent-01
arvin --state runs.json log agent-01
```

An operator `pull` immediately moves the run to latched `kill` and appends the final audit record in the same atomic rename.
