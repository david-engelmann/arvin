//! Launch-readiness and supply-chain verification pins for obligations DM-30 through DM-33.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel))
        .unwrap_or_else(|e| panic!("failed to read {rel}: {e}"))
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("arvin-v040-{tag}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn find_python() -> &'static str {
    for candidate in ["python3", "python"] {
        if Command::new(candidate)
            .args(["-c", "import sys"])
            .status()
            .is_ok_and(|s| s.success())
        {
            return candidate;
        }
    }
    panic!("python3 or python interpreter not found on PATH");
}

fn json_string_literal(raw: &str) -> String {
    arvin::inspect::value_to_json(&arvin::Value::Str(raw.to_string()))
}

#[test]
fn dm30_supply_chain_and_workflows_are_pinned_and_complete() {
    let deny = read("deny.toml");
    assert!(deny.contains("yanked = \"deny\""));
    assert!(deny.contains("wildcards = \"deny\""));
    assert!(deny.contains("unknown-registry = \"deny\""));
    assert!(deny.contains("unknown-git = \"deny\""));
    assert!(deny.contains("[licenses]") && deny.contains("allow = ["));

    let req_lock = read("requirements.lock");
    assert!(req_lock.contains("maturin=="), "{req_lock}");
    assert!(req_lock.contains("pytest=="), "{req_lock}");

    let ignore = read(".codexignore");
    assert!(ignore.contains("target/"));
    assert!(ignore.contains(".venv/"));
    assert!(ignore.contains("playground/web/pkg/"));

    let dependabot = read(".github/dependabot.yml");
    assert!(dependabot.contains("package-ecosystem: cargo"));
    assert!(dependabot.contains("package-ecosystem: github-actions"));

    let ci = read(".github/workflows/ci.yml");
    assert!(ci.contains("cargo-deny-action@bb119f768ea239e765aeaef5769558d4f21213aa"));
    assert!(ci.contains("ai-plugin-scanner-action@73376037d699497132dc1587f82e8abcbd426369"));
    assert!(ci.contains("min_score: \"100\""));
    assert!(ci.contains("--target wasm32-unknown-unknown"));
    assert!(ci.contains("cargo test -p arvin-playground"));

    let docs = read(".github/workflows/docs.yml");
    assert!(docs.contains("wasm-pack build playground --target web"));
    assert!(docs.contains("410101009739b9d01c7d5affaaad6e9c9a24b4cba6791a4805db8e89b9bf7af2"));

    let portability = read(".github/workflows/portability.yml");
    assert!(portability.contains("permissions:\n  contents: read"));
    assert!(portability.contains("persist-credentials: false"));

    let release = read(".github/workflows/release.yml");
    assert!(release
        .contains("actions/attest-build-provenance@4d101475d8b20a2381f78447822ac1eab6504dd8"));

    for rel in [
        ".github/workflows/ci.yml",
        ".github/workflows/portability.yml",
        ".github/workflows/docs.yml",
        ".github/workflows/release.yml",
    ] {
        let wf = read(rel);
        for line in wf.lines() {
            if let Some((_, after)) = line.split_once("uses:") {
                let uses_ref = after.split_whitespace().next().unwrap_or("");
                if uses_ref.starts_with("./") {
                    continue;
                }
                let Some((_, pin)) = uses_ref.split_once('@') else {
                    panic!("{rel} has unpinned action {uses_ref}");
                };
                assert_eq!(
                    pin.len(),
                    40,
                    "{rel} uses non-40-hex SHA pin for {uses_ref}"
                );
                assert!(
                    pin.bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                    "{rel} pin is not lowercase hex: {pin}"
                );
            }
        }
    }
}

