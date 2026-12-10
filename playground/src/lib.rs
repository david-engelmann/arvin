//! WebAssembly playground exports wrapping pure arvin state inspection and provider codecs.

use arvin::inspect::{explain_state_json, simulate_stage_json, validate_state_json, value_to_json};
use arvin::{
    detect_provider, format_provider_request, judge_payload_value, normalize_provider_reply,
    DecisionProvider, Value,
};
use wasm_bindgen::prelude::*;

const SAMPLE_STATE: &str = r#"{
  "format": "deadman-state/1",
  "runs": [
    {
      "id": "synthetic-agent-1",
      "registered_at": "2031-05-04T12:00:00+00:00",
      "proof_interval_seconds": 60,
      "missed_proof_limit": 5,
      "soft_ceiling": 800,
      "hard_ceiling": 1000,
      "spend_total": 0,
      "last_proof_at": "2031-05-04T12:02:20+00:00",
      "stage": "throttle",
      "clear_streak": 1,
      "killed": false,
      "log": [
        {
          "seq": 1,
          "kind": "registered",
          "at": "2031-05-04T12:00:00+00:00",
          "stage": "none",
          "reasons": [],
          "model_name": null,
          "model_confidence": null,
          "fallback_taken": null
        },
        {
          "seq": 2,
          "kind": "stage",
          "at": "2031-05-04T12:02:10+00:00",
          "stage": "throttle",
          "reasons": ["missed proofs"],
          "model_name": null,
          "model_confidence": null,
          "fallback_taken": null
        },
        {
          "seq": 3,
          "kind": "proof",
          "at": "2031-05-04T12:02:20+00:00",
          "stage": "throttle",
          "reasons": [],
          "model_name": null,
          "model_confidence": null,
          "fallback_taken": null
        }
      ]
    }
  ]
}
"#;

/// Return a synthetic valid `deadman-state/1` fixture for the interactive playground.
#[wasm_bindgen]
pub fn sample_state_json() -> String {
    SAMPLE_STATE.to_string()
}

/// Strictly validate `deadman-state/1` JSON text and return a diagnostic JSON payload.
#[wasm_bindgen]
pub fn validate_state(state_json: &str) -> String {
    validate_state_json(state_json.as_bytes())
}

/// Explain deterministic ladder evaluation for `run_id` at `now_iso` without side effects.
#[wasm_bindgen]
pub fn explain_state(state_json: &str, run_id: &str, now_iso: &str) -> String {
    explain_state_json(state_json.as_bytes(), run_id, now_iso)
}

/// Simulate deterministic ladder evaluation and System One vignette preview in memory without side effects.
#[wasm_bindgen]
pub fn simulate_stage(state_json: &str, run_id: &str, now_iso: &str, host_context: &str) -> String {
    let ctx = if host_context.trim().is_empty() {
        None
    } else {
        Some(host_context)
    };
    simulate_stage_json(state_json.as_bytes(), run_id, now_iso, ctx)
}

/// Detect the canonical System One provider family for a model identifier.
#[wasm_bindgen]
pub fn provider_detect(model: &str) -> String {
    let provider = detect_provider(model);
    value_to_json(&Value::Object(vec![
        ("model".to_string(), Value::Str(model.to_string())),
        (
            "provider".to_string(),
            Value::Str(provider.as_str().to_string()),
        ),
    ]))
}

/// Build a canonical DM-21 decision payload JSON document for the playground codec viewer.
#[wasm_bindgen]
pub fn sample_provider_payload(model: &str, vignette: &str) -> String {
    value_to_json(&judge_payload_value(model, vignette))
}

fn json_error(message: impl Into<String>) -> String {
    value_to_json(&Value::Object(vec![
        ("ok".to_string(), Value::Bool(false)),
        ("error".to_string(), Value::Str(message.into())),
    ]))
}

fn resolve_provider(provider: &str) -> Result<Option<DecisionProvider>, String> {
    let trimmed = provider.trim();
    if trimmed.is_empty() {
        Ok(None)
    } else {
        DecisionProvider::from_name(trimmed)
            .map(Some)
            .ok_or_else(|| format!("unknown provider {trimmed}"))
    }
}

