//! The check command the done-gate runs after the model edits files (T16.4).

use std::path::Path;

/// Where a check command came from, for the notice the panel shows.
#[derive(Debug, Clone, PartialEq)]
pub enum CheckSource {
    Config,
    AgentsMd,
    Detected(&'static str),
}

/// The command to run, or None when the gate is off or nothing fits.
/// Order: `configured` (Some("") or whitespace → None, gate off); else a test/check command from
/// `agents_md` (the project's AGENTS.md / CLAUDE.md text, see `from_agents_md`); else detection in `root`.
pub fn resolve(
    configured: Option<&str>,
    agents_md: Option<&str>,
    root: &Path,
) -> Option<(String, CheckSource)> {
    if let Some(configured) = configured {
        let command = configured.trim();
        return (!command.is_empty()).then(|| (command.to_owned(), CheckSource::Config));
    }
    if let Some(command) = agents_md.and_then(from_agents_md) {
        return Some((command, CheckSource::AgentsMd));
    }
    detect(root).map(|(command, source)| (command, CheckSource::Detected(source)))
}

/// A command from a markdown "Commands" table: the first table row whose first cell mentions
/// "test", "verify" or "check" (case-insensitive) and whose second cell holds one backticked
/// command, e.g. `| One test | `cargo test -p x <name>` |` is skipped because it contains `<`
/// placeholders; `| Everything | `./scripts/verify` |` is NOT picked (first cell lacks the words)
/// unless no better row exists — keep it simple: first matching row without `<`/`>` placeholders.
pub fn from_agents_md(text: &str) -> Option<String> {
    for line in text.lines().map(str::trim) {
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        let (Some(purpose), Some(cell)) = (cells.first(), cells.get(1)) else {
            continue;
        };
        let purpose = purpose.to_ascii_lowercase();
        if !["test", "verify", "check"]
            .iter()
            .any(|word| purpose.contains(word))
        {
            continue;
        }
        let Some(open) = cell.find('`') else {
            continue;
        };
        let Some(len) = cell[open + 1..].find('`') else {
            continue;
        };
        let command = cell[open + 1..open + 1 + len].trim();
        if command.is_empty() || command.contains(['<', '>']) {
            continue;
        }
        return Some(command.to_owned());
    }
    None
}

/// Detection by manifest in `root` (no recursion): Cargo.toml → "cargo test --quiet";
/// package.json whose "scripts" has "test" (and it isn't npm's default `echo "Error: no test specified" && exit 1`) → "npm test --silent";
/// pyproject.toml or pytest.ini or setup.cfg containing "[tool.pytest" / "[pytest" → "python -m pytest -q";
/// go.mod → "go test ./..."; Makefile with a line starting "test:" → "make test". First match in that order.
pub fn detect(root: &Path) -> Option<(String, &'static str)> {
    if root.join("Cargo.toml").is_file() {
        return Some(("cargo test --quiet".into(), "Cargo.toml"));
    }
    let package = std::fs::read_to_string(root.join("package.json")).unwrap_or_default();
    let script = serde_json::from_str::<serde_json::Value>(&package)
        .ok()
        .and_then(|json| json["scripts"]["test"].as_str().map(str::to_owned));
    let real = script.filter(|s| !s.trim().is_empty() && !s.contains("no test specified"));
    if real.is_some() {
        return Some(("npm test --silent".into(), "package.json"));
    }
    for file in ["pyproject.toml", "pytest.ini", "setup.cfg"] {
        let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        if text.contains("[tool.pytest") || text.contains("[pytest") {
            return Some(("python -m pytest -q".into(), file));
        }
    }
    if root.join("go.mod").is_file() {
        return Some(("go test ./...".into(), "go.mod"));
    }
    let makefile = std::fs::read_to_string(root.join("Makefile")).unwrap_or_default();
    if makefile.lines().any(|line| line.starts_with("test:")) {
        return Some(("make test".into(), "Makefile"));
    }
    None
}

impl CheckSource {
    /// The source as the notice names it.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Config => "config",
            Self::AgentsMd => "AGENTS.md",
            Self::Detected(file) => file,
        }
    }
}

/// What one run of the check command showed (the done-gate, SPEC §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckOutcome {
    Passed,
    Failed,
    /// Refused, denied or invalid: the check never ran.
    NotRun,
}

/// The Bash notes that mean the command failed; they end the output (bash.rs).
const FAILURE_NOTES: [&str; 4] = [
    "[exit code ",
    "[killed by a signal]",
    "[Timed out after",
    "[Cancelled",
];

/// Classifies a Bash result: `succeeded` is whether the call ran (not refused or denied); a
/// failure note in the last five lines means the check failed.
pub fn check_outcome(content: &str, succeeded: bool) -> CheckOutcome {
    if !succeeded {
        return CheckOutcome::NotRun;
    }
    let lines: Vec<&str> = content.lines().collect();
    let failed = lines[lines.len().saturating_sub(5)..]
        .iter()
        .any(|line| FAILURE_NOTES.iter().any(|note| line.contains(note)));
    if failed {
        CheckOutcome::Failed
    } else {
        CheckOutcome::Passed
    }
}