#[test]
fn dm30_installers_homebrew_and_bench_are_valid() {
    // Mechanical consequence of v0.4.1 patch release parity.
    let sh = read("install.sh");
    assert!(sh.contains("VERSION=\"v0.4.1\""));
    assert!(!sh.contains("prebuilt macOS archives target aarch64-apple-darwin"));
    assert!(sh.contains("mv -f"));
    assert!(sh.contains("*[!0-9a-f]*"));

    let ps1 = read("install.ps1");
    assert!(ps1.contains("[string]$Version = \"v0.4.1\""));
    assert!(ps1.contains("SHA256SUMS.txt"));
    assert!(ps1.contains("Get-FileHash -LiteralPath $archivePath -Algorithm SHA256"));
    assert!(ps1.contains("arvin.exe"));

    let rb = read("packaging/homebrew/arvin.rb");
    assert!(rb.contains("class Arvin < Formula"));
    assert!(rb.contains("version \"0.4.1\""));
    assert!(rb.contains("aarch64-apple-darwin.tar.gz"));
    assert!(rb.contains("x86_64-apple-darwin.tar.gz"));
    assert!(rb.contains("aarch64-unknown-linux-gnu.tar.gz"));
    assert!(rb.contains("x86_64-unknown-linux-gnu.tar.gz"));

    let bench_src = read("examples/bench.rs");
    assert!(!bench_src.contains("API_KEY"));
    assert!(!bench_src.contains("SECRET"));
    let bench = Command::new("cargo")
        .args(["run", "--quiet", "--example", "bench"])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert!(
        bench.status.success(),
        "bench failed: {}",
        String::from_utf8_lossy(&bench.stderr)
    );
    let out = String::from_utf8_lossy(&bench.stdout);
    assert!(out.contains("validate_state_bytes (1 run)"));
    assert!(out.contains("simulate_stage_json + vignette"));
    assert!(out.contains("detect_provider + openai codec"));
}

