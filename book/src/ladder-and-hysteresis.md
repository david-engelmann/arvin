# Ladder and Hysteresis

Arvin separates fast upward cutoff response from cautious downward recovery across six fixed rungs.

## Six fixed stage names

| Rung index | Stage name | Primary upward trigger | Host enforcement action |
| --- | --- | --- | --- |
| `0` | `none` | Initial baseline | Normal execution permitted |
| `1` | `warn` | `1` missed proof interval | Emit warning and tighten watch |
| `2` | `throttle` | `2` missed proof intervals | Slow tool call cadence |
| `3` | `cut tools` | `3` missed proof intervals | Disable side-effect tools |
| `4` | `cut budget` | `4+` missed or spend at `soft_ceiling` | Halt discretionary model spend |
| `5` | `kill` | `missed_proof_limit`, `hard_ceiling`, or `pull` | Terminate run permanently |

## Asymmetric transition rules

1. **Immediate escalation** moves the run straight up whenever the warranted stage exceeds the recorded stage and clears `clear_streak` to `0`.
2. **Two-evaluation fall hysteresis** increments `clear_streak` when the warranted stage drops below a middle recorded stage (`warn` through `cut tools` or non-latched `cut budget`) at a fresh instant. Only on the second consecutive clean evaluation does the stage step down by one rung.
3. **Stale clock safety** keeps `clear_streak` unchanged when an evaluation arrives at an instant earlier than the latest registered, proof, or stage timestamp.
4. **Latched kill** sets `killed` to `true` as soon as a run reaches stage `kill`. No subsequent proof, spend change, or consultation ever clears a latched kill.
