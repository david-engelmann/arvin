//! Read-only state inspection, deterministic ladder explanation, and pure WASM-safe diagnostics.

use std::cmp::Ordering;

use crate::evaluate::{
    consultation_fields, missed_proofs, reference_instant, stage_index, warrant, Consultation, Seat,
};
use crate::instant::{format_instant, parse_instant, validate_now};
use crate::join::{empty_document, missed_warrant_index, validate_document, Document, Record, Run};
use crate::reader::{parse_document, ParseFailure};
use crate::transport::judge_payload;
use crate::validate::{run_id_text, validate_name};
use crate::value::{corrupt, py_repr_str, Error, JsonInt, Result, Value};
use crate::vignette::render_vignette;
use crate::writer::{dump_value, json_int_value, write_document};
use crate::{FORMAT_NAME, HOST_CONTEXT_MAX, MODEL_NAME, STAGES};

/// Non-mutating run summary projected from a validated `deadman-state/1` document.
#[derive(Clone, Debug, PartialEq)]
pub struct RunSnapshot {
    /// The run identifier.
    pub id: String,
    /// The registration timestamp in canonical offset spelling.
    pub registered_at: String,
    /// Proof interval in whole seconds.
    pub proof_interval_seconds: Value,
    /// Missed proof count that warrants `kill`.
    pub missed_proof_limit: i64,
    /// Optional spend threshold warranting `cut budget`.
    pub soft_ceiling: Option<i64>,
    /// Optional spend threshold warranting latched `kill`.
    pub hard_ceiling: Option<i64>,
    /// Accumulated spend recorded so far.
    pub spend_total: i64,
    /// Timestamp of the latest recorded progress proof, if any.
    pub last_proof_at: Option<String>,
    /// Current recorded stage name.
    pub stage: String,
    /// Current hysteresis clear streak.
    pub clear_streak: Value,
    /// Whether `kill` has latched.
    pub killed: bool,
    /// Whether a below-bar `de-escalate` certification currently stands active.
    pub streak_ancestry: bool,
    /// Total number of recorded log entries for the run.
    pub log_len: usize,
}

/// Pure validation summary for a `deadman-state/1` document.
#[derive(Clone, Debug, PartialEq)]
pub struct ValidationReport {
    /// Whether strict parsing and `DM-8` validation succeeded.
    pub valid: bool,
    /// Document format identifier when valid.
    pub format: String,
    /// Per-run non-mutating snapshots in registration order.
    pub runs: Vec<RunSnapshot>,
}

/// Deterministic dry-run explanation of a run's standing state and next evaluation at `now`.
#[derive(Clone, Debug, PartialEq)]
pub struct ExplainReport {
    /// Run identifier explained.
    pub run: String,
    /// Timestamp at which the explanation was computed.
    pub now: String,
    /// Recorded stage currently stored in the document.
    pub recorded_stage: String,
    /// Whether `kill` has already latched on the run.
    pub killed: bool,
    /// Stage currently warranted by live triggers (`hard ceiling`, `soft ceiling`, `missed proofs`).
    pub warranted_stage: String,
    /// Next deterministic stage under a deterministic `stage` call at `now`.
    pub projected_stage: String,
    /// Deterministic transition action classification (`latched-kill`, `rise`, `hold`, `streak-increment`, `step-down`, or `stale-hold`).
    pub projected_action: String,
    /// Trigger labels active at `now`.
    pub reasons: Vec<String>,
    /// Whole missed proof intervals at `now` (`0` when deadline-exact or earlier).
    pub missed_proofs: String,
    /// Stage warranted by missed proof count alone at `now`.
    pub missed_proof_warrant: String,
    /// Proof interval in whole seconds.
    pub proof_interval_seconds: Value,
    /// Missed proof limit that warrants `kill`.
    pub missed_proof_limit: i64,
    /// Accumulated spend recorded for the run.
    pub spend_total: i64,
    /// Optional soft ceiling.
    pub soft_ceiling: Option<i64>,
    /// Optional hard ceiling.
    pub hard_ceiling: Option<i64>,
    /// Standing hysteresis clear streak.
    pub clear_streak: Value,
    /// Whether step-down ancestry stands certified.
    pub streak_ancestry: bool,
    /// Latest reference instant governing DM-19 freshness.
    pub reference_instant: String,
    /// Whether `now` precedes `reference_instant`.
    pub stale: bool,
    /// System One consultation seat opened when a judge transport is configured (`held`, `fall`, or `None`).
    pub consultation_seat: Option<String>,
    /// Number of recorded log entries.
    pub log_len: usize,
}