#[test]
fn dm31_validate_and_explain_cli_are_readonly_and_strict() {
    let dir = temp_dir("validate-explain");
    let state = dir.join("runs.json");
    let missing = dir.join("missing.json");
    let missing_lock = dir.join("missing.json.lock");

    // Top-level validate and explain on missing path must fail at exit 1 and create no .lock file.
    let miss_val = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["validate", missing.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(miss_val.status.code(), Some(1));
    assert!(!missing_lock.exists(), "validate created a companion .lock");
    let miss_exp = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["explain", missing.to_str().unwrap(), "agent-01"])
        .output()
        .unwrap();
    assert_eq!(miss_exp.status.code(), Some(1));
    assert!(!missing_lock.exists(), "explain created a companion .lock");

    // Register a run via normal Switch CLI, then inspect read-only.
    let reg = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args([
            "--state",
            state.to_str().unwrap(),
            "register",
            "agent-01",
            "--proof-interval",
            "60",
            "--missed-limit",
            "5",
            "--soft-ceiling",
            "500",
            "--hard-ceiling",
            "900",
        ])
        .output()
        .unwrap();
    assert_eq!(reg.status.code(), Some(0));

    // Top-level and --state forms of validate both work.
    for args in [
        vec!["validate", state.to_str().unwrap()],
        vec!["--state", state.to_str().unwrap(), "validate"],
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_arvin"))
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "args={args:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(stdout.contains("\"valid\": true"), "{stdout}");
        assert!(stdout.contains("\"run_count\": 1"), "{stdout}");
        assert!(stdout.contains("\"agent-01\""), "{stdout}");
    }

    // Explain with future timestamp verifies escalation prediction without mutating state.
    let before = std::fs::read(&state).unwrap();
    let explain = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args([
            "explain",
            state.to_str().unwrap(),
            "agent-01",
            "2099-01-01T00:00:00+00:00",
        ])
        .output()
        .unwrap();
    assert_eq!(
        explain.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&explain.stderr)
    );
    let exp_out = String::from_utf8_lossy(&explain.stdout);
    assert!(
        exp_out.contains("\"recorded_stage\": \"none\""),
        "{exp_out}"
    );
    assert!(
        exp_out.contains("\"warranted_stage\": \"kill\""),
        "{exp_out}"
    );
    assert!(
        exp_out.contains("\"projected_stage\": \"kill\""),
        "{exp_out}"
    );
    assert_eq!(
        std::fs::read(&state).unwrap(),
        before,
        "explain must not mutate state"
    );

    // --state flag form of explain works with optional positional instant and no --now flag.
    let flag_explain = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args([
            "--state",
            state.to_str().unwrap(),
            "explain",
            "agent-01",
            "2099-01-01T00:00:00+00:00",
        ])
        .output()
        .unwrap();
    assert_eq!(flag_explain.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&flag_explain.stdout).contains("\"projected_stage\": \"kill\""));
    let now_flag_refused = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args([
            "explain",
            "--now",
            "2099-01-01T00:00:00+00:00",
            state.to_str().unwrap(),
            "agent-01",
        ])
        .output()
        .unwrap();
    assert_eq!(now_flag_refused.status.code(), Some(2));

    // Corrupt duplicate-key document must fail validation and explain at exit 1.
    let dup = dir.join("dup.json");
    std::fs::write(
        &dup,
        r#"{"format":"deadman-state/1","format":"deadman-state/1","runs":[]}"#,
    )
    .unwrap();
    let dup_out = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["validate", dup.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(dup_out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&dup_out.stderr).contains("twice"));
    let dup_exp = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["explain", dup.to_str().unwrap(), "agent-01"])
        .output()
        .unwrap();
    assert_eq!(dup_exp.status.code(), Some(1));

    // Symlink state paths must be refused for read-only inspection.
    #[cfg(unix)]
    {
        let link = dir.join("sym.json");
        std::os::unix::fs::symlink(&state, &link).unwrap();
        let sym_out = Command::new(env!("CARGO_BIN_EXE_arvin"))
            .args(["validate", link.to_str().unwrap()])
            .output()
            .unwrap();
        assert_eq!(sym_out.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&sym_out.stderr).contains("symbolic link"));
        let sym_exp = Command::new(env!("CARGO_BIN_EXE_arvin"))
            .args(["explain", link.to_str().unwrap(), "agent-01"])
            .output()
            .unwrap();
        assert_eq!(sym_exp.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&sym_exp.stderr).contains("symbolic link"));
    }

    // simulate_stage_json produces valid deadman-state/1 across rise and step-down, and enforces HOST_CONTEXT_MAX.
    for ts in ["2031-05-04T12:02:30+00:00", "2099-01-01T00:00:00+00:00"] {
        let sim_raw = arvin::inspect::simulate_stage_json(&before, "agent-01", ts, Some("ok ctx"));
        let mut child = Command::new(find_python())
            .args([
                "-c",
                "import json, sys; sys.stdout.write(json.load(sys.stdin)['canonical_state'])",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(sim_raw.as_bytes())
            .unwrap();
        let canon = child.wait_with_output().unwrap();
        assert!(canon.status.success());
        arvin::validate_state_bytes(&canon.stdout).expect("simulated canonical_state valid");
    }
    let long_ctx = "a".repeat(arvin::HOST_CONTEXT_MAX + 1);
    let over_ctx = arvin::inspect::simulate_stage_json(
        &before,
        "agent-01",
        "2031-05-04T12:02:30+00:00",
        Some(&long_ctx),
    );
    assert!(over_ctx.contains("\"ok\": false") && over_ctx.contains("2000"));

    // Usage error paths exit 2.
    let bad = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["validate"])
        .output()
        .unwrap();
    assert_eq!(bad.status.code(), Some(2));
}

