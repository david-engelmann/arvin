//! Read-only line-delimited JSON-RPC 2.0 MCP server and client config generator.

use std::collections::BTreeSet;
use std::io::{BufRead, Write};
use std::path::Path;

use crate::inspect::{
    error_kind, explain_report_to_value, explain_state_file, log_from_file, record_to_value,
    run_snapshot_to_value, runs_from_file, validate_state_file, validation_report_to_value,
    value_to_json,
};
use crate::providers::detect_provider;
use crate::reader::{parse_document, ParseFailure};
use crate::value::{Error, Result, Value};
use crate::writer::dump_value;

const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;
const PROTOCOL_VERSION: &str = "2024-11-05";

enum BoundedLine {
    Eof,
    Line(String),
    TooLarge,
    InvalidUtf8,
}

fn read_bounded_line<R: BufRead>(reader: &mut R, max_bytes: usize) -> std::io::Result<BoundedLine> {
    let mut raw = Vec::new();
    let mut oversized = false;
    loop {
        let buf = reader.fill_buf()?;
        if buf.is_empty() {
            if raw.is_empty() && !oversized {
                return Ok(BoundedLine::Eof);
            }
            break;
        }
        if let Some(pos) = buf.iter().position(|&b| b == b'\n') {
            if !oversized {
                if raw.len() + pos + 1 > max_bytes {
                    oversized = true;
                } else {
                    raw.extend_from_slice(&buf[..=pos]);
                }
            }
            reader.consume(pos + 1);
            break;
        }
        if !oversized {
            if raw.len() + buf.len() > max_bytes {
                oversized = true;
            } else {
                raw.extend_from_slice(buf);
            }
        }
        let len = buf.len();
        reader.consume(len);
    }
    if oversized {
        return Ok(BoundedLine::TooLarge);
    }
    match String::from_utf8(raw) {
        Ok(line) => Ok(BoundedLine::Line(line)),
        Err(_) => Ok(BoundedLine::InvalidUtf8),
    }
}

/// Render a Value as a compact single-line JSON string (suitable for JSON-RPC NDJSON frames).
fn to_compact_json(value: &Value) -> String {
    fn write_compact(value: &Value, out: &mut String) {
        match value {
            Value::Null
            | Value::Bool(_)
            | Value::Int(_)
            | Value::BigInt(_)
            | Value::Float(_)
            | Value::Str(_) => dump_value(value, 0, out),
            Value::Array(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_compact(item, out);
                }
                out.push(']');
            }
            Value::Object(pairs) => {
                out.push('{');
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    dump_value(&Value::Str(k.clone()), 0, out);
                    out.push(':');
                    write_compact(v, out);
                }
                out.push('}');
            }
        }
    }
    let mut out = String::new();
    write_compact(value, &mut out);
    out
}

fn rpc_result(id: Value, result: Value) -> Value {
    Value::Object(vec![
        ("jsonrpc".to_string(), Value::Str("2.0".to_string())),
        ("id".to_string(), id),
        ("result".to_string(), result),
    ])
}

fn rpc_error(id: Value, code: i64, message: &str) -> Value {
    Value::Object(vec![
        ("jsonrpc".to_string(), Value::Str("2.0".to_string())),
        ("id".to_string(), id),
        (
            "error".to_string(),
            Value::Object(vec![
                ("code".to_string(), Value::Int(code as i128)),
                ("message".to_string(), Value::Str(message.to_string())),
            ]),
        ),
    ])
}

fn valid_id(v: &Value) -> bool {
    matches!(
        v,
        Value::Null
            | Value::Bool(_)
            | Value::Int(_)
            | Value::BigInt(_)
            | Value::Float(_)
            | Value::Str(_)
    )
}

fn field<'a>(pairs: &'a [(String, Value)], name: &str) -> Option<&'a Value> {
    pairs.iter().find(|(k, _)| k == name).map(|(_, v)| v)
}

