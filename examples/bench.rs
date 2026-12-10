//! Synthetic microbenchmarks for arvin's core state validation, stage evaluation, and provider codecs.

use std::hint::black_box;
use std::time::{Duration, Instant};

use arvin::inspect::{simulate_stage_json, value_to_json};
use arvin::{
    detect_provider, explain_state_bytes, format_provider_request, judge_payload_value,
    normalize_provider_reply, validate_state_bytes,
};

fn build_synthetic_state(num_runs: usize) -> Vec<u8> {
    let mut out = String::from("{\n  \"format\": \"deadman-state/1\",\n  \"runs\": [\n");
    for i in 0..num_runs {
        let comma = if i + 1 < num_runs { "," } else { "" };
        out.push_str(&format!(
            "    {{\n\
               \"id\": \"synthetic-run-{i:04}\",\n\
               \"registered_at\": \"2031-05-04T12:00:00+00:00\",\n\
               \"proof_interval_seconds\": 60,\n\
               \"missed_proof_limit\": 5,\n\
               \"soft_ceiling\": 800,\n\
               \"hard_ceiling\": 1000,\n\
               \"spend_total\": 0,\n\
               \"last_proof_at\": \"2031-05-04T12:02:00+00:00\",\n\
               \"stage\": \"warn\",\n\
               \"clear_streak\": 1,\n\
               \"killed\": false,\n\
               \"log\": [\n\
                 {{\n\
                   \"seq\": 1,\n\
                   \"kind\": \"registered\",\n\
                   \"at\": \"2031-05-04T12:00:00+00:00\",\n\
                   \"stage\": \"none\",\n\
                   \"reasons\": [],\n\
                   \"model_name\": null,\n\
                   \"model_confidence\": null,\n\
                   \"fallback_taken\": null\n\
                 }},\n\
                 {{\n\
                   \"seq\": 2,\n\
                   \"kind\": \"stage\",\n\
                   \"at\": \"2031-05-04T12:01:30+00:00\",\n\
                   \"stage\": \"warn\",\n\
                   \"reasons\": [\"missed proofs\"],\n\
                   \"model_name\": null,\n\
                   \"model_confidence\": null,\n\
                   \"fallback_taken\": null\n\
                 }},\n\
                 {{\n\
                   \"seq\": 3,\n\
                   \"kind\": \"proof\",\n\
                   \"at\": \"2031-05-04T12:02:00+00:00\",\n\
                   \"stage\": \"warn\",\n\
                   \"reasons\": [],\n\
                   \"model_name\": null,\n\
                   \"model_confidence\": null,\n\
                   \"fallback_taken\": null\n\
                 }}\n\
               ]\n\
             }}{comma}\n"
        ));
    }
    out.push_str("  ]\n}\n");
    out.into_bytes()
}

fn bench<F: FnMut()>(name: &str, iters: u32, mut f: F) {
    for _ in 0..10 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed: Duration = start.elapsed();
    let per_op_us = (elapsed.as_secs_f64() * 1_000_000.0) / f64::from(iters);
    let ops_per_sec = f64::from(iters) / elapsed.as_secs_f64();
    println!("{name:<36} {iters:>6} iters  {per_op_us:>8.2} us/op  {ops_per_sec:>10.0} ops/s");
}

fn main() {
    let single_state = build_synthetic_state(1);
    let multi_state = build_synthetic_state(100);
    let payload = value_to_json(&judge_payload_value(
        "gpt-6-luna",
        "SYNTHETIC-TEST-VALUE-vignette",
    ));
    let openai_reply = r#"{"model":"gpt-6-luna","answers":{"verdict":{"choice":"hold","probabilities":{"hold":0.85,"escalate":0.05,"de-escalate":0.05,"other":0.05}},"score":{"score":3.0}}}"#;

    println!("arvin synthetic benchmark (deadman-state/1)");
    bench("validate_state_bytes (1 run)", 5000, || {
        let rep = validate_state_bytes(black_box(&single_state)).unwrap();
        black_box(rep);
    });
    bench("validate_state_bytes (100 runs)", 200, || {
        let rep = validate_state_bytes(black_box(&multi_state)).unwrap();
        black_box(rep);
    });
    bench("explain_state_bytes (warm step-down)", 5000, || {
        let rep = explain_state_bytes(
            black_box(&single_state),
            black_box("synthetic-run-0000"),
            black_box("2031-05-04T12:02:15+00:00"),
        )
        .unwrap();
        black_box(rep);
    });
    bench("simulate_stage_json + vignette", 2000, || {
        let sim = simulate_stage_json(
            black_box(&single_state),
            black_box("synthetic-run-0000"),
            black_box("2031-05-04T12:04:15+00:00"),
            Some("SYNTHETIC-TEST-VALUE-context"),
        );
        black_box(sim);
    });
    bench("detect_provider + openai codec", 5000, || {
        let p = detect_provider(black_box("gpt-6-luna"));
        let req = format_provider_request(black_box(&payload), Some(p)).unwrap();
        let norm =
            normalize_provider_reply(black_box(openai_reply), Some(p), Some("gpt-6-luna")).unwrap();
        black_box((p, req, norm));
    });
}
