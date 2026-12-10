//! The setup pins, translated from the Python setup suite the repo
//! was seeded with, brought up to the current fleet standard. Each
//! test names the same fact its Python original named, with the
//! strengthenings the fleet folded in after arvin's Round 1 suite
//! was written, three of them landing with this port: the job level
//! if false pin, the wrong arc label pin, and the CI credential
//! hygiene pin. Two facts changed with the Rust conversion and the
//! change is stated where it lands. The CI gate commands are the
//! Rust gate commands of amended obligation S2, and the contract
//! substance pin asserts the amended S2 phrases.

use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest, Sha256};

const MARKER: &str = "<!-- repo annex below this line -->";
const GATE_COMMAND: &str = "cargo test";
// Mechanical consequence of obligation DM-29 isolating codepoint_scan into crates/codepoint_scan.
const SCAN_COMMAND: &str = "cargo run -p codepoint_scan";

// Mechanical consequence of isolating codepoint_scan into unpublished workspace member
// crates/codepoint_scan so bare `cargo install arvin` installs a single binary.
fn codepoint_scan_bin() -> &'static Path {
    static BIN: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    BIN.get_or_init(|| {
        let main_exe = PathBuf::from(env!("CARGO_BIN_EXE_arvin"));
        let exe_name = if cfg!(windows) {
            "codepoint_scan.exe"
        } else {
            "codepoint_scan"
        };
        let sibling = main_exe.parent().expect("bin parent").join(exe_name);
        if !sibling.is_file() {
            let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
            let mut cmd = Command::new(cargo);
            cmd.args(["build", "-p", "codepoint_scan"])
                .current_dir(env!("CARGO_MANIFEST_DIR"));
            if let Some(target_dir) = main_exe.parent().and_then(Path::parent) {
                cmd.env("CARGO_TARGET_DIR", target_dir);
            }
            let status = cmd.status().expect("build codepoint_scan");
            assert!(status.success(), "cargo build -p codepoint_scan failed");
        }
        assert!(sibling.is_file(), "missing {}", sibling.display());
        sibling
    })
}

const FMT_COMMAND: &str = "cargo fmt --check";
const CLIPPY_COMMAND: &str = "cargo clippy --all-targets -- -D warnings";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(name: &str) -> String {
    std::fs::read_to_string(root().join(name)).unwrap()
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("arvin-setup-test-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn seed_files_exist() {
    for name in ["README.md", "LICENSE", ".gitignore"] {
        assert!(root().join(name).is_file(), "{name}");
    }
}

#[test]
fn license_starts_with_mit_heading() {
    assert!(read("LICENSE").starts_with("MIT License\n"));
}

#[test]
fn agents_has_marker_and_arvin_annex_below_it() {
    let text = read("AGENTS.md");
    assert!(text.contains(MARKER));
    let annex = text.split(MARKER).nth(1).unwrap();
    assert!(annex.contains("arvin"));
    assert!(annex.contains("CONTRACT.md"));
    assert!(annex.contains("staged kill switch"));
}

#[test]
fn agents_annex_names_the_five_stages_in_order() {
    let text = read("AGENTS.md");
    let annex = text.split(MARKER).nth(1).unwrap();
    assert!(
        annex.contains("the stage names warn and throttle and cut tools and cut budget and kill")
    );
}

#[test]
fn agents_canonical_part_carries_program_headings() {
    let text = read("AGENTS.md");
    let canonical = text.split(MARKER).next().unwrap();
    assert!(canonical.starts_with("# AGENTS.md\n"));
    assert!(canonical.contains("## The round discipline"));
    assert!(canonical.contains("## Contract first"));
    assert!(canonical.contains("39 repo storefront perfection program"));
}

#[test]
fn contract_names_five_setup_obligations() {
    let text = read("CONTRACT.md");
    for name in ["S1", "S2", "S3", "S4", "S5"] {
        assert!(
            text.contains(&format!("Obligation {name} covers")),
            "{name}"
        );
    }
    assert!(!text.contains("Obligation S6"));
}

fn status_section(text: &str) -> &str {
    let start = text.find("\n## Status\n").unwrap() + "\n## Status\n".len();
    let rest = &text[start..];
    match rest.find("\n## ") {
        Some(end) => &rest[..end],
        None => rest,
    }
}

#[test]
fn readme_status_states_one_hundred_of_one_hundred() {
    let text = read("README.md");
    assert!(text.contains("## Status"));
    let status = status_section(&text);
    // The full sentence, never the bare count, because the
    // bare count is a substring of every two digit count that
    // ends in the same digit and a pin on it would pass over
    // a wrong statement of the closed rounds.
    // Mechanical consequence of obligation DM-33 retiring both the internal rounds-ledger sentence
    // and raw remote seed commit SHA sentence from storefront README copy while preserving aa48f0fe5d57b8bc0e01db2c687ed128e1e0f2d4 in CONTRACT.md S1 and DM-33.
    assert!(!text.contains("Closed perfection rounds"));
    assert!(!text.contains("Round 4"));
    assert!(!status.contains("aa48f0fe5d57b8bc0e01db2c687ed128e1e0f2d4"));
    assert!(status.contains("obligations DM-1 to DM-33") || status.contains("DM-1 through DM-33"));
    assert!(read("CONTRACT.md").contains("aa48f0fe5d57b8bc0e01db2c687ed128e1e0f2d4"));
}

/// Whether an `if:` value disables its step or job. The value
/// is read through its quote marks and through the expression
/// wrapper GitHub Actions accepts, because a step disabled as
/// ${{ false }} is skipped exactly as one disabled as false.
fn if_value_is_false(value: &str) -> bool {
    let value = value
        .trim()
        .trim_matches(|c| c == '\'' || c == '"')
        .trim_start_matches("${{")
        .trim_end_matches("}}")
        .trim()
        .trim_matches(|c| c == '\'' || c == '"')
        .to_lowercase();
    value == "false"
}

fn flush_step(step_lines: &mut Vec<String>, commands: &mut Vec<String>) {
    if step_lines.is_empty() {
        return;
    }
    let mut disabled = false;
    let mut runs = Vec::new();
    for stripped in step_lines.iter() {
        if let Some(value) = stripped.strip_prefix("if:") {
            if if_value_is_false(value) {
                disabled = true;
            }
        }
        if let Some(command) = stripped.strip_prefix("run:") {
            runs.push(command.trim().to_string());
        }
    }
    if !disabled {
        commands.extend(runs);
    }
    step_lines.clear();
}

fn run_commands(ci_text: &str) -> Vec<String> {
    let mut commands = Vec::new();
    let mut step_lines: Vec<String> = Vec::new();
    let mut in_steps = false;
    let mut in_test_job = false;
    let mut job_disabled = false;
    for line in ci_text.lines() {
        let stripped = line.trim();
        if stripped.starts_with('#') {
            continue;
        }
        if stripped == "test:" {
            in_test_job = true;
            continue;
        }
        if in_test_job && !in_steps && stripped.starts_with("if:") {
            let value = stripped
                .split_once(':')
                .map(|(_, rest)| rest)
                .unwrap_or_default();
            if if_value_is_false(value) {
                job_disabled = true;
            }
            continue;
        }
        if stripped == "steps:" {
            in_steps = true;
            continue;
        }
        if in_steps && stripped.starts_with("- ") {
            flush_step(&mut step_lines, &mut commands);
            step_lines.push(stripped[2..].trim().to_string());
            continue;
        }
        if in_steps {
            step_lines.push(stripped.to_string());
        }
    }
    flush_step(&mut step_lines, &mut commands);
    if job_disabled {
        return Vec::new();
    }
    commands
}

#[test]
fn ci_runs_the_local_gate_commands() {
    let commands = run_commands(&read(".github/workflows/ci.yml"));
    assert!(commands.iter().any(|c| c == GATE_COMMAND));
    assert!(commands.iter().any(|c| c == SCAN_COMMAND));
    assert!(commands.iter().any(|c| c == FMT_COMMAND));
    assert!(commands.iter().any(|c| c == CLIPPY_COMMAND));
}

/// The pytest file arguments the workflow's binding job
/// names, read from the binding job's own section of the
/// workflow text, so a judgement about the binding job never
/// borrows a line from another job. A job section runs from
/// its two space key to the next two space key.
fn binding_pytest_files(ci_text: &str) -> Vec<String> {
    let mut files = Vec::new();
    let mut in_binding = false;
    for line in ci_text.lines() {
        let stripped = line.trim();
        let job_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && stripped.ends_with(':')
            && !stripped.contains(' ');
        if job_key {
            in_binding = stripped == "binding:";
            continue;
        }
        if in_binding && stripped.starts_with("python -m pytest") {
            files.extend(
                stripped
                    .split_whitespace()
                    .skip(3)
                    .map(|name| name.to_string()),
            );
        }
    }
    files
}

#[test]
fn ci_binding_job_runs_both_binding_suites() {
    // DM-A23: DM-A8's repair made the binding job run both
    // Python suites, and no pin guarded the repair, so the
    // replay file could drop out of the binding job with
    // every pin green. This pin reads the binding job's own
    // section and names both files.
    let files = binding_pytest_files(&read(".github/workflows/ci.yml"));
    assert!(
        files.iter().any(|f| f == "tests/test_binding_smoke.py"),
        "{files:?}"
    );
    assert!(
        files.iter().any(|f| f == "tests/test_binding_replay.py"),
        "{files:?}"
    );
    // The plausible wrong forms of the regression must fail
    // the helper: the binding job naming the smoke file
    // alone, the replay file alone, and a text whose binding
    // job names the smoke file alone while another job's
    // pytest line names both, which the helper must not
    // borrow across the job boundary.
    let binding_head = "jobs:\n  binding:\n    steps:\n      - name: Build the binding\n        run: |\n          python -m pytest ";
    let both = binding_pytest_files(&format!(
        "{binding_head}tests/test_binding_smoke.py tests/test_binding_replay.py\n"
    ));
    assert_eq!(both.len(), 2, "{both:?}");
    let smoke_only = binding_pytest_files(&format!("{binding_head}tests/test_binding_smoke.py\n"));
    assert!(
        !smoke_only
            .iter()
            .any(|f| f == "tests/test_binding_replay.py"),
        "{smoke_only:?}"
    );
    let replay_only =
        binding_pytest_files(&format!("{binding_head}tests/test_binding_replay.py\n"));
    assert!(
        !replay_only
            .iter()
            .any(|f| f == "tests/test_binding_smoke.py"),
        "{replay_only:?}"
    );
    let borrowed = binding_pytest_files(
        "jobs:\n  test:\n    steps:\n      - run: python -m pytest tests/test_binding_smoke.py tests/test_binding_replay.py\n  binding:\n    steps:\n      - name: Build the binding\n        run: |\n          python -m pytest tests/test_binding_smoke.py\n",
    );
    assert!(
        !borrowed.iter().any(|f| f == "tests/test_binding_replay.py"),
        "{borrowed:?}"
    );
}

#[test]
fn ci_trigger_block_names_push_and_pull_request() {
    // Every reader of the workflow in this suite starts at
    // or below the permissions block, so the trigger block
    // above it is read by no pin, and a workflow that lost
    // its pull request trigger would keep every job
    // assertion green while pull requests stopped being
    // gated at all. This pin reads the block standing
    // between the on entry and the permissions entry and
    // asserts both events stand named in it.
    let text = read(".github/workflows/ci.yml");
    let lines: Vec<&str> = text.lines().collect();
    let on_at = lines
        .iter()
        .position(|line| *line == "on:")
        .expect("the workflow carries a trigger block");
    let permissions_at = lines
        .iter()
        .position(|line| *line == "permissions:")
        .expect("the workflow carries a permissions block");
    let trigger: Vec<&&str> = lines
        .iter()
        .skip(on_at)
        .take(permissions_at - on_at)
        .collect();
    assert!(
        trigger.iter().any(|line| line.trim() == "push:"),
        "{trigger:?}"
    );
    assert!(
        trigger.iter().any(|line| line.trim() == "pull_request:"),
        "{trigger:?}"
    );
}

#[test]
fn ci_binding_job_stands_undisabled_at_its_head() {
    // The binding job's suites are judged by section, so a
    // disablement standing at the binding job's head leaves
    // every assertion over the section true of a job that
    // never runs. This pin asserts the job stands and stands
    // undisabled at its head, and stages the disablement
    // against that head in every spelling the parser pins
    // assert, the reading naming the job disabled under each.
    let ci_text = read(".github/workflows/ci.yml");
    assert!(job_sections(&ci_text)
        .iter()
        .any(|(name, _)| name == "binding"));
    assert!(!job_head_is_disabled(&ci_text, "binding"));
    let binding_head = "  binding:\n    runs-on: ubuntu-latest";
    assert!(ci_text.contains(binding_head));
    for flag in FALSE_SPELLINGS {
        let disabled = ci_text.replace(
            binding_head,
            &format!("  binding:\n    if: {flag}\n    runs-on: ubuntu-latest"),
        );
        assert!(
            job_head_is_disabled(&disabled, "binding"),
            "the binding job must read disabled under {flag}"
        );
    }
}

#[test]
fn ci_carries_the_fleet_credential_hygiene() {
    let text = read(".github/workflows/ci.yml");
    // The workflow asks for no more than it uses. Its token
    // is limited to reading the repository, the checkout
    // leaves no credential behind for later steps, and the
    // toolchain action is pinned to a full commit SHA rather
    // than a moving branch name.
    assert!(text.contains("permissions:"));
    assert!(text.contains("contents: read"));
    // The read grant standing is not enough on its own, because
    // a write grant standing beside it in the top level block,
    // in a per job block, or as the write-all shorthand leaves
    // every presence above standing while the token stops
    // being read only. No line of the workflow carries a
    // permission value of write, and the shorthand stands
    // nowhere in it.
    assert!(!text.lines().any(|line| line.contains(": write")));
    assert!(!text.contains("write-all"));
    // The setting stands per checkout step in the workflow,
    // the workflow carrying the step once per job, so its
    // judgement runs over each step's own block rather than
    // over the whole text, where one step's false setting
    // would cover the other step's omission or true value.
    // Mechanical consequence of obligation DM-30 adding deny and plugin-scan jobs (4 checkouts).
    assert_eq!(checkout_steps_all_disable_credentials(&text), 4);
    assert!(!text.contains("persist-credentials: true"));
    assert!(!text.contains("rust-toolchain@master"));
    assert!(toolchain_pins_all_full(&text));
}

/// Whether every toolchain step in a workflow text stands
/// pinned to a full commit SHA, and at least one stands in
/// the text at all. The workflow carries the toolchain step
/// once per job, so the judgement runs over every line that
/// names the action, not the first alone.
fn toolchain_pins_all_full(text: &str) -> bool {
    let mut seen = false;
    for line in text.lines() {
        if let Some((_, pin)) = line.split_once("dtolnay/rust-toolchain@") {
            seen = true;
            let pin = pin.trim();
            if pin.len() != 40
                || !pin
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return false;
            }
        }
    }
    seen
}