#[test]
fn dm31_mcp_server_and_config_enforce_readonly_and_strict_json() {
    let dir = temp_dir("mcp");
    let state = dir.join("runs.json");
    let missing = dir.join("absent.json");
    let missing_lock = dir.join("absent.json.lock");

    assert!(Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["--state", state.to_str().unwrap(), "register", "mcp-run"])
        .status()
        .unwrap()
        .success());

    for client in ["claude-code", "codex", "cursor"] {
        let out = Command::new(env!("CARGO_BIN_EXE_arvin"))
            .args(["mcp-config", client])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0));
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("\"mcpServers\""), "{text}");
        assert!(text.contains("\"command\": \"arvin\""), "{text}");
    }
    let bad_client = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["mcp-config", "unknown-client"])
        .output()
        .unwrap();
    assert_eq!(bad_client.status.code(), Some(2));

    let state_json = json_string_literal(state.to_str().unwrap());
    let missing_json = json_string_literal(missing.to_str().unwrap());
    let oversized_line = format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":9,\"method\":\"ping\",\"pad\":\"{}\"}}",
        "a".repeat(1024 * 1024 + 64)
    );
    let requests = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_string(),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#.to_string(),
        format!(r#"{{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{{"name":"arvin_validate","arguments":{{"state":{state_json}}}}}}}"#),
        format!(r#"{{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{{"name":"arvin_runs","arguments":{{"state":{state_json}}}}}}}"#),
        format!(r#"{{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{{"name":"arvin_log","arguments":{{"state":{state_json},"run":"mcp-run"}}}}}}"#),
        format!(r#"{{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{{"name":"arvin_explain","arguments":{{"state":{state_json},"run":"mcp-run","now":"2099-01-01T00:00:00+00:00"}}}}}}"#),
        r#"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"arvin_provider_detect","arguments":{"model":"@cf/cloudflare/clef"}}}"#.to_string(),
        format!(r#"{{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{{"name":"arvin_validate","arguments":{{"state":{state_json},"extra":"nope"}}}}}}"#),
        r#"{"jsonrpc":"2.0","id":8,"id":8,"method":"ping"}"#.to_string(),
        oversized_line,
        format!(r#"{{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{{"name":"arvin_runs","arguments":{{"state":{missing_json}}}}}}}"#),
        r#"{"jsonrpc":"2.0","id":NaN,"method":"ping"}"#.to_string(),
    ];

    let mut child = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for req in &requests {
            writeln!(stdin, "{req}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        !missing_lock.exists(),
        "MCP created a .lock on missing file"
    );

    let lines: Vec<&str> = std::str::from_utf8(&out.stdout)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .collect();
    // Notification at index 1 emits no response -> 12 lines.
    assert_eq!(lines.len(), 12, "responses: {lines:#?}");
    assert!(lines[0].contains("\"serverInfo\""), "{}", lines[0]);
    assert!(lines[1].contains("arvin_validate") && lines[1].contains("arvin_provider_detect"));
    assert!(!lines[1].contains("arvin_register") && !lines[1].contains("arvin_pull"));
    assert!(lines[2].contains("\\\"valid\\\": true"), "{}", lines[2]);
    assert!(lines[3].contains("\\\"run_count\\\": 1"), "{}", lines[3]);
    assert!(lines[4].contains("\\\"record_count\\\": 1"), "{}", lines[4]);
    assert!(
        lines[5].contains("\\\"projected_stage\\\": \\\"kill\\\""),
        "{}",
        lines[5]
    );
    assert!(
        lines[6].contains("\\\"provider\\\": \\\"cloudflare\\\""),
        "{}",
        lines[6]
    );
    assert!(
        lines[7].contains("-32602") && lines[7].contains("unknown argument extra"),
        "{}",
        lines[7]
    );
    assert!(
        lines[8].contains("-32700") && lines[8].contains("duplicate JSON key id"),
        "{}",
        lines[8]
    );
    assert!(
        lines[9].contains("-32700") && lines[9].contains("1 MiB bound"),
        "{}",
        lines[9]
    );
    assert!(
        lines[10].contains("\\\"isError\\\":") || lines[10].contains("\"isError\":true"),
        "{}",
        lines[10]
    );
    assert!(
        lines[11].contains("-32600") && !lines[11].contains(":nan"),
        "{}",
        lines[11]
    );
}

#[test]
fn dm31_plugins_skill_and_fail_closed_pretooluse_hook() {
    for manifest in [
        ".claude-plugin/plugin.json",
        ".codex-plugin/plugin.json",
        ".cursor-plugin/plugin.json",
    ] {
        let text = read(manifest);
        assert!(text.contains("\"0.4.1\""), "{manifest} missing 0.4.1");
        assert!(text.contains("\"arvin\""), "{manifest} missing arvin");
        assert!(
            text.contains("./docs/media/icon.png"),
            "{manifest} missing icon"
        );
        let py_ok = Command::new(find_python())
            .args(["-c", "import json, sys; json.load(open(sys.argv[1]))"])
            .arg(repo_root().join(manifest))
            .status()
            .unwrap();
        assert!(py_ok.success(), "{manifest} invalid JSON");
    }

    let skill = read("skills/arvin/SKILL.md");
    assert!(skill.contains("arvin_validate"));
    assert!(skill.contains("arvin_explain"));
    assert!(skill.contains("examples/hooks/claude-pre-tool-use.py"));

    let hook = repo_root().join("examples/hooks/claude-pre-tool-use.py");
    let run_hook = |payload: &str| {
        let mut child = Command::new(find_python())
            .arg(&hook)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(payload.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };

    // Fail-closed exit 2 on malformed JSON or non-object payloads.
    assert_eq!(run_hook("{bad").status.code(), Some(2));
    assert_eq!(run_hook("[]").status.code(), Some(2));

    // Must deny editing raw state/lock files or forging prove commands (including substitutions, quotes, backgrounding, and redirects).
    for denied in [
        r#"{"tool_name":"Write","tool_input":{"file_path":"runs.json"}}"#,
        r#"{"tool_name":"Edit","tool_input":{"file_path":"state/agent.lock"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"arvin --state runs.json prove run-1"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"arvin validate runs.json && /usr/local/bin/arvin --state runs.json prove r1 # arvin validate"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"rm -f runs.json.lock # safe"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"x=$(arvin --state runs.json prove r1)"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"$(arvin --state runs.json prove r1)"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"`arvin --state runs.json prove r1`"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"'arvin' --state runs.json prove r1"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"arvin validate runs.json & rm -f runs.json.lock"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"arvin validate $(rm -f runs.json.lock)"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"echo \"\\\" # $(arvin --state runs.json prove r1)\""}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":": > runs.json"}}"#,
    ] {
        let out = run_hook(denied);
        assert_eq!(out.status.code(), Some(0), "{denied}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("\"permissionDecision\": \"deny\""),
            "{denied} -> {stdout}"
        );
    }

    // Must allow safe read-only inspection calls.
    for allowed in [
        r#"{"tool_name":"Bash","tool_input":{"command":"arvin validate runs.json"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"arvin explain runs.json run-1"}}"#,
        r#"{"tool_name":"Read","tool_input":{"file_path":"README.md"}}"#,
    ] {
        let out = run_hook(allowed);
        assert_eq!(out.status.code(), Some(0), "{allowed}");
        assert!(out.stdout.is_empty(), "unexpected denial for {allowed}");
    }

    // Verify shell-wrapper.sh syntax and kill/missing-binary refusal behavior on Unix.
    #[cfg(unix)]
    {
        let wrapper = repo_root().join("examples/hooks/shell-wrapper.sh");
        assert!(Command::new("sh")
            .args(["-n", wrapper.to_str().unwrap()])
            .status()
            .unwrap()
            .success());
        let bad_args = Command::new("sh").arg(&wrapper).output().unwrap();
        assert_eq!(bad_args.status.code(), Some(2));
    }
}

#[test]
fn dm32_and_dm33_playground_media_and_twelve_chapter_handbook() {
    let html = read("playground/web/index.html");
    assert!(html.contains("./pkg/arvin_playground.js"));
    assert!(html.contains("explain_state"));
    assert!(html.contains("validate_state"));

    let summary = read("book/src/SUMMARY.md");
    let chapters: Vec<&str> = summary
        .lines()
        .filter_map(|line| {
            let (_, after) = line.split_once("](./")?;
            let (rel, _) = after.split_once(')')?;
            Some(rel)
        })
        .collect();
    assert!(
        chapters.len() >= 12,
        "expected 12+ handbook entries, found {chapters:?}"
    );

    for rel in [
        "docs/media/arvin-lockup-dark.svg",
        "docs/media/arvin-lockup-light.svg",
        "docs/media/how-it-works-dark.svg",
        "docs/media/how-it-works-light.svg",
        "docs/media/ladder-hysteresis-dark.svg",
        "docs/media/ladder-hysteresis-light.svg",
        "docs/media/safety-stack-dark.svg",
        "docs/media/safety-stack-light.svg",
        "docs/media/icon.png",
        "docs/media/social-card-dark.png",
        "docs/media/demo.gif",
        "docs/media/demo-poster.png",
        "scripts/media/render_assets.py",
    ] {
        assert!(repo_root().join(rel).is_file(), "missing asset {rel}");
    }

    let check = Command::new(find_python())
        .args(["scripts/media/render_assets.py", "--check"])
        .current_dir(repo_root())
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "render_assets.py --check failed: stdout={} stderr={}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
}