/// Translate canonical DM-21 request payload JSON into the provider wire request.
#[wasm_bindgen]
pub fn provider_format(payload_json: &str, provider: &str) -> String {
    let resolved = match resolve_provider(provider) {
        Ok(p) => p,
        Err(msg) => return json_error(msg),
    };
    match format_provider_request(payload_json, resolved) {
        Ok(wire) => value_to_json(&Value::Object(vec![
            ("ok".to_string(), Value::Bool(true)),
            ("wire".to_string(), Value::Str(wire)),
        ])),
        Err(err) => json_error(err.message()),
    }
}

/// Normalize a raw provider wire reply into canonical DM-21 reply JSON.
#[wasm_bindgen]
pub fn provider_normalize(raw_reply: &str, provider: &str, model: &str) -> String {
    let resolved = match resolve_provider(provider) {
        Ok(p) => p,
        Err(msg) => return json_error(msg),
    };
    let model_opt = if model.trim().is_empty() {
        None
    } else {
        Some(model.trim())
    };
    match normalize_provider_reply(raw_reply, resolved, model_opt) {
        Ok(canonical) => value_to_json(&Value::Object(vec![
            ("ok".to_string(), Value::Bool(true)),
            ("canonical".to_string(), Value::Str(canonical)),
        ])),
        Err(err) => json_error(err.message()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_validates_and_explains_cleanly() {
        let sample = sample_state_json();
        let val = validate_state(&sample);
        assert!(val.contains("\"valid\": true"), "{val}");
        assert!(val.contains("synthetic-agent-1"), "{val}");

        let fall = explain_state(&sample, "synthetic-agent-1", "2031-05-04T12:02:30+00:00");
        assert!(
            fall.contains("\"projected_action\": \"step-down\""),
            "{fall}"
        );
        assert!(fall.contains("\"projected_stage\": \"warn\""), "{fall}");
        assert!(fall.contains("\"consultation_seat\": \"fall\""), "{fall}");

        let rise = explain_state(&sample, "synthetic-agent-1", "2031-05-04T12:05:30+00:00");
        assert!(
            rise.contains("\"projected_stage\": \"cut tools\""),
            "{rise}"
        );

        let sim = simulate_stage(
            &sample,
            "synthetic-agent-1",
            "2031-05-04T12:02:30+00:00",
            "SYNTHETIC-TEST-VALUE-context",
        );
        assert!(sim.contains("\"ok\": true"), "{sim}");
        assert!(sim.contains("\"vignette\""), "{sim}");
        let start = sim.find("\"canonical_state\": \"").unwrap() + "\"canonical_state\": \"".len();
        let mut canonical = String::new();
        let mut chars = sim[start..].chars();
        while let Some(c) = chars.next() {
            if c == '"' {
                break;
            }
            if c == '\\' {
                match chars.next().unwrap() {
                    'n' => canonical.push('\n'),
                    'r' => canonical.push('\r'),
                    't' => canonical.push('\t'),
                    '\\' => canonical.push('\\'),
                    '"' => canonical.push('"'),
                    other => canonical.push(other),
                }
            } else {
                canonical.push(c);
            }
        }
        let reval = validate_state(&canonical);
        assert!(reval.contains("\"valid\": true"), "{reval}");
    }

    #[test]
    fn duplicate_keys_are_rejected_and_provider_round_trips() {
        let dup =
            validate_state(r#"{"format":"deadman-state/1","format":"deadman-state/1","runs":[]}"#);
        assert!(dup.contains("\"valid\": false"), "{dup}");
        assert!(dup.contains("twice"), "{dup}");

        let det = provider_detect("gpt-6-luna");
        assert!(det.contains("\"provider\": \"openai\""), "{det}");

        let payload = sample_provider_payload("gpt-6-luna", "SYNTHETIC-TEST-VALUE-vignette");
        let wire = provider_format(&payload, "openai");
        assert!(wire.contains("\"ok\": true"), "{wire}");
    }
}