#[test]
fn ci_toolchain_pin_judges_every_toolchain_line() {
    let ci_text = read(".github/workflows/ci.yml");
    assert!(toolchain_pins_all_full(&ci_text));
    // A second toolchain step repinned to a branch name or a
    // short digest passes the first line judgement this pin
    // replaces, so the every line judgement must refuse both
    // texts, and a text carrying no toolchain step at all.
    let pinned = "      - uses: dtolnay/rust-toolchain@683b588c487a69d01f6c6ddf40f036ff682cc2c8\n";
    let branch = "      - uses: dtolnay/rust-toolchain@master\n";
    let short = "      - uses: dtolnay/rust-toolchain@683b588\n";
    assert!(toolchain_pins_all_full(&format!("{pinned}{pinned}")));
    assert!(!toolchain_pins_all_full(&format!("{pinned}{branch}")));
    assert!(!toolchain_pins_all_full(&format!("{pinned}{short}")));
    assert!(!toolchain_pins_all_full("name: CI\n"));
}

#[test]
fn ci_gate_parser_skips_a_step_disabled_with_if_false() {
    let ci_text = read(".github/workflows/ci.yml");
    let gate_step = "      - name: Run the local gate\n        run: cargo test";
    assert!(ci_text.contains(gate_step));
    for flag in [
        "false",
        "\"false\"",
        "'false'",
        "False",
        "${{ false }}",
        "${{ false}}",
        "${{false}}",
        "${{ 'false'}}",
    ] {
        let disabled = ci_text.replace(
            gate_step,
            &format!(
                "      - name: Run the local gate\n        if: {flag}\n        run: cargo test"
            ),
        );
        let commands = run_commands(&disabled);
        assert!(!commands.iter().any(|c| c == GATE_COMMAND));
        assert!(commands.iter().any(|c| c == SCAN_COMMAND));
    }
}

#[test]
fn ci_gate_parser_rejects_a_job_disabled_with_if_false() {
    let ci_text = read(".github/workflows/ci.yml");
    let job_head = "  test:\n    runs-on: ubuntu-latest";
    assert!(ci_text.contains(job_head));
    for flag in [
        "false",
        "\"false\"",
        "'false'",
        "False",
        "${{ false }}",
        "${{ false}}",
        "${{false}}",
        "${{ 'false'}}",
    ] {
        let disabled = ci_text.replace(
            job_head,
            &format!("  test:\n    if: {flag}\n    runs-on: ubuntu-latest"),
        );
        let commands = run_commands(&disabled);
        assert!(!commands.iter().any(|c| c == GATE_COMMAND));
        assert!(!commands.iter().any(|c| c == SCAN_COMMAND));
        assert!(!commands.iter().any(|c| c == FMT_COMMAND));
        assert!(!commands.iter().any(|c| c == CLIPPY_COMMAND));
    }
    let commands = run_commands(&ci_text);
    assert!(commands.iter().any(|c| c == GATE_COMMAND));
    assert!(commands.iter().any(|c| c == SCAN_COMMAND));
    assert!(commands.iter().any(|c| c == FMT_COMMAND));
    assert!(commands.iter().any(|c| c == CLIPPY_COMMAND));
}

struct ScanOutput {
    status: i32,
    stdout: String,
    stderr: String,
}

