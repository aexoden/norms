// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 Jason Lynch <jason@aexoden.com>

//! Tests of the build script that sets `BUILD_VERSION`, which the template gives its Rust applications too.

#[expect(
    dead_code,
    reason = "the tests call only the version mapping, and run the rest as a build script"
)]
#[path = "../build.rs"]
mod build;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::process::{Command, Output};

    use super::build::version;

    fn root() -> &'static Path {
        Path::new(env!("CARGO_MANIFEST_DIR"))
    }

    /// A command that runs in `dir`, without the variables git sets for hooks, which would point it at norms' own
    /// repository, or the user's git configuration.
    fn command(program: &str, dir: &Path) -> Command {
        let vars = Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .unwrap();
        let mut command = Command::new(program);
        for var in String::from_utf8(vars.stdout).unwrap().lines() {
            command.env_remove(var);
        }
        command
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1");
        command
    }

    /// The output of `command`, which must succeed, without the final newline.
    fn stdout(command: &mut Command) -> String {
        let output: Output = command.output().unwrap();
        assert!(output.status.success(), "{command:?}: {output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .trim_end()
            .to_owned()
    }

    #[test]
    fn maps_git_describe_to_a_version() {
        for (describe, expected) in [
            (Some("v0.2.0"), "0.2.0"),
            (Some("v0.2.0-dirty"), "0.2.0-dirty"),
            (Some("v0.2.0-5-gf8a4d2b"), "0.2.0-5-gf8a4d2b"),
            (Some("v0.2.0-5-gf8a4d2b-dirty"), "0.2.0-5-gf8a4d2b-dirty"),
            (Some("f8a4d2b"), "0.1.0+gf8a4d2b"),
            (Some("f8a4d2b-dirty"), "0.1.0+gf8a4d2b-dirty"),
            (None, "0.1.0"),
        ] {
            assert_eq!(version("0.1.0", describe), expected, "{describe:?}");
        }
    }

    /// The template's build script is norms' own, below its SPDX headers.
    #[test]
    fn the_template_build_script_is_norms_own() {
        let body = |path: &Path| {
            let text = fs::read_to_string(path).unwrap();
            text.lines().skip(2).collect::<Vec<_>>().join("\n")
        };

        assert_eq!(
            body(&root().join(
                "template/{{ rust_dir }}/{% if project_type == 'application' %}build.rs{% endif %}.jinja"
            )),
            body(&root().join("build.rs")),
            "the template's build.rs must match norms' own below the SPDX headers"
        );
    }

    /// Installs a program that prints its `BUILD_VERSION` with the real Cargo, since where it keeps the tag isn't
    /// documented. The tag and the package name different versions, to tell which one is reported.
    #[test]
    fn cargo_install_from_git_reports_the_tag() {
        let dir = tempfile::tempdir().unwrap();
        let repository = dir.path().join("demo");
        // In a subdirectory, as in a project whose main language isn't Rust.
        let package = repository.join("rust");
        fs::create_dir_all(package.join("src")).unwrap();
        fs::copy(root().join("build.rs"), package.join("build.rs")).unwrap();
        for (file, text) in [
            (
                "Cargo.toml",
                "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            (
                "src/main.rs",
                "fn main() {\n    println!(\"{}\", env!(\"BUILD_VERSION\"));\n}\n",
            ),
        ] {
            fs::write(package.join(file), text).unwrap();
        }

        let git = |args: &[&str]| {
            stdout(
                command("git", &repository)
                    .args([
                        "-c",
                        "user.name=norms",
                        "-c",
                        "user.email=norms@example.com",
                    ])
                    .args(args),
            )
        };
        git(&["init", "--quiet", "--initial-branch=main"]);
        git(&["add", "--all"]);
        let release = |tag: &str| {
            git(&["commit", "--quiet", "--allow-empty", "--message=release"]);
            git(&["tag", "--annotate", "--message=release", tag]);
        };

        let installed_version = |cargo_home: &str, revision: &[&str]| {
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
            stdout(
                command(&cargo, dir.path())
                    .args(["install", "--quiet", "--debug", "--force", "--git"])
                    .arg(format!("file://{}", repository.display()))
                    .args(revision)
                    .arg("--root")
                    .arg(dir.path().join("root"))
                    // One each, as by default, since Cargo would reuse the first build for another commit.
                    .arg("--target-dir")
                    .arg(tempfile::tempdir_in(dir.path()).unwrap().path())
                    .env("CARGO_HOME", dir.path().join(cargo_home))
                    // Offline, Cargo refuses to fetch even from a local repository.
                    .env_remove("CARGO_NET_OFFLINE"),
            );
            stdout(&mut Command::new(dir.path().join("root/bin/demo")))
        };

        // For --rev, Cargo fetches every tag from a host other than GitHub, and its clone has them, so git describe
        // finds this one even from the next release.
        release("v0.2.0");
        let rev = git(&["rev-parse", "HEAD"]);
        assert_eq!(installed_version("used", &["--rev", &rev]), "0.2.0");
        git(&["commit", "--quiet", "--allow-empty", "--message=between"]);
        git(&["branch", "between"]);
        release("v0.3.0");
        for cargo_home in ["used", "new"] {
            assert_eq!(
                installed_version(cargo_home, &["--tag", "v0.3.0"]),
                "0.3.0",
                "{cargo_home}"
            );
        }

        // The tag is still in Cargo's cache, but on another commit, after the first branch and before the second.
        git(&["commit", "--quiet", "--allow-empty", "--message=later"]);
        for branch in ["between", "main"] {
            assert_eq!(
                installed_version("new", &["--branch", branch]),
                format!("0.1.0+g{}", git(&["rev-parse", "--short", branch])),
                "{branch}"
            );
        }
    }
}