pub(crate) fn parse_and_validate_bytes(bytes: &[u8]) -> Result<Document> {
    let value = parse_document(bytes).map_err(|failure| match failure {
        ParseFailure::DuplicateKey(key) => corrupt(format!(
            "a key stands twice in the document, {}",
            py_repr_str(&key)
        )),
        ParseFailure::Syntax(detail) => corrupt(format!("the document does not parse, {detail}")),
    })?;
    validate_document(&value)
}

fn snapshot_run(run: &Run) -> RunSnapshot {
    RunSnapshot {
        id: run.id.clone(),
        registered_at: run.registered_at.clone(),
        proof_interval_seconds: json_int_value(&run.proof_interval_seconds),
        missed_proof_limit: run.missed_proof_limit,
        soft_ceiling: run.soft_ceiling,
        hard_ceiling: run.hard_ceiling,
        spend_total: run.spend_total,
        last_proof_at: run.last_proof_at.clone(),
        stage: run.stage.clone(),
        clear_streak: json_int_value(&run.clear_streak),
        killed: run.killed,
        streak_ancestry: run.streak_ancestry,
        log_len: run.log.len(),
    }
}

/// Strictly parse and validate a `deadman-state/1` byte slice with zero side effects.
pub fn validate_state_bytes(bytes: &[u8]) -> Result<ValidationReport> {
    let doc = parse_and_validate_bytes(bytes)?;
    Ok(ValidationReport {
        valid: true,
        format: FORMAT_NAME.to_string(),
        runs: doc.runs.iter().map(snapshot_run).collect(),
    })
}

/// Read the decision log records for `run_id` directly from validated `deadman-state/1` bytes.
pub fn log_from_bytes(bytes: &[u8], run_id: &str) -> Result<Vec<Record>> {
    let run_val = Value::Str(run_id.to_string());
    validate_name(&run_val)?;
    let target = run_id_text(&run_val);
    let doc = parse_and_validate_bytes(bytes)?;
    let run = doc
        .runs
        .into_iter()
        .find(|r| r.id == target)
        .ok_or_else(|| Error::NotFound(format!("unknown run {}", py_repr_str(&target))))?;
    Ok(run.log)
}