fn reject_unknown_keys(
    pairs: &[(String, Value)],
    allowed: &[&str],
) -> std::result::Result<(), String> {
    let allow: BTreeSet<&str> = allowed.iter().copied().collect();
    for (k, _) in pairs {
        if !allow.contains(k.as_str()) {
            return Err(format!("unknown argument {k}"));
        }
    }
    Ok(())
}

fn required_string<'a>(
    pairs: &'a [(String, Value)],
    key: &str,
) -> std::result::Result<&'a str, String> {
    match field(pairs, key) {
        Some(Value::Str(s)) => Ok(s.as_str()),
        Some(_) => Err(format!("argument {key} must be a string")),
        None => Err(format!("missing required argument {key}")),
    }
}

fn tool_schema(properties: Vec<(&str, &str, &str)>, required: &[&str]) -> Value {
    let props: Vec<(String, Value)> = properties
        .into_iter()
        .map(|(name, ty, desc)| {
            (
                name.to_string(),
                Value::Object(vec![
                    ("type".to_string(), Value::Str(ty.to_string())),
                    ("description".to_string(), Value::Str(desc.to_string())),
                ]),
            )
        })
        .collect();
    Value::Object(vec![
        ("type".to_string(), Value::Str("object".to_string())),
        ("additionalProperties".to_string(), Value::Bool(false)),
        ("properties".to_string(), Value::Object(props)),
        (
            "required".to_string(),
            Value::Array(
                required
                    .iter()
                    .map(|r| Value::Str((*r).to_string()))
                    .collect(),
            ),
        ),
    ])
}

fn tool_annotations() -> Value {
    Value::Object(vec![
        ("readOnlyHint".to_string(), Value::Bool(true)),
        ("destructiveHint".to_string(), Value::Bool(false)),
        ("idempotentHint".to_string(), Value::Bool(true)),
        ("openWorldHint".to_string(), Value::Bool(false)),
    ])
}

fn tools_list_result() -> Value {
    let tools = vec![
        Value::Object(vec![
            ("name".to_string(), Value::Str("arvin_validate".to_string())),
            (
                "description".to_string(),
                Value::Str(
                    "Read-only strict parser and DM-8 validator for a deadman-state/1 state file without creating lock files."
                        .to_string(),
                ),
            ),
            (
                "inputSchema".to_string(),
                tool_schema(
                    vec![("state", "string", "Path to a standing deadman-state/1 state file")],
                    &["state"],
                ),
            ),
            ("annotations".to_string(), tool_annotations()),
        ]),
        Value::Object(vec![
            ("name".to_string(), Value::Str("arvin_runs".to_string())),
            (
                "description".to_string(),
                Value::Str(
                    "List registered runs and their stage, spend, and clear-streak summaries without mutating disk state."
                        .to_string(),
                ),
            ),
            (
                "inputSchema".to_string(),
                tool_schema(
                    vec![("state", "string", "Path to a standing deadman-state/1 state file")],
                    &["state"],
                ),
            ),
            ("annotations".to_string(), tool_annotations()),
        ]),
        Value::Object(vec![
            ("name".to_string(), Value::Str("arvin_explain".to_string())),
            (
                "description".to_string(),
                Value::Str(
                    "Compute a deterministic dry-run stage explanation, missed proof warrant, hysteresis streak, and open consultation seat for a run."
                        .to_string(),
                ),
            ),
            (
                "inputSchema".to_string(),
                tool_schema(
                    vec![
                        ("state", "string", "Path to a standing deadman-state/1 state file"),
                        ("run", "string", "Registered run identifier"),
                        ("now", "string", "ISO-8601 timestamp with numeric timezone offset"),
                    ],
                    &["state", "run", "now"],
                ),
            ),
            ("annotations".to_string(), tool_annotations()),
        ]),
        Value::Object(vec![
            ("name".to_string(), Value::Str("arvin_log".to_string())),
            (
                "description".to_string(),
                Value::Str(
                    "Read the recorded decision log of one run without mutating state or creating lock files."
                        .to_string(),
                ),
            ),
            (
                "inputSchema".to_string(),
                tool_schema(
                    vec![
                        ("state", "string", "Path to a standing deadman-state/1 state file"),
                        ("run", "string", "Registered run identifier"),
                    ],
                    &["state", "run"],
                ),
            ),
            ("annotations".to_string(), tool_annotations()),
        ]),
        Value::Object(vec![
            (
                "name".to_string(),
                Value::Str("arvin_provider_detect".to_string()),
            ),
            (
                "description".to_string(),
                Value::Str(
                    "Resolve the System One provider family (typesafe, google, openai, perplexity, cloudflare) for a judge model identifier."
                        .to_string(),
                ),
            ),
            (
                "inputSchema".to_string(),
                tool_schema(
                    vec![("model", "string", "System One judge model identifier")],
                    &["model"],
                ),
            ),
            ("annotations".to_string(), tool_annotations()),
        ]),
    ];
    Value::Object(vec![("tools".to_string(), Value::Array(tools))])
}