/// The last 60 lines of `content`, cut to at most 4000 bytes on a char boundary.
pub fn failure_tail(content: &str) -> String {
    let lines: Vec<&str> = content.lines().collect();
    let mut tail = lines[lines.len().saturating_sub(60)..].join("\n");
    if tail.len() > 4000 {
        let mut start = tail.len() - 4000;
        while !tail.is_char_boundary(start) {
            start += 1;
        }
        tail = tail[start..].to_owned();
    }
    tail
}

/// `check_outcome` for a Bash result from `run_call`. A command that exits non-zero is an error
/// result too, so `succeeded` alone would call a failed check "not run"; its failure note shows
/// that it ran.
pub fn gate_outcome(content: &str, succeeded: bool) -> CheckOutcome {
    let ran = succeeded || check_outcome(content, true) == CheckOutcome::Failed;
    check_outcome(content, ran)
}

/// Whether a model's Bash arguments name exactly `command` (trimmed).
pub fn is_check_call(arguments: &str, command: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(arguments)
        .ok()
        .and_then(|json| json["command"].as_str().map(|c| c.trim() == command))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A fresh empty directory for one test; the pid keeps parallel runs apart.
    fn project(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("praxis-check-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(dir: &Path, file: &str, text: &str) {
        std::fs::write(dir.join(file), text).unwrap();
    }

    /// This repo's own AGENTS.md Commands table, copied in shape.
    const PRAXIS_TABLE: &str = "\
## Commands

| Purpose | Command |
|---|---|
| Everything (format, lint, tests) | `./scripts/verify` |
| Coverage with floors | `./scripts/coverage` |
| One crate's tests | `cargo test -p praxis-core` |
| One test | `cargo test -p praxis-core <name>` |
| Run the agent | `cargo run -p praxis-cli -- \"<prompt>\"` |
";

    #[test]
    fn check_off_switch_wins_over_everything() {
        let dir = project("off");
        write(&dir, "Cargo.toml", "[package]\n");
        assert_eq!(resolve(Some(""), Some(PRAXIS_TABLE), &dir), None);
        assert_eq!(resolve(Some("   "), None, &dir), None);
    }

    #[test]
    fn check_configured_command_comes_first_and_is_trimmed() {
        let dir = project("config");
        write(&dir, "Cargo.toml", "[package]\n");
        assert_eq!(
            resolve(Some(" npm run lint "), Some(PRAXIS_TABLE), &dir),
            Some(("npm run lint".into(), CheckSource::Config))
        );
    }

    #[test]
    fn check_agents_md_comes_before_detection() {
        let dir = project("precedence");
        write(&dir, "Cargo.toml", "[package]\n");
        assert_eq!(
            resolve(None, Some(PRAXIS_TABLE), &dir),
            Some(("./scripts/verify".into(), CheckSource::AgentsMd))
        );
    }

    #[test]
    fn check_detection_is_the_last_resort() {
        let dir = project("detect-last");
        write(&dir, "go.mod", "module x\n");
        assert_eq!(
            resolve(None, Some("no table here"), &dir),
            Some(("go test ./...".into(), CheckSource::Detected("go.mod")))
        );
        let empty = project("detect-none");
        assert_eq!(resolve(None, None, &empty), None);
    }

    #[test]
    fn check_agents_md_picks_first_matching_row_and_skips_placeholders() {
        // `One test` has a `<name>` placeholder, so the next matching row wins.
        assert_eq!(
            from_agents_md("| One test | `cargo test -p x <name>` |\n| Tests | `make test` |"),
            Some("make test".into())
        );
        assert_eq!(
            from_agents_md(PRAXIS_TABLE),
            Some("./scripts/verify".into())
        );
    }

    #[test]
    fn check_agents_md_ignores_rows_without_keywords_or_commands() {
        assert_eq!(from_agents_md("| Run the agent | `cargo run` |"), None);
        assert_eq!(from_agents_md("| Test | no backticks |"), None);
        assert_eq!(from_agents_md("| Test | `` |"), None);
        assert_eq!(from_agents_md("no table at all\nTest `make test`"), None);
    }

    #[test]
    fn check_agents_md_matches_check_and_verify_words_too() {
        assert_eq!(
            from_agents_md("| Verify it | `./verify.sh` |"),
            Some("./verify.sh".into())
        );
        assert_eq!(
            from_agents_md("| Lint CHECK | `just check` |"),
            Some("just check".into())
        );
    }

    #[test]
    fn check_detects_cargo() {
        let dir = project("cargo");
        write(&dir, "Cargo.toml", "[package]\n");
        assert_eq!(
            detect(&dir),
            Some(("cargo test --quiet".into(), "Cargo.toml"))
        );
    }

    #[test]
    fn check_detects_npm_test_script_but_not_npm_default() {
        let dir = project("npm");
        write(&dir, "package.json", r#"{"scripts":{"test":"jest"}}"#);
        assert_eq!(
            detect(&dir),
            Some(("npm test --silent".into(), "package.json"))
        );

        let default = project("npm-default");
        write(
            &default,
            "package.json",
            r#"{"scripts":{"test":"echo \"Error: no test specified\" && exit 1"}}"#,
        );
        assert_eq!(detect(&default), None);

        let none = project("npm-none");
        write(&none, "package.json", r#"{"scripts":{"build":"tsc"}}"#);
        assert_eq!(detect(&none), None);
    }

    #[test]
    fn check_detects_pytest_from_any_of_three_files() {
        for (file, text) in [
            ("pyproject.toml", "[tool.pytest.ini_options]\n"),
            ("pytest.ini", "[pytest]\n"),
            ("setup.cfg", "[pytest]\naddopts = -q\n"),
        ] {
            let dir = project(&format!("py-{file}"));
            write(&dir, file, text);
            assert_eq!(
                detect(&dir),
                Some(("python -m pytest -q".into(), file)),
                "{file}"
            );
        }
        let plain = project("py-plain");
        write(&plain, "pyproject.toml", "[project]\nname = \"x\"\n");
        assert_eq!(detect(&plain), None);
    }

    #[test]
    fn check_detects_go_and_make() {
        let go = project("go");
        write(&go, "go.mod", "module x\n");
        assert_eq!(detect(&go), Some(("go test ./...".into(), "go.mod")));

        let make = project("make");
        write(&make, "Makefile", "build:\n\tcc x\ntest:\n\tcc test\n");
        assert_eq!(detect(&make), Some(("make test".into(), "Makefile")));

        let indented = project("make-indented");
        write(&indented, "Makefile", "  test:\n");
        assert_eq!(detect(&indented), None);
    }

    #[test]
    fn check_detection_order_is_fixed() {
        let dir = project("order");
        write(&dir, "Cargo.toml", "[package]\n");
        write(&dir, "go.mod", "module x\n");
        write(&dir, "Makefile", "test:\n");
        assert_eq!(
            detect(&dir),
            Some(("cargo test --quiet".into(), "Cargo.toml"))
        );
    }

    #[test]
    fn check_outcome_classifies_output() {
        assert_eq!(check_outcome("ok\n", true), CheckOutcome::Passed);
        assert_eq!(
            check_outcome("boom\n[exit code 1]", true),
            CheckOutcome::Failed
        );
        assert_eq!(
            check_outcome("[killed by a signal]", true),
            CheckOutcome::Failed
        );
        assert_eq!(
            check_outcome("[Timed out after 5s]", true),
            CheckOutcome::Failed
        );
        assert_eq!(check_outcome("[Cancelled]", true), CheckOutcome::Failed);
        assert_eq!(check_outcome("[exit code 1]", false), CheckOutcome::NotRun);
    }

    #[test]
    fn check_gate_outcome_counts_a_non_zero_exit_as_run() {
        // An exit code makes the result an error, but the command ran and failed.
        assert_eq!(
            gate_outcome("boom\n[exit code 1]", false),
            CheckOutcome::Failed
        );
        assert_eq!(gate_outcome("ok", false), CheckOutcome::NotRun);
        assert_eq!(gate_outcome("ok", true), CheckOutcome::Passed);
    }

    #[test]
    fn check_outcome_looks_only_at_the_last_five_lines() {
        let early = "[exit code 1]\n1\n2\n3\n4\n5\n";
        assert_eq!(check_outcome(early, true), CheckOutcome::Passed);
        assert_eq!(
            check_outcome("x\n[exit code 2]", true),
            CheckOutcome::Failed
        );
    }

    #[test]
    fn check_failure_tail_keeps_60_lines_and_4000_bytes() {
        let lines: Vec<String> = (0..100).map(|n| format!("line {n}")).collect();
        let tail = failure_tail(&lines.join("\n"));
        assert!(tail.starts_with("line 40\n"));
        assert!(tail.ends_with("line 99"));
        let long = "é".repeat(3000);
        assert!(failure_tail(&long).len() <= 4000);
    }

    #[test]
    fn check_is_check_call_matches_trimmed_command_only() {
        assert!(is_check_call(r#"{"command":" cargo test "}"#, "cargo test"));
        assert!(!is_check_call(
            r#"{"command":"cargo test -p x"}"#,
            "cargo test"
        ));
        assert!(!is_check_call("not json", "cargo test"));
        assert!(!is_check_call(r#"{"cmd":"cargo test"}"#, "cargo test"));
    }
}
