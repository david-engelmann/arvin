# Architecture and Guarantees

Every mutating call in `arvin` runs inside one deterministic state transition envelope.

1. **Exclusive lock acquisition** opens `<state>.lock` alongside the state path and acquires an exclusive advisory file lock (`flock` on Unix, `LockFileEx` on Windows), verifying inode or file-index identity so concurrent supervisors never race over a stale descriptor.
2. **Strict state parsing** validates the `deadman-state/1` JSON document with duplicate-key rejection, monotonic microsecond RFC 3339 timestamps, and gapless `1..N` decision log sequence numbers.
3. **Deterministic trigger evaluation** computes whole missed proof intervals since `last_proof_at` (or `registered_at` before the first proof) and compares `spend_total` against `soft_ceiling` and `hard_ceiling`.
4. **Two-evaluation fall hysteresis and latched `kill`** apply upward escalations immediately, require two consecutive clean evaluations before stepping a non-terminal stage down, and hold `killed = true` permanently once `kill` is reached.
5. **Bounded System One consultation** (`stage_with_model` or `--judge`) consults a fast decision model only at the three middle stages (`warn`, `throttle`, `cut tools`), stepping at most one rung up at confidence `>= 0.60` or endorsing a single-step fall at confidence `>= 0.85` when deterministic triggers already stand clear, and never moving any run directly to `kill`.
6. **Atomic publication** writes the updated JSON state and appended log record to a sibling temporary file, flushes to disk, and renames over the target state path before releasing the lock.