fn tool_ok(structured: Value) -> Value {
    let text = value_to_json(&structured);
    Value::Object(vec![
        (
            "content".to_string(),
            Value::Array(vec![Value::Object(vec![
                ("type".to_string(), Value::Str("text".to_string())),
                ("text".to_string(), Value::Str(text)),
            ])]),
        ),
        ("structuredContent".to_string(), structured),
        ("isError".to_string(), Value::Bool(false)),
    ])
}

fn tool_err(err: &Error) -> Value {
    let payload = Value::Object(vec![
        ("ok".to_string(), Value::Bool(false)),
        (
            "error_kind".to_string(),
            Value::Str(error_kind(err).to_string()),
        ),
        ("error".to_string(), Value::Str(err.message().to_string())),
    ]);
    let text = value_to_json(&payload);
    Value::Object(vec![
        (
            "content".to_string(),
            Value::Array(vec![Value::Object(vec![
                ("type".to_string(), Value::Str("text".to_string())),
                ("text".to_string(), Value::Str(text)),
            ])]),
        ),
        ("structuredContent".to_string(), payload),
        ("isError".to_string(), Value::Bool(true)),
    ])
}

fn handle_tool_call(id: Value, params: &[(String, Value)]) -> Value {
    if let Err(msg) = reject_unknown_keys(params, &["name", "arguments"]) {
        return rpc_error(id, -32602, &msg);
    }
    let name = match required_string(params, "name") {
        Ok(name) => name,
        Err(msg) => return rpc_error(id, -32602, &msg),
    };
    let args: &[(String, Value)] = match field(params, "arguments") {
        None => &[],
        Some(Value::Object(pairs)) => pairs.as_slice(),
        Some(_) => return rpc_error(id, -32602, "arguments must be an object"),
    };
    match name {
        "arvin_validate" => {
            if let Err(msg) = reject_unknown_keys(args, &["state"]) {
                return rpc_error(id, -32602, &msg);
            }
            let state = match required_string(args, "state") {
                Ok(s) => s,
                Err(msg) => return rpc_error(id, -32602, &msg),
            };
            match validate_state_file(Path::new(state)) {
                Ok(report) => rpc_result(id, tool_ok(validation_report_to_value(&report))),
                Err(err) => rpc_result(id, tool_err(&err)),
            }
        }
        "arvin_runs" => {
            if let Err(msg) = reject_unknown_keys(args, &["state"]) {
                return rpc_error(id, -32602, &msg);
            }
            let state = match required_string(args, "state") {
                Ok(s) => s,
                Err(msg) => return rpc_error(id, -32602, &msg),
            };
            match runs_from_file(Path::new(state)) {
                Ok(runs) => {
                    let count = runs.len() as i128;
                    let payload = Value::Object(vec![
                        ("ok".to_string(), Value::Bool(true)),
                        ("run_count".to_string(), Value::Int(count)),
                        (
                            "runs".to_string(),
                            Value::Array(runs.iter().map(run_snapshot_to_value).collect()),
                        ),
                    ]);
                    rpc_result(id, tool_ok(payload))
                }
                Err(err) => rpc_result(id, tool_err(&err)),
            }
        }
        "arvin_explain" => {
            if let Err(msg) = reject_unknown_keys(args, &["state", "run", "now"]) {
                return rpc_error(id, -32602, &msg);
            }
            let state = match required_string(args, "state") {
                Ok(s) => s,
                Err(msg) => return rpc_error(id, -32602, &msg),
            };
            let run = match required_string(args, "run") {
                Ok(s) => s,
                Err(msg) => return rpc_error(id, -32602, &msg),
            };
            let now = match required_string(args, "now") {
                Ok(s) => s,
                Err(msg) => return rpc_error(id, -32602, &msg),
            };
            match explain_state_file(Path::new(state), run, now) {
                Ok(report) => rpc_result(
                    id,
                    tool_ok(Value::Object(vec![
                        ("ok".to_string(), Value::Bool(true)),
                        ("explanation".to_string(), explain_report_to_value(&report)),
                    ])),
                ),
                Err(err) => rpc_result(id, tool_err(&err)),
            }
        }
        "arvin_log" => {
            if let Err(msg) = reject_unknown_keys(args, &["state", "run"]) {
                return rpc_error(id, -32602, &msg);
            }
            let state = match required_string(args, "state") {
                Ok(s) => s,
                Err(msg) => return rpc_error(id, -32602, &msg),
            };
            let run = match required_string(args, "run") {
                Ok(s) => s,
                Err(msg) => return rpc_error(id, -32602, &msg),
            };
            match log_from_file(Path::new(state), run) {
                Ok(records) => {
                    let count = records.len() as i128;
                    let payload = Value::Object(vec![
                        ("ok".to_string(), Value::Bool(true)),
                        ("run".to_string(), Value::Str(run.to_string())),
                        ("record_count".to_string(), Value::Int(count)),
                        (
                            "records".to_string(),
                            Value::Array(records.iter().map(record_to_value).collect()),
                        ),
                    ]);
                    rpc_result(id, tool_ok(payload))
                }
                Err(err) => rpc_result(id, tool_err(&err)),
            }
        }
        "arvin_provider_detect" => {
            if let Err(msg) = reject_unknown_keys(args, &["model"]) {
                return rpc_error(id, -32602, &msg);
            }
            let model = match required_string(args, "model") {
                Ok(s) => s,
                Err(msg) => return rpc_error(id, -32602, &msg),
            };
            let provider = detect_provider(model);
            let payload = Value::Object(vec![
                ("ok".to_string(), Value::Bool(true)),
                ("model".to_string(), Value::Str(model.to_string())),
                (
                    "provider".to_string(),
                    Value::Str(provider.as_str().to_string()),
                ),
            ]);
            rpc_result(id, tool_ok(payload))
        }
        _ => rpc_error(id, -32602, &format!("unknown tool {name}")),
    }
}