/// Explain a named run's deterministic evaluation state at `now_text` from raw `deadman-state/1` bytes.
pub fn explain_state_bytes(bytes: &[u8], run_id: &str, now_text: &str) -> Result<ExplainReport> {
    let run_val = Value::Str(run_id.to_string());
    validate_name(&run_val)?;
    let target = run_id_text(&run_val);
    let now = parse_instant(now_text).ok_or_else(|| {
        Error::InvalidRequest(format!(
            "the current instant holds unparseable text {}",
            py_repr_str(now_text)
        ))
    })?;
    validate_now(&now)?;
    let doc = parse_and_validate_bytes(bytes)?;
    let run = doc
        .runs
        .iter()
        .find(|r| r.id == target)
        .ok_or_else(|| Error::NotFound(format!("unknown run {}", py_repr_str(&target))))?;

    let missed = missed_proofs(run, &now)?;
    let (warranted_idx, reason_strs) = warrant(run, &now)?;
    let reasons: Vec<String> = reason_strs.iter().map(|s| (*s).to_string()).collect();
    let reference = reference_instant(run);
    let stale = now < reference;
    let recorded_idx = stage_index(&run.stage);
    let streak_at_one = run.clear_streak.cmp_i128(1) == Ordering::Equal;
    let middle = matches!(recorded_idx, 1..=3);

    let (projected_stage, projected_action, consultation_seat) = if run.killed {
        ("kill".to_string(), "latched-kill".to_string(), None)
    } else {
        let seat = if middle && warranted_idx == recorded_idx {
            Some("held".to_string())
        } else if middle && warranted_idx < recorded_idx && streak_at_one && !stale {
            Some("fall".to_string())
        } else {
            None
        };
        let (proj, action) = if warranted_idx > recorded_idx {
            (STAGES[warranted_idx].to_string(), "rise".to_string())
        } else if warranted_idx == recorded_idx {
            (run.stage.clone(), "hold".to_string())
        } else if stale {
            (run.stage.clone(), "stale-hold".to_string())
        } else if run.clear_streak.cmp_i128(1) != Ordering::Less {
            (
                STAGES[recorded_idx - 1].to_string(),
                "step-down".to_string(),
            )
        } else {
            (run.stage.clone(), "streak-increment".to_string())
        };
        (proj, action, seat)
    };

    let missed_str = missed.to_string();
    let missed_proof_warrant = missed_proofs_warrant_stage(&missed_str, run.missed_proof_limit);

    Ok(ExplainReport {
        run: target,
        now: format_instant(&now)?,
        recorded_stage: run.stage.clone(),
        killed: run.killed,
        warranted_stage: STAGES[warranted_idx].to_string(),
        projected_stage,
        projected_action,
        reasons,
        missed_proofs: missed_str,
        missed_proof_warrant,
        proof_interval_seconds: json_int_value(&run.proof_interval_seconds),
        missed_proof_limit: run.missed_proof_limit,
        spend_total: run.spend_total,
        soft_ceiling: run.soft_ceiling,
        hard_ceiling: run.hard_ceiling,
        clear_streak: json_int_value(&run.clear_streak),
        streak_ancestry: run.streak_ancestry,
        reference_instant: format_instant(&reference)?,
        stale,
        consultation_seat,
        log_len: run.log.len(),
    })
}

pub(crate) fn run_snapshot_to_value(run: &RunSnapshot) -> Value {
    Value::Object(vec![
        ("id".to_string(), Value::Str(run.id.clone())),
        (
            "registered_at".to_string(),
            Value::Str(run.registered_at.clone()),
        ),
        (
            "proof_interval_seconds".to_string(),
            run.proof_interval_seconds.clone(),
        ),
        (
            "missed_proof_limit".to_string(),
            Value::Int(run.missed_proof_limit as i128),
        ),
        (
            "soft_ceiling".to_string(),
            match run.soft_ceiling {
                Some(v) => Value::Int(v as i128),
                None => Value::Null,
            },
        ),
        (
            "hard_ceiling".to_string(),
            match run.hard_ceiling {
                Some(v) => Value::Int(v as i128),
                None => Value::Null,
            },
        ),
        (
            "spend_total".to_string(),
            Value::Int(run.spend_total as i128),
        ),
        (
            "last_proof_at".to_string(),
            match &run.last_proof_at {
                Some(s) => Value::Str(s.clone()),
                None => Value::Null,
            },
        ),
        ("stage".to_string(), Value::Str(run.stage.clone())),
        ("clear_streak".to_string(), run.clear_streak.clone()),
        ("killed".to_string(), Value::Bool(run.killed)),
        (
            "streak_ancestry".to_string(),
            Value::Bool(run.streak_ancestry),
        ),
        ("log_len".to_string(), Value::Int(run.log_len as i128)),
    ])
}

/// Convert a [`ValidationReport`] to a structured [`Value`].
pub fn validation_report_to_value(report: &ValidationReport) -> Value {
    Value::Object(vec![
        ("valid".to_string(), Value::Bool(report.valid)),
        ("format".to_string(), Value::Str(report.format.clone())),
        (
            "run_count".to_string(),
            Value::Int(report.runs.len() as i128),
        ),
        (
            "runs".to_string(),
            Value::Array(report.runs.iter().map(run_snapshot_to_value).collect()),
        ),
    ])
}

