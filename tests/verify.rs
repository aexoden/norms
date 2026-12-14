// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 Jason Lynch <jason@aexoden.com>

//! Runs `norms verify` on changed copies of fixtures, to check its exit code
//! and how it reports a manifest too malformed to be a fixture.

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;
    use std::fs;
    use std::path::Path;
    use std::process::{Command, Output};

    use serde_json::Value;

    fn root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    /// Copies the directory `from` to `to`.
    fn copy_dir(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            let target = to.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_dir(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    fn verify(path: &Path, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_norms"))
            .arg("verify")
            .args(args)
            .arg(path)
            .output()
            .unwrap()
    }

    /// Writes a `norms.toml` waiving each of `checks`.
    fn waive(project: &Path, checks: &[&str]) {
        let mut waivers = String::new();
        for check in checks {
            writeln!(
                waivers,
                "[[waivers]]\ncheck = \"{check}\"\nreason = \"Test.\""
            )
            .unwrap();
        }
        fs::write(project.join("norms.toml"), waivers).unwrap();
    }

    fn stderr(output: Output) -> String {
        String::from_utf8(output.stderr).unwrap()
    }

    #[test]
    fn deny_warnings_fails_on_warnings() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("project");
        copy_dir(&root().join("tests/fixtures/rust"), &project);

        let conforming = verify(&project, &["--deny-warnings"]);
        assert!(conforming.status.success(), "{conforming:?}");

        // A waiver whose check passes only warns.
        waive(&project, &["readme-exists"]);
        let lenient = verify(&project, &[]);
        assert!(lenient.status.success(), "{lenient:?}");

        let denied = verify(&project, &["--deny-warnings"]);
        assert_eq!(denied.status.code(), Some(1));
        assert_eq!(
            stderr(denied),
            "Error: 1 warning, treated as a failure by --deny-warnings.\n"
        );

        let json = verify(&project, &["--json", "--deny-warnings"]);
        assert_eq!(json.status.code(), Some(1));
        let output: Value = serde_json::from_slice(&json.stdout).unwrap();
        assert_eq!(output.pointer("/summary/warnings").unwrap(), 1);

        waive(&project, &["readme-exists", "license-exists"]);
        assert_eq!(
            stderr(verify(&project, &["--deny-warnings"])),
            "Error: 2 warnings, treated as failures by --deny-warnings.\n"
        );

        // A failure needs no explanation of the exit code.
        fs::remove_file(project.join(".gitignore")).unwrap();
        let failed = verify(&project, &["--deny-warnings"]);
        assert_eq!(failed.status.code(), Some(1));
        assert_eq!(stderr(failed), "");
    }

    #[test]
    fn deny_warnings_ignores_waived_checks() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("project");
        copy_dir(&root().join("tests/fixtures/rust"), &project);

        // A toolchain without an exact channel warns, and a missing renovate.json fails.
        let toolchain = project.join("rust-toolchain.toml");
        let pinned = fs::read_to_string(&toolchain).unwrap();
        let unpinned: Vec<_> = pinned
            .lines()
            .map(|line| {
                if line.starts_with("channel = ") {
                    "channel = \"stable\""
                } else {
                    line
                }
            })
            .collect();
        let unpinned = format!("{}\n", unpinned.join("\n"));
        assert_ne!(unpinned, pinned);
        fs::write(&toolchain, unpinned).unwrap();
        let warned = verify(&project, &["--deny-warnings"]);
        assert_eq!(warned.status.code(), Some(1), "{warned:?}");
        waive(&project, &["rust-toolchain-toml-channel"]);
        let waived_warning = verify(&project, &["--deny-warnings"]);
        assert!(waived_warning.status.success(), "{waived_warning:?}");

        fs::remove_file(project.join("renovate.json")).unwrap();
        waive(
            &project,
            &["rust-toolchain-toml-channel", "renovate-exists"],
        );
        let waived = verify(&project, &["--deny-warnings"]);
        assert!(waived.status.success(), "{waived:?}");
    }

    /// Runs `norms verify --json` and returns the results about the file `manifest`, then the others.
    fn results_about(project: &Path, manifest: &str) -> (Vec<Value>, Vec<Value>) {
        let output: Value = serde_json::from_slice(&verify(project, &["--json"]).stdout).unwrap();
        output
            .get("results")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .cloned()
            .partition(|result| {
                result
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap()
                    .starts_with(manifest)
            })
    }

    /// The malformed manifest is written here rather than kept in the `workspace` fixture, since
    /// `cargo install --git` reads every `Cargo.toml` in the repository and prints an error for it.
    #[test]
    fn malformed_workspace_member_fails_alone() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("project");
        copy_dir(&root().join("tests/fixtures/workspace"), &project);
        let manifest = "crates/broken/Cargo.toml";
        let (absent, without) = results_about(&project, manifest);
        assert!(absent.is_empty(), "{absent:?}");

        fs::create_dir_all(project.join("crates/broken")).unwrap();
        fs::write(project.join(manifest), "[package\nname = \"broken\"\n").unwrap();
        let (about, others) = results_about(&project, manifest);

        let statuses: Vec<_> = about
            .iter()
            .map(|result| ["id", "status"].map(|key| result.get(key).and_then(Value::as_str)))
            .collect();
        assert_eq!(
            statuses,
            [
                [Some("cargo-toml-exists"), Some("pass")],
                [Some("cargo-toml-valid"), Some("fail")],
            ]
        );
        let message = about
            .last()
            .and_then(|result| result.get("message"))
            .and_then(Value::as_str)
            .unwrap();
        assert!(message.starts_with("Invalid TOML: "), "{message}");
        assert_eq!(
            others, without,
            "the other members' results must not change"
        );
    }
}