/// Process a single JSON-RPC 2.0 request line, returning `None` for notifications.
pub fn handle_rpc_line(line: &str) -> Option<String> {
    let parsed = match parse_document(line.as_bytes()) {
        Ok(value) => value,
        Err(ParseFailure::DuplicateKey(key)) => {
            return Some(to_compact_json(&rpc_error(
                Value::Null,
                -32700,
                &format!("duplicate JSON key {key}"),
            )));
        }
        Err(ParseFailure::Syntax(detail)) => {
            return Some(to_compact_json(&rpc_error(
                Value::Null,
                -32700,
                &format!("invalid JSON, {detail}"),
            )));
        }
    };
    let Value::Object(pairs) = parsed else {
        return Some(to_compact_json(&rpc_error(
            Value::Null,
            -32600,
            "request must be a JSON object",
        )));
    };
    let id = match field(&pairs, "id") {
        Some(v) if valid_id(v) => Some(v.clone()),
        Some(_) => {
            return Some(to_compact_json(&rpc_error(
                Value::Null,
                -32600,
                "invalid request id",
            )));
        }
        None => None,
    };
    let version_ok = matches!(field(&pairs, "jsonrpc"), Some(Value::Str(s)) if s == "2.0");
    let method = match field(&pairs, "method") {
        Some(Value::Str(m)) => m.as_str(),
        _ => {
            return id.map(|req_id| {
                to_compact_json(&rpc_error(req_id, -32600, "missing string method"))
            });
        }
    };
    if !version_ok {
        return id
            .map(|req_id| to_compact_json(&rpc_error(req_id, -32600, "jsonrpc must equal 2.0")));
    }
    let req_id = id?;
    let response = match method {
        "initialize" => {
            let client_ver = match field(&pairs, "params") {
                Some(Value::Object(p)) => match field(p, "protocolVersion") {
                    Some(Value::Str(v)) if !v.is_empty() => v.as_str(),
                    _ => PROTOCOL_VERSION,
                },
                _ => PROTOCOL_VERSION,
            };
            rpc_result(
                req_id,
                Value::Object(vec![
                    (
                        "protocolVersion".to_string(),
                        Value::Str(client_ver.to_string()),
                    ),
                    (
                        "capabilities".to_string(),
                        Value::Object(vec![(
                            "tools".to_string(),
                            Value::Object(vec![("listChanged".to_string(), Value::Bool(false))]),
                        )]),
                    ),
                    (
                        "serverInfo".to_string(),
                        Value::Object(vec![
                            ("name".to_string(), Value::Str("arvin".to_string())),
                            (
                                "version".to_string(),
                                Value::Str(env!("CARGO_PKG_VERSION").to_string()),
                            ),
                        ]),
                    ),
                ]),
            )
        }
        "ping" => rpc_result(req_id, Value::Object(vec![])),
        "tools/list" => rpc_result(req_id, tools_list_result()),
        "tools/call" => match field(&pairs, "params") {
            Some(Value::Object(p)) => handle_tool_call(req_id, p),
            _ => rpc_error(req_id, -32602, "params must be an object"),
        },
        other => rpc_error(req_id, -32601, &format!("method not found: {other}")),
    };
    Some(to_compact_json(&response))
}