/// Convert an [`ExplainReport`] to a structured [`Value`].
pub fn explain_report_to_value(report: &ExplainReport) -> Value {
    let missed_val = match report.missed_proofs.parse::<i128>() {
        Ok(n) => Value::Int(n),
        Err(_) => Value::BigInt(report.missed_proofs.clone()),
    };
    let missed_warrant = report.missed_proof_warrant.clone();
    Value::Object(vec![
        ("run".to_string(), Value::Str(report.run.clone())),
        ("now".to_string(), Value::Str(report.now.clone())),
        (
            "recorded_stage".to_string(),
            Value::Str(report.recorded_stage.clone()),
        ),
        ("killed".to_string(), Value::Bool(report.killed)),
        (
            "warranted_stage".to_string(),
            Value::Str(report.warranted_stage.clone()),
        ),
        (
            "projected_stage".to_string(),
            Value::Str(report.projected_stage.clone()),
        ),
        (
            "projected_action".to_string(),
            Value::Str(report.projected_action.clone()),
        ),
        (
            "reasons".to_string(),
            Value::Array(
                report
                    .reasons
                    .iter()
                    .map(|r| Value::Str(r.clone()))
                    .collect(),
            ),
        ),
        ("missed_proofs".to_string(), missed_val),
        (
            "missed_proof_warrant".to_string(),
            Value::Str(missed_warrant),
        ),
        (
            "proof_interval_seconds".to_string(),
            report.proof_interval_seconds.clone(),
        ),
        (
            "missed_proof_limit".to_string(),
            Value::Int(report.missed_proof_limit as i128),
        ),
        (
            "spend_total".to_string(),
            Value::Int(report.spend_total as i128),
        ),
        (
            "soft_ceiling".to_string(),
            match report.soft_ceiling {
                Some(v) => Value::Int(v as i128),
                None => Value::Null,
            },
        ),
        (
            "hard_ceiling".to_string(),
            match report.hard_ceiling {
                Some(v) => Value::Int(v as i128),
                None => Value::Null,
            },
        ),
        ("clear_streak".to_string(), report.clear_streak.clone()),
        (
            "streak_ancestry".to_string(),
            Value::Bool(report.streak_ancestry),
        ),
        (
            "reference_instant".to_string(),
            Value::Str(report.reference_instant.clone()),
        ),
        ("stale".to_string(), Value::Bool(report.stale)),
        (
            "consultation_seat".to_string(),
            match &report.consultation_seat {
                Some(s) => Value::Str(s.clone()),
                None => Value::Null,
            },
        ),
        ("log_len".to_string(), Value::Int(report.log_len as i128)),
    ])
}

pub(crate) fn missed_proofs_warrant_stage(missed_text: &str, limit: i64) -> String {
    let missed = missed_text.parse::<i128>().unwrap_or(i128::MAX);
    STAGES[missed_warrant_index(missed, limit)].to_string()
}

pub(crate) fn record_to_value(record: &Record) -> Value {
    let mut pairs = vec![
        ("seq".to_string(), Value::Int(record.seq as i128)),
        ("kind".to_string(), Value::Str(record.kind.clone())),
        ("at".to_string(), Value::Str(record.at.clone())),
        ("stage".to_string(), Value::Str(record.stage.clone())),
        (
            "reasons".to_string(),
            Value::Array(
                record
                    .reasons
                    .iter()
                    .map(|r| Value::Str(r.clone()))
                    .collect(),
            ),
        ),
        (
            "model_name".to_string(),
            match &record.model_name {
                Some(s) => Value::Str(s.clone()),
                None => Value::Null,
            },
        ),
        (
            "model_confidence".to_string(),
            match record.model_confidence {
                Some(v) => Value::Float(v),
                None => Value::Null,
            },
        ),
        (
            "fallback_taken".to_string(),
            match &record.fallback_taken {
                Some(s) => Value::Str(s.clone()),
                None => Value::Null,
            },
        ),
        (
            "model_verdict".to_string(),
            match &record.model_verdict {
                Some(s) => Value::Str(s.clone()),
                None => Value::Null,
            },
        ),
        (
            "model_score".to_string(),
            match record.model_score {
                Some(v) => Value::Float(v),
                None => Value::Null,
            },
        ),
        (
            "model_ancestry".to_string(),
            match &record.model_ancestry {
                Some(s) => Value::Str(s.clone()),
                None => Value::Null,
            },
        ),
    ];
    Value::Object(std::mem::take(&mut pairs))
}

