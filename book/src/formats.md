# Wire Formats

## State document (`deadman-state/1`)

Every `arvin` state file sets `format` to `deadman-state/1` alongside a `runs` array preserving registration order. Each run object stores `id`, `registered_at`, `proof_interval_seconds`, `missed_proof_limit`, `soft_ceiling`, `hard_ceiling`, `spend_total`, `last_proof_at`, `stage`, `clear_streak`, `killed`, optional `streak_ancestry` during an active below-bar certification, and a gapless `log` array.

## Decision log records

Each record carries `seq` (`1..N` with zero gaps), `kind` (`registered`, `proof`, `spend`, `pull`, or `stage`), UTC-offset timestamp `at`, evaluated `stage`, deduplicated `reasons`, and nullable model fields `model_name`, `model_confidence`, `fallback_taken`, `model_verdict`, `model_score`, and `model_ancestry`.

## Validation boundaries

Strict JSON parsing rejects duplicate object keys at every nesting depth, non-finite numbers, invalid UTF-8 escapes, integers wider than 4,300 decimal digits, and nesting deeper than 256 levels. Document validation verifies chronological record invariants and log tail parity with stored `stage` and `spend_total`.