/// Serve the read-only stdio JSON-RPC 2.0 MCP loop until EOF.
pub fn serve_stdio<R: BufRead, W: Write>(reader: &mut R, writer: &mut W) -> Result<()> {
    loop {
        let resp = match read_bounded_line(reader, MAX_MCP_LINE_BYTES)
            .map_err(|err| Error::Failure(format!("failed to read MCP stdin, {err}")))?
        {
            BoundedLine::Eof => break,
            BoundedLine::TooLarge => Some(to_compact_json(&rpc_error(
                Value::Null,
                -32700,
                "request line exceeds 1 MiB bound",
            ))),
            BoundedLine::InvalidUtf8 => Some(to_compact_json(&rpc_error(
                Value::Null,
                -32700,
                "request line is not valid UTF-8",
            ))),
            BoundedLine::Line(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                handle_rpc_line(trimmed)
            }
        };
        if let Some(json) = resp {
            writeln!(writer, "{json}")
                .and_then(|_| writer.flush())
                .map_err(|err| Error::Failure(format!("failed to write MCP stdout, {err}")))?;
        }
    }
    Ok(())
}

/// Emit canonical client MCP configuration JSON for `claude-code`, `codex`, or `cursor`.
pub fn mcp_config_json(client: &str) -> Result<String> {
    if !matches!(client, "claude-code" | "codex" | "cursor") {
        return Err(Error::InvalidRequest(format!(
            "unknown MCP client {client}, choose from claude-code, codex, cursor"
        )));
    }
    let val = Value::Object(vec![(
        "mcpServers".to_string(),
        Value::Object(vec![(
            "arvin".to_string(),
            Value::Object(vec![
                ("command".to_string(), Value::Str("arvin".to_string())),
                (
                    "args".to_string(),
                    Value::Array(vec![Value::Str("mcp".to_string())]),
                ),
            ]),
        )]),
    )]);
    Ok(value_to_json(&val))
}