/// Serialize an arvin [`Value`] cleanly as canonical pretty JSON.
pub fn value_to_json(value: &Value) -> String {
    let mut out = String::new();
    dump_value(value, 0, &mut out);
    out
}

/// Validate raw `deadman-state/1` bytes and render the diagnostic JSON payload (WASM-safe).
pub fn validate_state_json(bytes: &[u8]) -> String {
    let val = match validate_state_bytes(bytes) {
        Ok(report) => validation_report_to_value(&report),
        Err(err) => error_report_value(&err),
    };
    value_to_json(&val)
}

/// Advance an in-memory `deadman-state/1` document deterministically at `now_text` and render
/// both updated canonical document JSON and consultation vignette metadata without touching disk (WASM-safe).
pub fn simulate_stage_json(
    bytes: &[u8],
    run_id: &str,
    now_text: &str,
    host_context: Option<&str>,
) -> String {
    let inner = (|| -> Result<Value> {
        let doc_bytes = if bytes.iter().all(|b| b.is_ascii_whitespace()) {
            write_document(&empty_document()).into_bytes()
        } else {
            bytes.to_vec()
        };
        let mut doc = parse_and_validate_bytes(&doc_bytes)?;
        let report = explain_state_bytes(&doc_bytes, run_id, now_text)?;
        let now = parse_instant(now_text).ok_or_else(|| {
            Error::InvalidRequest(format!(
                "the current instant holds unparseable text {}",
                py_repr_str(now_text)
            ))
        })?;
        let run = doc
            .runs
            .iter_mut()
            .find(|r| r.id == report.run)
            .ok_or_else(|| Error::NotFound(format!("unknown run {}", py_repr_str(&report.run))))?;

        let seat = report.consultation_seat.as_deref().map(|label| {
            if label == "fall" {
                Seat::Fall
            } else {
                Seat::Held
            }
        });
        let (warranted_idx, reason_strs) = warrant(run, &now)?;
        let missed = missed_proofs(run, &now)?;
        if let Some(ctx) = host_context {
            if ctx.chars().count() > HOST_CONTEXT_MAX {
                return Err(Error::InvalidRequest(format!(
                    "the host context stands past the bound of {HOST_CONTEXT_MAX} characters"
                )));
            }
        }
        let (vignette_text, payload_preview, preview_fields) = match seat {
            Some(ref s) => {
                let text = render_vignette(
                    run,
                    &now,
                    warranted_idx,
                    &reason_strs,
                    missed,
                    s,
                    host_context,
                );
                let payload = judge_payload(MODEL_NAME, &text);
                let preview = consultation_fields(Consultation::Silence, MODEL_NAME);
                (Some(text), Some(payload), Some(preview))
            }
            None => (None, None, None),
        };
        if !run.killed {
            match report.projected_action.as_str() {
                "streak-increment" => {
                    run.clear_streak = run.clear_streak.add_one();
                    run.streak_ancestry = false;
                }
                "stale-hold" => {
                    run.clear_streak = JsonInt::Small(0);
                    run.streak_ancestry = false;
                }
                "hold" => {
                    run.clear_streak = JsonInt::Small(0);
                    run.streak_ancestry = false;
                }
                "rise" | "step-down" => {
                    run.clear_streak = JsonInt::Small(0);
                    run.streak_ancestry = false;
                    run.stage = report.projected_stage.clone();
                    if run.stage == "kill" {
                        run.killed = true;
                    }
                    let next_seq = run.log.last().map(|r| r.seq + 1).unwrap_or(1);
                    run.log.push(Record {
                        seq: next_seq,
                        kind: "stage".to_string(),
                        at: report.now.clone(),
                        instant: now,
                        stage: run.stage.clone(),
                        reasons: reason_strs.iter().map(|s| (*s).to_string()).collect(),
                        model_name: None,
                        model_verdict: None,
                        model_confidence: None,
                        model_score: None,
                        fallback_taken: None,
                        model_ancestry: None,
                    });
                }
                _ => {}
            }
        }
        let log_values: Vec<Value> = run.log.iter().map(record_to_value).collect();
        let canonical = write_document(&doc);
        Ok(Value::Object(vec![
            ("ok".to_string(), Value::Bool(true)),
            ("explanation".to_string(), explain_report_to_value(&report)),
            (
                "vignette".to_string(),
                vignette_text.map(Value::Str).unwrap_or(Value::Null),
            ),
            (
                "judge_payload".to_string(),
                payload_preview.map(Value::Str).unwrap_or(Value::Null),
            ),
            (
                "silence_fallback_preview".to_string(),
                match preview_fields {
                    Some(f) => Value::Object(vec![
                        (
                            "model_name".to_string(),
                            f.model_name.map(Value::Str).unwrap_or(Value::Null),
                        ),
                        (
                            "model_verdict".to_string(),
                            f.model_verdict.map(Value::Str).unwrap_or(Value::Null),
                        ),
                        (
                            "model_confidence".to_string(),
                            f.model_confidence.map(Value::Float).unwrap_or(Value::Null),
                        ),
                        (
                            "model_score".to_string(),
                            f.model_score.map(Value::Float).unwrap_or(Value::Null),
                        ),
                        (
                            "fallback_taken".to_string(),
                            f.fallback_taken.map(Value::Str).unwrap_or(Value::Null),
                        ),
                    ]),
                    None => Value::Null,
                },
            ),
            ("log".to_string(), Value::Array(log_values)),
            ("canonical_state".to_string(), Value::Str(canonical)),
        ]))
    })();
    let out = match inner {
        Ok(val) => val,
        Err(err) => Value::Object(vec![
            ("ok".to_string(), Value::Bool(false)),
            (
                "error_kind".to_string(),
                Value::Str(error_kind(&err).to_string()),
            ),
            ("error".to_string(), Value::Str(err.message().to_string())),
        ]),
    };
    value_to_json(&out)
}