fn scan_tree(root: &Path) -> ScanOutput {
    let output = Command::new(codepoint_scan_bin())
        .arg(root)
        .output()
        .unwrap();
    ScanOutput {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

#[test]
fn codepoint_scan_reports_zero_for_the_repo() {
    let result = scan_tree(&root());
    assert_eq!(result.status, 0, "{}", result.stdout);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

#[test]
fn codepoint_scan_defaults_to_the_working_directory() {
    // The gate itself drives the scanner with no root, the
    // bare command the workflow's scan step and this suite's
    // own scan command constant both name, so the default
    // the binary falls back to is the working directory the
    // caller stands in. Every other drive in the suite hands
    // the root over explicitly, so this pin plants the
    // working directory and names no root at all.
    let dir = temp_dir("default-root");
    std::fs::write(dir.join("note.md"), "a\u{2014}b").unwrap();
    let output = Command::new(codepoint_scan_bin())
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(stdout.contains("em dash U+2014 count 1"), "{stdout}");
    assert!(stdout.contains("en dash U+2013 count 0"), "{stdout}");
    assert!(stdout.contains("note.md"), "{stdout}");
    let clean = temp_dir("default-root-clean");
    std::fs::write(clean.join("clean.md"), "clean").unwrap();
    let output = Command::new(codepoint_scan_bin())
        .current_dir(&clean)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(stdout.contains("em dash U+2014 count 0"), "{stdout}");
    assert!(stdout.contains("en dash U+2013 count 0"), "{stdout}");
}

const CANONICAL_ABOVE_MARKER_SHA256: &str =
    "bb3e2fc1790b13729da3495c3f0902b968577f4e45ceb27e48e90b489f36e1a7";

#[test]
fn agents_canonical_part_matches_pinned_digest() {
    let agents = std::fs::read(root().join("AGENTS.md")).unwrap();
    let marker: &[u8] = b"<!-- repo annex below this line -->";
    let position = agents
        .windows(marker.len())
        .position(|window| window == marker)
        .unwrap();
    let mut hasher = Sha256::new();
    hasher.update(&agents[..position]);
    let digest: String = hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(digest, CANONICAL_ABOVE_MARKER_SHA256);
}

/// The highest decision model obligation number the
/// contract states, read off its own obligation lines, so
/// a judgement about the stated range follows the contract
/// when the range moves instead of restating the number.
fn contract_highest_dm_obligation(contract: &str) -> usize {
    let mut highest = 0usize;
    for (index, _) in contract.match_indices("Obligation DM-") {
        let rest = &contract[index + "Obligation DM-".len()..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() && rest[digits.len()..].starts_with(" covers") {
            highest = highest.max(digits.parse().unwrap());
        }
    }
    highest
}

/// Whether the README's Status sentence states the
/// contract's standing obligation range whole.
fn readme_status_range_matches(readme: &str, contract: &str) -> bool {
    let highest = contract_highest_dm_obligation(contract);
    highest > 0
        && status_section(readme).contains(&format!("obligations DM-1 to DM-{highest} state"))
}

#[test]
fn readme_status_range_matches_the_contract_range() {
    // The Status sentence states the range of obligations
    // the contract carries, and the sentence is prose no
    // other pin reads against the contract, so the sentence
    // restating a stale range passes every gate target while
    // it understates the contract. This pin asserts the
    // sentence's range text against the range read off the
    // contract's own obligation lines. The control is the
    // stale form the sentence carried before the range last
    // widened, the DM-26 form, and the reading must refuse
    // it.
    let readme = read("README.md");
    let contract = read("CONTRACT.md");
    assert!(readme_status_range_matches(&readme, &contract));
    let highest = contract_highest_dm_obligation(&contract);
    let standing = format!("obligations DM-1 to DM-{highest} state");
    let stale = readme.replace(&standing, "obligations DM-1 to DM-26 state");
    assert!(stale.contains("obligations DM-1 to DM-26 state"));
    assert!(!readme_status_range_matches(&stale, &contract));
}

#[test]
fn readme_has_exactly_one_status_section() {
    let text = read("README.md");
    assert_eq!(text.matches("\n## Status\n").count(), 1);
}

#[test]
fn readme_carries_no_wrong_arc_label() {
    assert!(!read("README.md").contains("Fleet Operations"));
}

#[test]
fn codepoint_scan_counts_an_em_dash() {
    let dir = temp_dir("em-dash");
    std::fs::write(dir.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
    assert!(result.stdout.contains("note.md"));
}

#[test]
fn codepoint_scan_counts_dashes_across_two_files() {
    // Every counting pin in this suite stages one file, so a
    // scan that stopped at the first file it read, or that
    // reported a later file against the first file's path,
    // passed them all. This pin stages two files with unlike
    // counts under one root and one scan, and asserts the
    // totals are the sum over both files and that each
    // report line names its own file with its own counts.
    let dir = temp_dir("two-files");
    std::fs::write(dir.join("first.md"), "a\u{2014}b\u{2014}c").unwrap();
    std::fs::write(dir.join("second.md"), "a\u{2014}b\u{2013}c").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(
        result.stdout.contains("em dash U+2014 count 3"),
        "{}",
        result.stdout
    );
    assert!(
        result.stdout.contains("en dash U+2013 count 1"),
        "{}",
        result.stdout
    );
    assert!(
        result.stdout.contains("first.md: em dash 2, en dash 0"),
        "{}",
        result.stdout
    );
    assert!(
        result.stdout.contains("second.md: em dash 1, en dash 1"),
        "{}",
        result.stdout
    );
}

#[test]
fn codepoint_scan_counts_dashes_below_the_root() {
    // Every counting pin stages its dash file at the root's
    // own level, and the descent evidence elsewhere in the
    // suite is exclusion and symlink shape evidence, so a
    // walk that read only the root's own level passed every
    // counting pin while the gate's subject is the whole
    // tree. This pin stages one dash file in a plain
    // subdirectory of the root and a second two levels down,
    // and asserts the total over both and the report lines
    // naming the nested paths.
    let dir = temp_dir("below-root");
    let plain = dir.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    std::fs::write(plain.join("inner.md"), "a\u{2014}b").unwrap();
    let deep = dir.join("outer").join("inner");
    std::fs::create_dir_all(&deep).unwrap();
    std::fs::write(deep.join("deep.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(
        result.stdout.contains("em dash U+2014 count 2"),
        "{}",
        result.stdout
    );
    assert!(
        result.stdout.contains(&format!(
            "{}: em dash 1, en dash 0",
            plain.join("inner.md").display()
        )),
        "{}",
        result.stdout
    );
    assert!(
        result.stdout.contains(&format!(
            "{}: em dash 1, en dash 0",
            deep.join("deep.md").display()
        )),
        "{}",
        result.stdout
    );
}

#[test]
fn codepoint_scan_counts_an_en_dash() {
    let dir = temp_dir("en-dash");
    std::fs::write(dir.join("note.md"), "a\u{2013}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("en dash U+2013 count 1"));
    assert!(result.stdout.contains("em dash U+2014 count 0"));
}

#[test]
fn codepoint_scan_scans_a_root_under_an_excluded_ancestor() {
    let dir = temp_dir("excluded-ancestor").join("venv").join("tree");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

#[test]
fn codepoint_scan_skips_excluded_dirs_below_the_root() {
    let dir = temp_dir("excluded-dirs");
    let cache = dir.join("build");
    std::fs::create_dir_all(&cache).unwrap();
    std::fs::write(cache.join("note.md"), "a\u{2014}b").unwrap();
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

#[test]
fn contract_obligations_carry_their_substance() {
    let text = read("CONTRACT.md");
    for phrase in [
        "present from the first commit",
        "every later change lands through a pull request",
        "no paid service",
        "cargo test plus the codepoint scan run through cargo",
        "0 of 100 until a full cycle",
        "no file carries a real trace or a real transcript or a real name",
        "SHA-256 digest of the part above the marked line",
    ] {
        assert!(text.contains(phrase), "{phrase}");
    }
}

#[test]
fn codepoint_scan_fails_loudly_on_undecodable_input() {
    let dir = temp_dir("undecodable");
    std::fs::write(dir.join("note.md"), b"\xff\xfe not utf-8").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 2);
    assert!(result.stderr.contains("note.md"));
}

// The name carrying a byte outside UTF-8 can only be
// staged through the Unix byte name surface.
// macOS filesystems refuse to create such a name and
// the creation answers Illegal byte sequence, so the
// shape cannot exist there for a scanner to meet. The
// pin therefore stands on Linux, whose filesystems
// admit byte names, at full strength.
#[cfg(target_os = "linux")]
#[test]
fn codepoint_scan_counts_a_dash_in_a_file_with_a_non_unicode_name() {
    // The undecodable pin covers a file whose bytes do not
    // decode, and nothing staged a file whose name does not
    // decode, so a scanner that skipped the entries it could
    // not name, or failed the scan on one, passed the suite
    // while a real tree carrying such a name went unscanned.
    // This pin stages a name carrying a byte that is not
    // valid UTF-8, holding one em dash, beside a clean
    // control, and asserts the dash inside it is counted.
    use std::os::unix::ffi::OsStringExt;
    let dir = temp_dir("non-unicode-name");
    let name = std::ffi::OsString::from_vec(vec![b'n', 0xff, b'.', b'm', b'd']);
    std::fs::write(dir.join(name), "a\u{2014}b").unwrap();
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(
        result.stdout.contains("em dash U+2014 count 1"),
        "{}",
        result.stdout
    );
    assert!(
        result.stdout.contains("en dash U+2013 count 0"),
        "{}",
        result.stdout
    );
}

// The root name carrying a byte outside UTF-8 can only
// be staged through the Unix byte name surface.
// macOS filesystems refuse to create such a name and
// the creation answers Illegal byte sequence, so the
// shape cannot exist there for a scanner to meet. The
// pin therefore stands on Linux, whose filesystems
// admit byte names, at full strength.
#[cfg(target_os = "linux")]
#[test]
fn codepoint_scan_counts_a_dash_under_a_root_with_a_non_unicode_name() {
    // The companion pin stages a name that does not decode
    // on a file below the root, and the root itself is the
    // one path every scan is handed, so a scanner that
    // refused or mishandled a root it could not name as text
    // passed the suite while such a root went unscanned.
    // This pin stages the root's own name carrying a byte
    // that is not valid UTF-8, holding one dash file beside
    // a clean control, and asserts the dash is counted.
    use std::os::unix::ffi::OsStringExt;
    let parent = temp_dir("non-unicode-root");
    let name = std::ffi::OsString::from_vec(vec![b't', 0xff, b'r', b'e', b'e']);
    let root = parent.join(name);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("note.md"), "a\u{2014}b").unwrap();
    std::fs::write(root.join("clean.md"), "clean").unwrap();
    let result = scan_tree(&root);
    assert_eq!(result.status, 1);
    assert!(
        result.stdout.contains("em dash U+2014 count 1"),
        "{}",
        result.stdout
    );
    assert!(
        result.stdout.contains("en dash U+2013 count 0"),
        "{}",
        result.stdout
    );
}

#[test]
fn codepoint_scan_counts_a_dash_in_a_file_with_no_suffix() {
    let dir = temp_dir("no-suffix");
    std::fs::write(dir.join("LICENSE"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

#[test]
fn codepoint_scan_counts_a_dash_in_an_uppercase_suffix_file() {
    let dir = temp_dir("upper-suffix");
    std::fs::write(dir.join("UPPER.MD"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

#[test]
fn codepoint_scan_skips_a_file_with_an_uppercase_binary_suffix() {
    let dir = temp_dir("upper-binary");
    std::fs::write(dir.join("FAKE.PNG"), "a\u{2014}b").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

#[test]
fn codepoint_scan_refuses_a_root_that_does_not_stand() {
    // The port names this refusal a deliberate difference
    // from the setup scanner, which exited 0 with zero
    // counts over a root that does not stand, a false green
    // over a tree that was never scanned. The root here
    // stands beneath a directory the test creates, and the
    // root itself is never created.
    let root = temp_dir("missing-root").join("no-such-tree");
    let result = scan_tree(&root);
    assert_eq!(result.status, 2);
    assert!(result.stderr.contains("scan error"), "{}", result.stderr);
    assert!(result.stderr.contains("no-such-tree"), "{}", result.stderr);
    assert!(result.stdout.is_empty(), "{}", result.stdout);
}

#[test]
fn codepoint_scan_refuses_a_regular_file_as_its_root() {
    // The root refusal pin covers a root that does not
    // stand, and the root standing as a regular file is the
    // other root shape that cannot be walked, the more
    // dangerous one, because a scanner that read the file
    // itself as the whole tree would report its dash as a
    // count over a tree that was never walked. This pin
    // hands the scanner a regular file carrying one em dash
    // as the scan root itself, and requires the refusal at
    // exit two, the error line naming the file, and an empty
    // stdout, no count standing over the file.
    let dir = temp_dir("file-root");
    let file = dir.join("note.md");
    std::fs::write(&file, "a\u{2014}b").unwrap();
    let result = scan_tree(&file);
    assert_eq!(result.status, 2);
    assert!(result.stderr.contains("scan error"), "{}", result.stderr);
    assert!(result.stderr.contains("note.md"), "{}", result.stderr);
    assert!(result.stdout.is_empty(), "{}", result.stdout);
}

// The root symlink can only be staged through the Unix
// symlink surface.
#[cfg(unix)]
#[test]
fn codepoint_scan_counts_a_dash_below_a_symlinked_root() {
    // The suite holds that a directory symlink standing
    // below the root is not descended into, and the root
    // itself is the other seat, the path the caller hands
    // over resolved the way the filesystem resolves it.
    // This pin stages a symlink to a directory holding one
    // em dash file as the scan root itself, and asserts the
    // dash beneath the linked root is counted, so the two
    // seats stand judged apart and neither reading borrows
    // the other.
    let dir = temp_dir("linked-root");
    let real = dir.join("real");
    std::fs::create_dir_all(&real).unwrap();
    std::fs::write(real.join("note.md"), "a\u{2014}b").unwrap();
    let linked = dir.join("linked");
    std::os::unix::fs::symlink(&real, &linked).unwrap();
    let result = scan_tree(&linked);
    assert_eq!(result.status, 1);
    assert!(
        result.stdout.contains("em dash U+2014 count 1"),
        "{}",
        result.stdout
    );
    assert!(result.stdout.contains("note.md"), "{}", result.stdout);
}

// The read permission removal can only be staged
// through the Unix permission surface.
#[cfg(unix)]
#[test]
fn codepoint_scan_refuses_a_file_it_cannot_read() {
    // The root refusal pin covers a root that does not
    // stand, and the undecodable pin a read that starts and
    // fails to decode, so a read refused below the root,
    // where the walk has already gathered the file, stood
    // covered by neither, and a scanner that skipped such a
    // file silently would report a partial tree as scanned.
    // This pin stages a regular file below the root with
    // its read permission removed. It first probes its own
    // staging, because a host running the suite with
    // privilege reads through the removed permission, and
    // there the denial stands down rather than judging a
    // host difference as a scanner difference. Where the
    // denial holds, the scan must refuse the whole tree at
    // exit two, naming the staged file, with no count
    // reported over it.
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("unreadable-file");
    let file = dir.join("note.md");
    std::fs::write(&file, "a\u{2014}b").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&file).is_ok() {
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        return;
    }
    let result = scan_tree(&dir);
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(result.status, 2);
    assert!(result.stderr.contains("scan error"), "{}", result.stderr);
    assert!(result.stderr.contains("note.md"), "{}", result.stderr);
    assert!(!result.stdout.contains("count"), "{}", result.stdout);
}

// The listing permission removal can only be staged
// through the Unix permission surface.
#[cfg(unix)]
#[test]
fn codepoint_scan_refuses_a_directory_it_cannot_list() {
    // The companion seat below the root is a subdirectory
    // whose listing is refused, where the walk reaches the
    // directory and cannot read what stands inside it. This
    // pin stages that directory holding one dash file, with
    // the same probe and stand down as its companion, and
    // where the denial holds the scan must refuse the whole
    // tree at exit two, naming the staged directory, with no
    // count reported over it.
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("unlistable-dir");
    let sub = dir.join("sealed");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("note.md"), "a\u{2014}b").unwrap();
    std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read_dir(&sub).is_ok() {
        std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    let result = scan_tree(&dir);
    std::fs::set_permissions(&sub, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(result.status, 2);
    assert!(result.stderr.contains("scan error"), "{}", result.stderr);
    assert!(result.stderr.contains("sealed"), "{}", result.stderr);
    assert!(!result.stdout.contains("count"), "{}", result.stdout);
}

#[test]
fn codepoint_scan_refuses_an_extra_argument() {
    // DM-A25: the scanner read its root from the first
    // argument and never examined the rest, so a call naming
    // two clean roots scanned one and reported success for
    // the whole call. The call now refuses before any
    // scanning, at exit 2, with empty stdout.
    let first = temp_dir("extra-arg-first");
    let second = temp_dir("extra-arg-second");
    std::fs::write(first.join("clean.md"), "clean").unwrap();
    std::fs::write(second.join("clean.md"), "clean").unwrap();
    let output = Command::new(codepoint_scan_bin())
        .arg(&first)
        .arg(&second)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "scan error, unexpected extra argument after the scan root\n"
    );
    assert!(output.stdout.is_empty());
}

/// Return a writable stream whose writes fail immediately, preferring
/// /dev/full when the host provides it and falling back to an
/// anonymous pipe whose reader has already been closed.
fn dead_stream() -> std::process::Stdio {
    use std::io::Write;
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/full")
    {
        if file.write_all(b"probe").is_err() {
            return std::process::Stdio::from(file);
        }
    }
    // Portability adaptation retries pipe creation when a concurrent child
    // spawn on macOS inherits reader before FIOCLEX closes the race window.
    for _ in 0..64 {
        let (reader, mut writer) = std::io::pipe().expect("the anonymous pipe opens");
        drop(reader);
        if writer.write_all(b"probe").is_err() {
            return std::process::Stdio::from(writer);
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("writes to a closed pipe must fail")
}

#[test]
fn codepoint_scan_reports_a_failed_output_write() {
    // DM-A24: the scanner printed its report through the
    // panicking macros, so a failed write panicked. The
    // report now goes out through a checked writer, and a
    // failed write answers the scan error line at exit 2.
    // The device is opened for writing, because a read only
    // descriptor's writes are silently accepted by the
    // standard output layer and the drive would prove
    // nothing. Portability adaptation uses dead_stream so
    // hosts without /dev/full prove the same failing write
    // through a closed pipe.
    let dir = temp_dir("full-output");
    std::fs::write(dir.join("note.md"), "a\u{2014}b").unwrap();
    let dead = dead_stream();
    let output = Command::new(codepoint_scan_bin())
        .arg(&dir)
        .stdout(dead)
        .stderr(std::process::Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "scan error, the scan output could not be written\n"
    );
}

#[test]
fn codepoint_scan_extra_argument_on_dead_stderr_exits_two() {
    let dir = temp_dir("extra-arg-dead-stderr");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let status = Command::new(codepoint_scan_bin())
        .arg(&dir)
        .arg("second-root")
        .stdout(std::process::Stdio::null())
        .stderr(dead_stream())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(2));
}

#[test]
fn portability_workflow_carries_the_fleet_credential_hygiene() {
    let port_text = read(".github/workflows/portability.yml");
    assert!(port_text.contains("permissions:\n  contents: read"));
    assert!(!port_text.contains("write-all"));
    assert!(!port_text.contains("contents: write"));
    let checkouts = port_text.matches("actions/checkout@").count();
    // Mechanical consequence of P1-1 adding the Linux glibc-2.28 compatibility build job to portability.yml.
    assert_eq!(checkouts, 5);
    assert_eq!(
        port_text.matches("persist-credentials: false").count(),
        checkouts
    );
    assert!(!port_text.contains("rust-toolchain@master"));
    assert!(toolchain_pins_all_full(&port_text));
}

/// The run lines one job section carries, each command
/// read off its own run line inside that section, so a
/// judgement about one job never borrows a command another
/// job runs.
fn section_run_lines(section: &str) -> Vec<String> {
    section
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("run: ")
                .map(|command| command.trim().to_string())
        })
        .collect()
}

/// The trigger block of a workflow, the lines standing
/// between its on entry and its permissions entry.
fn trigger_block(workflow_text: &str) -> Vec<String> {
    let lines: Vec<&str> = workflow_text.lines().collect();
    let on_at = lines
        .iter()
        .position(|line| *line == "on:")
        .expect("the workflow carries a trigger block");
    let permissions_at = lines
        .iter()
        .position(|line| *line == "permissions:")
        .expect("the workflow carries a permissions block");
    lines
        .iter()
        .skip(on_at)
        .take(permissions_at - on_at)
        .map(|line| line.trim().to_string())
        .collect()
}

#[test]
fn portability_workflow_runs_the_gate_on_both_platforms() {
    // The portability workflow's own pins judged its
    // credential hygiene alone, so its trigger block, its
    // jobs' gate commands, its binding suites, and its job
    // heads all stood unread, and the workflow could lose
    // any of them with every pin green while the platforms
    // it exists to cover stopped being exercised. This pin
    // reads the workflow whole. Its trigger block names
    // both events. Each test job's section carries the four
    // gate commands as run lines. Each binding job's
    // section names both pytest files. And disablement
    // staged against one test job head and one binding job
    // head, in every spelling the parser pins assert, reads
    // the job disabled through the head reading, while the
    // standing heads read undisabled.
    let port_text = read(".github/workflows/portability.yml");
    let trigger = trigger_block(&port_text);
    assert!(trigger.iter().any(|line| line == "push:"), "{trigger:?}");
    assert!(
        trigger.iter().any(|line| line == "pull_request:"),
        "{trigger:?}"
    );
    let sections = job_sections(&port_text);
    for job in ["test-macos", "test-windows"] {
        let (_, body) = sections
            .iter()
            .find(|(name, _)| name == job)
            .unwrap_or_else(|| panic!("the portability workflow carries no {job} job"));
        let runs = section_run_lines(body);
        for command in [GATE_COMMAND, SCAN_COMMAND, FMT_COMMAND, CLIPPY_COMMAND] {
            assert!(
                runs.iter().any(|run| run == command),
                "{job} must run {command}"
            );
        }
    }
    for job in ["binding-macos", "binding-windows"] {
        let (_, body) = sections
            .iter()
            .find(|(name, _)| name == job)
            .unwrap_or_else(|| panic!("the portability workflow carries no {job} job"));
        assert!(
            body.contains("tests/test_binding_smoke.py"),
            "{job} must name the binding smoke suite"
        );
        assert!(
            body.contains("tests/test_binding_replay.py"),
            "{job} must name the binding replay suite"
        );
    }
    for (job, head) in [
        ("test-macos", "  test-macos:\n    runs-on: macos-latest"),
        (
            "binding-windows",
            "  binding-windows:\n    runs-on: windows-latest",
        ),
    ] {
        assert!(port_text.contains(head));
        assert!(!job_head_is_disabled(&port_text, job));
        let runs_on = head.rsplit('\n').next().unwrap();
        for flag in FALSE_SPELLINGS {
            let disabled = port_text.replace(
                head,
                &format!(
                    "{}\n    if: {flag}\n{runs_on}",
                    head.split('\n').next().unwrap()
                ),
            );
            assert!(
                job_head_is_disabled(&disabled, job),
                "the {job} job must read disabled under {flag}"
            );
        }
    }
}

#[test]
fn codepoint_scan_skips_every_excluded_dir_below_the_root() {
    let dir = temp_dir("excluded-dirs-all");
    for name in [
        ".git",
        "__pycache__",
        ".pytest_cache",
        ".venv",
        "venv",
        "node_modules",
        "build",
        "dist",
        "target",
    ] {
        let excluded = dir.join(name);
        std::fs::create_dir_all(&excluded).unwrap();
        std::fs::write(excluded.join("note.md"), "a\u{2014}b").unwrap();
    }
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
    let control = temp_dir("excluded-dirs-all-control");
    let inside = control.join("real-dir");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::write(inside.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&control);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

#[test]
fn codepoint_scan_skips_every_binary_suffix() {
    let dir = temp_dir("binary-suffixes-all");
    for suffix in [
        "png", "jpg", "jpeg", "gif", "ico", "webp", "pdf", "zip", "gz", "tar", "whl", "so", "dylib",
    ] {
        std::fs::write(dir.join(format!("sample.{suffix}")), "a\u{2014}b").unwrap();
    }
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
    let control = temp_dir("binary-suffixes-all-control");
    std::fs::write(control.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&control);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

// Portability adaptation gates mkfifo and Unix symlink pins to Unix.
#[cfg(unix)]
#[test]
fn codepoint_scan_completes_over_a_fifo_in_the_tree() {
    let dir = temp_dir("fifo");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let pipe_path = dir.join("planted-pipe");
    let status = Command::new("mkfifo").arg(&pipe_path).status().unwrap();
    assert!(status.success());
    let (tx, rx) = std::sync::mpsc::channel();
    let dir_clone = dir.clone();
    std::thread::spawn(move || {
        let _ = tx.send(scan_tree(&dir_clone));
    });
    let result = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the scan did not finish inside its bound");
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

// Portability adaptation gates mkfifo and Unix symlink pins to Unix.
#[cfg(unix)]
#[test]
fn codepoint_scan_completes_over_a_dangling_symlink() {
    let dir = temp_dir("dangling-symlink");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    std::os::unix::fs::symlink(dir.join("no-such-target"), dir.join("dangling.md")).unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

// Portability adaptation gates mkfifo and Unix symlink pins to Unix.
#[cfg(unix)]
#[test]
fn codepoint_scan_completes_over_a_symlink_to_a_fifo() {
    let dir = temp_dir("symlink-fifo");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    let pipe_path = dir.join("planted-pipe");
    let status = Command::new("mkfifo").arg(&pipe_path).status().unwrap();
    assert!(status.success());
    std::os::unix::fs::symlink(&pipe_path, dir.join("linked-pipe")).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let dir_clone = dir.clone();
    std::thread::spawn(move || {
        let _ = tx.send(scan_tree(&dir_clone));
    });
    let result = rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the scan did not finish inside its bound");
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
}

// Portability adaptation gates mkfifo and Unix symlink pins to Unix.
#[cfg(unix)]
#[test]
fn codepoint_scan_counts_a_dash_behind_a_symlink_to_a_regular_file() {
    let dir = temp_dir("symlink-file");
    let target = dir.join("real.md");
    std::fs::write(&target, "a\u{2014}b").unwrap();
    std::os::unix::fs::symlink(&target, dir.join("linked.md")).unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 2"));
}

// Portability adaptation gates mkfifo and Unix symlink pins to Unix.
#[cfg(unix)]
#[test]
fn codepoint_scan_does_not_follow_a_symlink_to_a_directory() {
    let outside = temp_dir("symlink-dir-outside");
    std::fs::write(outside.join("note.md"), "a\u{2014}b").unwrap();
    let dir = temp_dir("symlink-dir");
    std::fs::write(dir.join("clean.md"), "clean").unwrap();
    std::os::unix::fs::symlink(&outside, dir.join("linked-dir")).unwrap();
    let result = scan_tree(&dir);
    assert_eq!(result.status, 0, "{}", result.stderr);
    assert!(result.stdout.contains("em dash U+2014 count 0"));
    assert!(result.stdout.contains("en dash U+2013 count 0"));
    let control = temp_dir("symlink-dir-control");
    let inside = control.join("real-dir");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::write(inside.join("note.md"), "a\u{2014}b").unwrap();
    let result = scan_tree(&control);
    assert_eq!(result.status, 1);
    assert!(result.stdout.contains("em dash U+2014 count 1"));
}

fn job_sections(workflow_text: &str) -> Vec<(String, String)> {
    let mut jobs: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    let mut current_name: Option<String> = None;
    let mut current_body = String::new();
    for line in workflow_text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job_header = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().contains(' ');
        if is_job_header {
            if let Some(prev) = current_name.take() {
                jobs.push((prev, std::mem::take(&mut current_body)));
            }
            current_name = Some(line.trim().trim_end_matches(':').to_string());
        } else if current_name.is_some() {
            current_body.push_str(line);
            current_body.push('\n');
        }
    }
    if let Some(prev) = current_name {
        jobs.push((prev, current_body));
    }
    jobs
}

/// The false spellings the gate parser pins stage, the full
/// set the reader's grammar judges false.
const FALSE_SPELLINGS: [&str; 8] = [
    "false",
    "\"false\"",
    "'false'",
    "False",
    "${{ false }}",
    "${{ false}}",
    "${{false}}",
    "${{ 'false'}}",
];

/// Whether the named job's own head, the lines of its
/// section above its steps, carries an if line the false
/// grammar judges disabled. The reading stops at the steps
/// line, so a step's own if line never stands in for the
/// job's, and a job that does not stand reads undisabled
/// here and is caught by the standing assertions instead.
fn job_head_is_disabled(workflow_text: &str, job: &str) -> bool {
    let sections = job_sections(workflow_text);
    let Some((_, body)) = sections.iter().find(|(name, _)| name == job) else {
        return false;
    };
    for line in body.lines() {
        if line.trim_start().starts_with("steps:") {
            break;
        }
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix("if:") {
            if if_value_is_false(value) {
                return true;
            }
        }
    }
    false
}

fn checkout_steps_all_disable_credentials(workflow_text: &str) -> usize {
    let mut count = 0usize;
    for (_, body) in job_sections(workflow_text) {
        let mut in_checkout = false;
        let mut saw_false = false;
        for line in body.lines() {
            let trimmed = line.trim_start();
            if trimmed.starts_with("- ") {
                if in_checkout {
                    assert!(
                        saw_false,
                        "checkout step missing persist-credentials: false in:\n{body}"
                    );
                }
                in_checkout = trimmed.contains("actions/checkout@");
                saw_false = false;
                if in_checkout {
                    count += 1;
                }
            } else if in_checkout && trimmed == "persist-credentials: false" {
                saw_false = true;
            }
        }
        if in_checkout {
            assert!(
                saw_false,
                "checkout step missing persist-credentials: false in:\n{body}"
            );
        }
    }
    count
}

#[test]
fn dm26_release_packaging_metadata_and_version_parity() {
    // Mechanical consequence of v0.4.1 patch release parity advancing arvin to 0.4.1.
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.4.1");
    let cargo_toml = read("Cargo.toml");
    for required in [
        "version = \"0.4.1\"",
        "rust-version = \"1.91\"",
        "default-run = \"arvin\"",
        "readme = \"README.md\"",
        "repository = \"https://github.com/david-engelmann/arvin\"",
        "homepage = \"https://david-engelmann.github.io/arvin/\"",
        "documentation = \"https://docs.rs/arvin\"",
        "keywords = [",
        "categories = [",
        "\".github/**\"",
        "\"bindings/**\"",
        "\"python/**\"",
        "\"pyproject.toml\"",
        "\"tests/fixtures/**\"",
    ] {
        assert!(cargo_toml.contains(required), "missing {required}");
    }
    let bind_cargo = read("bindings/Cargo.toml");
    assert!(bind_cargo.contains("version = \"0.4.1\""));
    assert!(bind_cargo.contains("publish = false"));
    assert!(!root().join("bindings/pyproject.toml").exists());
    let pyproject = read("pyproject.toml");
    assert!(pyproject.contains("version = \"0.4.1\""));
    assert!(pyproject.contains("readme = \"README.md\""));
    assert!(pyproject.contains("manifest-path = \"bindings/Cargo.toml\""));
    assert!(pyproject.contains("python-source = \"python\""));
    assert!(pyproject.contains("[project.urls]"));
    let init_py = read("python/arvin/__init__.py");
    assert!(init_py.contains("__version__ = \"0.4.1\""));
    assert!(init_py.contains("\"__version__\""));
    assert!(root().join("python/arvin/py.typed").is_file());
    assert!(root().join("python/arvin/__init__.pyi").is_file());

    let ver_out = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .arg("--version")
        .output()
        .unwrap();
    assert_eq!(ver_out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&ver_out.stdout), "arvin 0.4.1\n");

    let changelog = read("CHANGELOG.md");
    assert!(changelog.contains("## 0.4.1"));
    assert!(changelog.contains("## 0.4.0"));
    assert!(changelog.contains("## 0.3.0"));
    assert!(changelog.contains("## 0.2.1"));
    assert!(changelog.contains("## 0.2.0"));
    assert!(changelog.contains("## 0.1.0"));
    let security = read("SECURITY.md");
    assert!(security.contains("0.4.x"));
    assert!(security.contains("https://github.com/david-engelmann/arvin/security/advisories/new"));
    assert!(security.contains("GitHub Security Advisories"));
}

#[test]
fn dm26_release_verify_job_runs_the_whole_gate() {
    // The dm26 hygiene pin reads the release workflow's
    // credentials and its verify script, and no pin read
    // the verify job's own steps, so the job the whole
    // release waits on could lose its gate commands, its
    // packaging check, or its binding suites, or stand
    // disabled at its head, with every pin green. This pin
    // reads the verify section through the section reader.
    // The section carries the four gate commands and the
    // packaging line as run lines and names both binding
    // pytest files. And disablement staged against the
    // verify head and the binaries head, in every spelling
    // the parser pins assert, reads the job disabled
    // through the head reading, while the standing heads
    // read undisabled.
    let rel_text = read(".github/workflows/release.yml");
    let jobs = job_sections(&rel_text);
    let (_, verify) = jobs
        .iter()
        .find(|(name, _)| name == "verify")
        .expect("the release workflow carries a verify job");
    let runs = section_run_lines(verify);
    for command in [
        GATE_COMMAND,
        SCAN_COMMAND,
        FMT_COMMAND,
        CLIPPY_COMMAND,
        "cargo package --locked -p arvin",
    ] {
        assert!(
            runs.iter().any(|run| run == command),
            "the verify job must run {command}"
        );
    }
    assert!(
        verify.contains("tests/test_binding_smoke.py"),
        "the verify job must name the binding smoke suite"
    );
    assert!(
        verify.contains("tests/test_binding_replay.py"),
        "the verify job must name the binding replay suite"
    );
    for (job, head) in [
        ("verify", "  verify:\n    runs-on: ubuntu-latest"),
        ("binaries", "  binaries:\n    needs: verify"),
    ] {
        assert!(rel_text.contains(head));
        assert!(!job_head_is_disabled(&rel_text, job));
        let first = head.split('\n').next().unwrap();
        let rest = head.rsplit('\n').next().unwrap();
        for flag in FALSE_SPELLINGS {
            let disabled = rel_text.replace(head, &format!("{first}\n    if: {flag}\n{rest}"));
            assert!(
                job_head_is_disabled(&disabled, job),
                "the {job} job must read disabled under {flag}"
            );
        }
    }
}

#[test]
fn dm26_release_workflow_carries_the_fleet_credential_hygiene() {
    let rel_text = read(".github/workflows/release.yml");
    assert!(rel_text.contains("permissions:\n  contents: read"));
    assert!(rel_text.contains("- \"v*\""));
    assert!(rel_text.contains("workflow_dispatch:"));
    assert!(!rel_text.contains("write-all"));
    assert!(!rel_text.contains("rust-toolchain@master"));
    assert!(!rel_text.contains("python3 -"));
    let checkouts = checkout_steps_all_disable_credentials(&rel_text);
    assert_eq!(checkouts, 5);
    assert!(toolchain_pins_all_full(&rel_text));

    let write_lines: Vec<&str> = rel_text
        .lines()
        .filter(|line| line.contains(": write"))
        .collect();
    assert_eq!(
        write_lines,
        vec![
            "      id-token: write",
            "      id-token: write",
            "      contents: write",
            // Mechanical consequence of obligation DM-30 adding actions/attest-build-provenance to github-release.
            "      attestations: write",
            "      id-token: write"
        ]
    );

    let jobs = job_sections(&rel_text);
    let names: Vec<&str> = jobs.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "verify",
            "binaries",
            "wheels",
            "sdist",
            "publish-crates",
            "publish-pypi",
            "github-release",
        ]
    );
    for (name, body) in &jobs {
        match name.as_str() {
            "verify" => {
                assert!(body.contains("REF_TYPE:"));
                assert!(body.contains("REF_NAME:"));
                assert!(body.contains("TAG_INPUT:"));
                assert!(body.contains("expected = f\"v{ver}\""));
                // The verify script's judgement lines stand
                // whole below, because the presences above
                // leave a dropped comparison, a dropped
                // manifest source, a loosened message, or a
                // tag guard softened into a substring all
                // passing while the parity gate stops judging
                // what it names.
                for judgement in [
                    r#"assert m is not None, "missing __version__ in python/arvin/__init__.py""#,
                    r#"assert bind_cargo["package"]["version"] == ver, "bindings/Cargo.toml version mismatch""#,
                    r#"assert pyproject["project"]["version"] == ver, "pyproject.toml version mismatch""#,
                    r#"assert m.group(1) == ver, "__init__.py __version__ mismatch""#,
                    r#"assert tag_input == expected, f"input tag {tag_input} does not match Cargo.toml {expected}""#,
                    r#"if os.environ.get("REF_TYPE") == "tag":"#,
                    r#"assert actual == expected, f"tag {actual} does not match Cargo.toml {expected}""#,
                ] {
                    assert!(
                        body.contains(judgement),
                        "verify script missing {judgement}"
                    );
                }
            }
            "binaries" => {
                assert!(body.contains("    needs: verify\n"));
                for triple in [
                    "x86_64-unknown-linux-gnu",
                    "aarch64-unknown-linux-gnu",
                    "aarch64-apple-darwin",
                    "x86_64-apple-darwin",
                    "x86_64-pc-windows-msvc",
                ] {
                    assert!(body.contains(triple), "missing {triple}");
                }
            }
            "wheels" => {
                assert!(body.contains("    needs: verify\n"));
                // The Linux legs stand pinned to the
                // ubuntu-22.04 runners, and the published
                // wheels carry the manylinux_2_34 tag, and
                // the entry pairs and the two negative
                // assertions make a reverted or dropped
                // Linux leg fail here rather than pass on
                // a substring the arm entry supplies.
                for entry in [
                    "- os: ubuntu-22.04\n            target: x86_64",
                    "- os: ubuntu-22.04-arm\n            target: aarch64",
                    "macos-latest",
                    "windows-latest",
                ] {
                    assert!(body.contains(entry), "missing {entry}");
                }
                assert!(!body.contains("ubuntu-latest"));
                assert!(!body.contains("ubuntu-24.04-arm"));
                assert!(body.contains("Verify wheel PEP 561 entries"));
            }
            "sdist" => {
                assert!(body.contains("    needs: verify\n"));
            }
            "publish-crates" | "publish-pypi" | "github-release" => {
                let (header, _) = body.split_once("\n    steps:\n").expect("steps header");
                assert!(header
                    .lines()
                    .any(|l| l == "    needs: [verify, binaries, wheels, sdist]"));
                assert!(header
                    .lines()
                    .any(|l| l == "    if: (github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')) || (github.event_name == 'workflow_dispatch' && inputs.tag != '')"));
                if name == "github-release" {
                    assert!(header.lines().any(|l| l == "      contents: write"));
                } else {
                    assert!(!body.contains("contents: write"));
                }
                if name == "github-release" {
                    // Mechanical consequence of obligation DM-30: actions/attest-build-provenance requires id-token: write.
                    assert!(header.lines().any(|l| l == "      attestations: write"));
                    assert!(header.lines().any(|l| l == "      id-token: write"));
                    assert!(!header.lines().any(|l| l == "    environment: pypi"));
                } else {
                    assert!(header.lines().any(|l| l == "      id-token: write"));
                    assert!(header.lines().any(|l| l == "    environment: pypi"));
                }
            }
            other => panic!("unexpected job {other}"),
        }
    }
}

#[test]
fn dm26_release_dispatch_and_oidc_machinery() {
    // The dispatch machinery and the crates.io OIDC route
    // stand behind no other pin, so a dropped tag input, a
    // checkout that lost the tag ref form, a missing
    // verified commit assertion, or a token seat reverted
    // to the stored secret would all pass while the
    // workflow loses the re-drive this slice builds. This
    // pin censuses those seats by count and by body.
    let rel_text = read(".github/workflows/release.yml");
    let (header, _) = rel_text
        .split_once("\njobs:\n")
        .expect("the release workflow carries a jobs header");
    assert!(header.contains("  workflow_dispatch:\n    inputs:\n      tag:\n"));
    assert!(header.contains("        required: false\n        type: string"));
    assert!(header.contains(
        "concurrency:\n  group: release-${{ inputs.tag || github.ref_name }}\n  cancel-in-progress: false"
    ));

    // Every job that checks out (verify, binaries, wheels,
    // sdist, publish-crates) takes the tag ref form at full
    // depth, so the tag commit stands in each of them.
    let ref_form = "ref: ${{ inputs.tag && format('refs/tags/{0}', inputs.tag) || github.ref }}";
    assert_eq!(rel_text.matches(ref_form).count(), 5);
    assert_eq!(rel_text.matches("fetch-depth: 0").count(), 5);

    // The four downstream jobs that check out assert the
    // checkout against the commit the verify job exported.
    assert_eq!(
        rel_text
            .matches("EXPECTED_SHA: ${{ needs.verify.outputs.commit_sha }}")
            .count(),
        4
    );
    assert_eq!(
        rel_text
            .matches("Assert checkout matches the verified commit")
            .count(),
        4
    );

    let jobs = job_sections(&rel_text);
    let (_, verify) = jobs
        .iter()
        .find(|(name, _)| name == "verify")
        .expect("the release workflow carries a verify job");
    assert!(
        verify.contains("outputs:\n      commit_sha: ${{ steps.verify_meta.outputs.commit_sha }}")
    );
    assert!(verify.contains("Assert the checked out commit is the tag commit"));
    assert!(verify.contains("id: verify_meta"));
    assert!(verify.contains("commit_sha=$(git rev-parse HEAD)"));

    // The crates publish job mints its token through the
    // pinned auth action under the trusted publisher, and
    // no stored secret seat stands anywhere in the file.
    let (_, publish_crates) = jobs
        .iter()
        .find(|(name, _)| name == "publish-crates")
        .expect("the release workflow carries a publish-crates job");
    assert!(publish_crates
        .contains("rust-lang/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9"));
    assert!(publish_crates.contains("id: auth"));
    assert!(publish_crates.contains("CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}"));
    assert!(!rel_text.contains("secrets."));

    // The two re-drive seats the dispatch route needs. The
    // PyPI job skips files the index already holds, and
    // the release job names its tag from the input.
    let (_, publish_pypi) = jobs
        .iter()
        .find(|(name, _)| name == "publish-pypi")
        .expect("the release workflow carries a publish-pypi job");
    assert!(publish_pypi.contains("skip-existing: true"));
    let (_, github_release) = jobs
        .iter()
        .find(|(name, _)| name == "github-release")
        .expect("the release workflow carries a github-release job");
    assert!(github_release.contains("tag_name: ${{ inputs.tag || github.ref_name }}"));
    assert!(github_release.contains("release-assets/SHA256SUMS.txt"));
    assert!(github_release.contains("tr -d '\\r'"));
    assert!(rel_text.contains("newline=\"\\n\""));
}

#[test]
fn dm29_workspace_scanner_isolation_and_single_binary_root() {
    let root_cargo = read("Cargo.toml");
    assert_eq!(
        root_cargo.matches("[[bin]]").count(),
        1,
        "root Cargo.toml must declare exactly one [[bin]] target so bare cargo install works"
    );
    assert!(!root_cargo.contains("name = \"codepoint_scan\""));
    assert!(root_cargo.contains("\"crates/codepoint_scan\""));
    assert!(root_cargo.contains("[package.metadata.binstall]"));

    // Mechanical consequence of v0.4.1 patch release parity advancing codepoint_scan to 0.4.1.
    let scan_cargo = read("crates/codepoint_scan/Cargo.toml");
    assert!(scan_cargo.contains("name = \"codepoint_scan\""));
    assert!(scan_cargo.contains("version = \"0.4.1\""));
    assert!(scan_cargo.contains("publish = false"));
    assert!(!root().join("src/bin/codepoint_scan.rs").exists());
    assert!(root().join("crates/codepoint_scan/src/main.rs").is_file());
}

#[test]
fn dm29_completions_cover_all_four_shells_and_refusal_edges() {
    let help = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["completions", "--help"])
        .output()
        .unwrap();
    assert_eq!(help.status.code(), Some(0));
    let help_out = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_out.contains("completions") && help_out.contains("bash"),
        "{help_out}"
    );

    for (shell, marker) in [
        ("bash", "complete -F _arvin_completions arvin"),
        ("zsh", "#compdef arvin"),
        ("fish", "complete -c arvin"),
        (
            "powershell",
            "Register-ArgumentCompleter -Native -CommandName arvin",
        ),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_arvin"))
            .args(["completions", shell])
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "shell {shell} stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains(marker),
            "shell {shell} output missing {marker}: {text}"
        );
        assert!(out.stderr.is_empty());
    }

    for bad_args in [
        &["completions"][..],
        &["completions", "tcsh"][..],
        &["completions", "bash", "extra"][..],
    ] {
        let bad = Command::new(env!("CARGO_BIN_EXE_arvin"))
            .args(bad_args)
            .output()
            .unwrap();
        assert_eq!(bad.status.code(), Some(2), "args {bad_args:?}");
        assert!(bad.stdout.is_empty(), "args {bad_args:?}");
        assert!(!bad.stderr.is_empty(), "args {bad_args:?}");
    }
    let with_state = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["--state", "ignored.json", "completions", "bash"])
        .output()
        .unwrap();
    assert_eq!(with_state.status.code(), Some(2));
    assert!(with_state.stdout.is_empty());
    let main_help = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .arg("--help")
        .output()
        .unwrap();
    assert_eq!(main_help.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&main_help.stdout).contains("completions"));
    let dd_help = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["completions", "--", "--help"])
        .output()
        .unwrap();
    assert_eq!(dd_help.status.code(), Some(2));
    assert!(dd_help.stdout.is_empty());

    let broken = Command::new(env!("CARGO_BIN_EXE_arvin"))
        .args(["completions", "bash"])
        .stdout(dead_stream())
        .stderr(std::process::Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(broken.status.code(), Some(1));
    assert!(!broken.stderr.is_empty());
}

#[cfg(unix)]
#[test]
fn dm29_install_sh_verifies_sha256_and_refuses_tampered_archives() {
    let script = root().join("install.sh");
    assert!(script.is_file());
    let syntax = Command::new("sh").arg("-n").arg(&script).status().unwrap();
    assert!(syntax.success(), "install.sh failed POSIX syntax check");

    let help = Command::new("sh")
        .arg(&script)
        .arg("--help")
        .output()
        .unwrap();
    assert_eq!(help.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage: install.sh"));

    let dir = temp_dir("install-sh-verify");
    let stage_src = dir.join("src-stage");
    let mirror = dir.join("mirror");
    let bin_dest = dir.join("bin-ok");
    let bin_bad = dir.join("bin-tampered");
    std::fs::create_dir_all(&stage_src).unwrap();
    std::fs::create_dir_all(&mirror).unwrap();

    // Mechanical consequence of v0.4.1 patch release parity advancing install.sh fixture version to 0.4.1.
    let fake_bin = stage_src.join("arvin");
    std::fs::write(&fake_bin, "#!/bin/sh\necho installed-arvin-0.4.1\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&fake_bin, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    std::fs::write(stage_src.join("LICENSE"), "MIT License\n").unwrap();
    std::fs::write(stage_src.join("README.md"), "# arvin\n").unwrap();

    let target = "x86_64-unknown-linux-gnu";
    let archive_name = format!("arvin-v0.4.1-{target}.tar.gz");
    let archive_path = mirror.join(&archive_name);
    let tar_status = Command::new("tar")
        .args(["-czf"])
        .arg(&archive_path)
        .arg("-C")
        .arg(&stage_src)
        .args(["arvin", "LICENSE", "README.md"])
        .status()
        .unwrap();
    assert!(tar_status.success(), "tar archive creation failed");

    let archive_bytes = std::fs::read(&archive_path).unwrap();
    let digest = {
        let mut h = Sha256::new();
        h.update(&archive_bytes);
        let raw = h.finalize();
        let mut s = String::with_capacity(64);
        for b in raw {
            s.push_str(&format!("{b:02x}"));
        }
        s
    };
    std::fs::write(
        mirror.join("SHA256SUMS.txt"),
        // Include Windows CRLF line ending to verify install.sh strips CR cleanly.
        format!("{digest}  *{archive_name}\r\n"),
    )
    .unwrap();

    let base_url = format!("file://{}", mirror.display());
    let ok_install = Command::new("sh")
        .arg(&script)
        .args([
            "--version",
            "0.4.1",
            "--target",
            target,
            "--base-url",
            &base_url,
            "--bin-dir",
            &bin_dest.display().to_string(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        ok_install.status.code(),
        Some(0),
        "install.sh failed: stdout={} stderr={}",
        String::from_utf8_lossy(&ok_install.stdout),
        String::from_utf8_lossy(&ok_install.stderr)
    );
    let installed_exe = bin_dest.join("arvin");
    assert!(installed_exe.is_file());
    let ran = Command::new(&installed_exe).output().unwrap();
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "installed-arvin-0.4.1\n"
    );

    // Tamper with one byte of the archive while keeping SHA256SUMS.txt unchanged:
    // install.sh must refuse the digest mismatch and leave bin-tampered absent.
    let mut tampered = archive_bytes;
    let last = tampered.len() - 1;
    tampered[last] ^= 0x5a;
    std::fs::write(&archive_path, tampered).unwrap();

    let bad_install = Command::new("sh")
        .arg(&script)
        .args([
            "--version",
            "v0.4.1",
            "--target",
            target,
            "--base-url",
            &base_url,
            "--bin-dir",
            &bin_bad.display().to_string(),
        ])
        .output()
        .unwrap();
    assert_ne!(bad_install.status.code(), Some(0));
    assert!(
        String::from_utf8_lossy(&bad_install.stderr).contains("SHA-256 mismatch"),
        "{}",
        String::from_utf8_lossy(&bad_install.stderr)
    );
    assert!(!bin_bad.join("arvin").exists());

    // Verify fallback to companion .sha256 file when SHA256SUMS.txt is absent, with HOME unset.
    std::fs::write(
        &archive_path,
        std::fs::read(mirror.join(&archive_name)).unwrap(),
    )
    .unwrap();
    // Restore valid archive bytes and test .sha256 fallback:
    let tar_restore = Command::new("tar")
        .args(["-czf"])
        .arg(&archive_path)
        .arg("-C")
        .arg(&stage_src)
        .args(["arvin", "LICENSE", "README.md"])
        .status()
        .unwrap();
    assert!(tar_restore.success());
    let valid_bytes = std::fs::read(&archive_path).unwrap();
    let valid_digest = {
        let mut h = Sha256::new();
        h.update(&valid_bytes);
        let raw = h.finalize();
        let mut s = String::with_capacity(64);
        for b in raw {
            s.push_str(&format!("{b:02x}"));
        }
        s
    };
    std::fs::remove_file(mirror.join("SHA256SUMS.txt")).unwrap();
    std::fs::write(
        mirror.join(format!("{archive_name}.sha256")),
        format!("{valid_digest}  {archive_name}\r\n"),
    )
    .unwrap();
    let bin_fallback = dir.join("bin-fallback");
    let fb_install = Command::new("sh")
        .arg(&script)
        .env_remove("HOME")
        .env_remove("CARGO_HOME")
        .args([
            "--version",
            "v0.4.1",
            "--target",
            target,
            "--base-url",
            &base_url,
            "--bin-dir",
            &bin_fallback.display().to_string(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        fb_install.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&fb_install.stderr)
    );
    assert!(bin_fallback.join("arvin").is_file());

    // Archive containing a symlink for the binary must be refused.
    let sym_stage = dir.join("sym-stage");
    std::fs::create_dir_all(&sym_stage).unwrap();
    std::os::unix::fs::symlink("/bin/sh", sym_stage.join("arvin")).unwrap();
    std::fs::write(sym_stage.join("LICENSE"), "MIT License\n").unwrap();
    assert!(Command::new("tar")
        .args(["-czf"])
        .arg(&archive_path)
        .arg("-C")
        .arg(&sym_stage)
        .args(["arvin", "LICENSE"])
        .status()
        .unwrap()
        .success());
    let sym_bytes = std::fs::read(&archive_path).unwrap();
    let sym_digest = {
        let mut h = Sha256::new();
        h.update(&sym_bytes);
        let raw = h.finalize();
        let mut s = String::with_capacity(64);
        for b in raw {
            s.push_str(&format!("{b:02x}"));
        }
        s
    };
    std::fs::write(
        mirror.join(format!("{archive_name}.sha256")),
        format!("{sym_digest}  {archive_name}\n"),
    )
    .unwrap();
    let sym_install = Command::new("sh")
        .arg(&script)
        .args([
            "--version",
            "v0.4.1",
            "--target",
            target,
            "--base-url",
            &base_url,
            "--bin-dir",
            &dir.join("bin-sym").display().to_string(),
        ])
        .output()
        .unwrap();
    assert_ne!(sym_install.status.code(), Some(0));
    assert!(!dir.join("bin-sym").join("arvin").exists());
}

#[test]
fn dm29_docs_workflow_and_mdbook_layout_carry_hygiene() {
    let docs_wf = read(".github/workflows/docs.yml");
    assert!(docs_wf.contains("permissions:\n  contents: read"));
    assert!(docs_wf.contains("  pull_request:\n"));
    assert!(!docs_wf.contains("write-all"));
    let checkouts = checkout_steps_all_disable_credentials(&docs_wf);
    assert_eq!(checkouts, 1);
    assert!(docs_wf.contains(
        "9ef07fd288ba58ff3b99d1c94e6d414d431c9a61fdb20348e5beb74b823d546b  mdbook.tar.gz"
    ));
    assert!(docs_wf.contains("mdbook build book"));
    assert!(docs_wf.contains("path: target/mdbook"));

    let write_lines: Vec<&str> = docs_wf
        .lines()
        .filter(|line| {
            line.split('#')
                .next()
                .unwrap_or("")
                .trim()
                .ends_with(": write")
        })
        .collect();
    assert_eq!(
        write_lines,
        vec!["      pages: write", "      id-token: write"]
    );
    let jobs = job_sections(&docs_wf);
    let (_, deploy) = jobs
        .iter()
        .find(|(n, _)| n == "deploy")
        .expect("docs.yml deploy job");
    assert!(deploy.contains("needs: build"));
    assert!(deploy
        .contains("if: github.event_name != 'pull_request' && github.ref == 'refs/heads/main'"));

    let book_toml = read("book/book.toml");
    assert!(book_toml.contains("build-dir = \"../target/mdbook\""));
    let summary = read("book/src/SUMMARY.md");
    for line in summary.lines() {
        if let Some((_, after)) = line.split_once("](./") {
            if let Some((rel, _)) = after.split_once(')') {
                assert!(
                    root().join("book/src").join(rel).is_file(),
                    "missing mdBook chapter book/src/{rel}"
                );
            }
        }
    }
}
