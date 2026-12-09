# System One Judges

Arvin keeps deterministic triggers primary and opens an optional System One consultation seat only at the middle rungs (`warn`, `throttle`, and `cut tools`).

## Confidence bars and combination rules

| Seat state | Model verdict | Required confidence | Resulting stage change |
| --- | --- | --- | --- |
| `held` (`warranted == recorded`) | `escalate` | At least `0.60` (`ESCALATION_BAR`) | Step up exactly one rung |
| `held` (`warranted == recorded`) | Any other or fallback | Any | Hold recorded stage |
| `fall` (`warranted < recorded`, `clear_streak == 1`, fresh) | `de-escalate` | At least `0.85` (`DE_ESCALATION_BAR`) | Step down one rung when signals cleared |
| `fall` (`warranted < recorded`, `clear_streak == 1`, fresh) | Below `0.85` `de-escalate` | Less than `0.85` | Hold stage and certify `streak_ancestry` for second clean eval |

No judge verdict ever raises a run directly to `kill`, and no judge consultation runs on stale instants (`now < reference_instant`).

## Five supported provider dialects

Arvin translates between canonical `DM-21` payloads and wire envelopes across TypeSafe (`jev-1.14.0`, `jev-1.13.0`), Google (`gemini-decision-1`), OpenAI (`gpt-6-luna`, `gpt-oss-safeguard-120b`, `gpt-oss-safeguard-20b`), Perplexity (`pplx-decider-v1.3` and family), and Cloudflare (`@cf/cloudflare/clef`, `@cf/cloudflare/clef-flash`, `clef`, `clef-flash`).

Use `arvin --state runs.json stage run-id --judge-fixture reply.json` for deterministic offline replay, or run `examples/decision_judge.py` as an isolated HTTPS adapter.