/// Explain a named run at `now_text` from raw `deadman-state/1` bytes and render JSON (WASM-safe).
pub fn explain_state_json(bytes: &[u8], run_id: &str, now_text: &str) -> String {
    let val = match explain_state_bytes(bytes, run_id, now_text) {
        Ok(report) => Value::Object(vec![
            ("ok".to_string(), Value::Bool(true)),
            ("explanation".to_string(), explain_report_to_value(&report)),
        ]),
        Err(err) => Value::Object(vec![
            ("ok".to_string(), Value::Bool(false)),
            (
                "error_kind".to_string(),
                Value::Str(error_kind(&err).to_string()),
            ),
            ("error".to_string(), Value::Str(err.message().to_string())),
        ]),
    };
    value_to_json(&val)
}

pub(crate) fn error_kind(err: &Error) -> &'static str {
    match err {
        Error::InvalidName(_) => "invalid_name",
        Error::InvalidRequest(_) => "invalid_request",
        Error::NotFound(_) => "not_found",
        Error::Refusal(_) => "refusal",
        Error::Corrupt(_) => "corrupt",
        Error::Failure(_) => "failure",
    }
}

pub(crate) fn error_report_value(err: &Error) -> Value {
    Value::Object(vec![
        ("valid".to_string(), Value::Bool(false)),
        (
            "error_kind".to_string(),
            Value::Str(error_kind(err).to_string()),
        ),
        ("error".to_string(), Value::Str(err.message().to_string())),
    ])
}

#[cfg(not(target_arch = "wasm32"))]
const MAX_STATE_BYTES: u64 = 64 * 1024 * 1024;

/// Read a standing regular state file without following symlinks and without creating `.lock` or directories.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_regular_checked(path: &std::path::Path) -> Result<Vec<u8>> {
    use std::io::Read;

    let sym = std::fs::symlink_metadata(path).map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            Error::NotFound(format!(
                "the state file {} does not exist",
                py_repr_str(&path.to_string_lossy())
            ))
        } else {
            Error::Failure(format!(
                "the state file {} cannot be inspected, {err}",
                py_repr_str(&path.to_string_lossy())
            ))
        }
    })?;
    if sym.file_type().is_symlink() {
        return Err(Error::Refusal(format!(
            "the state path {} is a symbolic link, which read-only inspection refuses",
            py_repr_str(&path.to_string_lossy())
        )));
    }
    if !sym.is_file() {
        return Err(Error::Refusal(format!(
            "the state path {} is not a regular file",
            py_repr_str(&path.to_string_lossy())
        )));
    }
    let file = std::fs::File::open(path).map_err(|err| {
        Error::Failure(format!(
            "the state file {} cannot be opened, {err}",
            py_repr_str(&path.to_string_lossy())
        ))
    })?;
    let meta = file.metadata().map_err(|err| {
        Error::Failure(format!(
            "the state file {} cannot be inspected, {err}",
            py_repr_str(&path.to_string_lossy())
        ))
    })?;
    if !meta.is_file() {
        return Err(Error::Refusal(format!(
            "the state path {} is not a regular file",
            py_repr_str(&path.to_string_lossy())
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if sym.dev() != meta.dev() || sym.ino() != meta.ino() {
            return Err(Error::Refusal(format!(
                "the state path {} changed while opening",
                py_repr_str(&path.to_string_lossy())
            )));
        }
    }
    if meta.len() > MAX_STATE_BYTES {
        return Err(Error::Corrupt(
            "the state file exceeds the 64 MiB inspection size bound".to_string(),
        ));
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.take(MAX_STATE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|err| Error::Failure(format!("the state file cannot be read, {err}")))?;
    if bytes.len() as u64 > MAX_STATE_BYTES {
        return Err(Error::Corrupt(
            "the state file exceeds the 64 MiB inspection size bound".to_string(),
        ));
    }
    Ok(bytes)
}

/// Read-only validation of a state file on disk without creating `.lock` or mutating anything.
#[cfg(not(target_arch = "wasm32"))]
pub fn validate_state_file(path: &std::path::Path) -> Result<ValidationReport> {
    let bytes = read_regular_checked(path)?;
    validate_state_bytes(&bytes)
}

/// Read-only run listing from a standing state file without creating `.lock`.
#[cfg(not(target_arch = "wasm32"))]
pub fn runs_from_file(path: &std::path::Path) -> Result<Vec<RunSnapshot>> {
    Ok(validate_state_file(path)?.runs)
}

/// Read-only log listing from a standing state file without creating `.lock`.
#[cfg(not(target_arch = "wasm32"))]
pub fn log_from_file(path: &std::path::Path, run_id: &str) -> Result<Vec<Record>> {
    let bytes = read_regular_checked(path)?;
    log_from_bytes(&bytes, run_id)
}

/// Read-only deterministic stage explanation of a standing state file without creating `.lock`.
#[cfg(not(target_arch = "wasm32"))]
pub fn explain_state_file(
    path: &std::path::Path,
    run_id: &str,
    now_text: &str,
) -> Result<ExplainReport> {
    let bytes = read_regular_checked(path)?;
    explain_state_bytes(&bytes, run_id, now_text)
}
