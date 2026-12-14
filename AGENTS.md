# AGENTS.md

norms is three things in one repository:

- `STANDARDS.md`, the standards for the author's projects. norms follows them
  itself, so it is the reference for conventions here too.
- The `norms` Rust CLI: `norms verify` checks a project against the standards,
  `norms github` its GitHub repository's settings through `gh api`, and
  `norms commit-msg` a commit message. Other projects run `verify` and
  `commit-msg` as hooks from `.pre-commit-hooks.yaml`; norms runs both on itself
  as local hooks, which `tests/hooks.rs` keeps in step with the shipped ones.
- A Copier template (`copier.yaml`, `template/`) that renders new projects
  following the standards.

When changing a standard, update `STANDARDS.md`, the template and, where
relevant, the checks in `src/checks/` together. `README.md` documents using the
CLI (its commands, results, exit codes, `norms.toml` and component detection),
so update it with any change to those.

This file holds only what the code doesn't show, or shows only after a long
read. Keep it that way: add what would otherwise cost an agent a mistake or a
long search, not a description of what the code does.

## Checks

Every check is a prek hook (`prek.toml`), and CI runs the same checks, besides
rendering and checking the template. Run each once:

- While working, run only what the change touches, such as `cargo test <name>`,
  or one hook as configured with `prek run <hook-id> --all-files`.
- `git commit` runs the hooks, the full test suite included. Don't run them
  separately first. After a failed commit, rerun only the failing hook with
  `prek run <hook-id> --all-files` until it passes, then commit again.
- To check without committing, or a commit made with hooks skipped (as in a
  rebase), run `prek run --all-files`.
- The hooks check formatting without fixing it. After editing Markdown, reflow
  it with `uvx rumdl@<version> fmt`, and format TOML with
  `uvx tombi@<version> format`, at the versions `prek.toml` pins. Where rumdl
  can't reflow a paragraph because a line would start with `1.`, reword it.
- `cargo run -- verify --deny-warnings <path>` runs this checkout's norms on a
  project, and `cargo run -- github .` checks norms' own GitHub settings.

To render the template locally, as the CI `template` job does:

```sh
uvx copier copy --defaults --vcs-ref HEAD \
  --data project_name=demo-project --data "description=A demo." \
  --data primary_language=rust . /tmp/demo
# In /tmp/demo, run the commands Copier's message gives, then:
git -C /tmp/demo add --all
(cd /tmp/demo && PREK_SKIP=norms-verify prek run --all-files)
cargo run -- verify --deny-warnings /tmp/demo
```

- `--vcs-ref HEAD` renders the last commit with any uncommitted changes,
  untracked files included.
- The render's `norms-verify` hook would build the released norms the template
  pins, so it is skipped for this checkout's. In a release commit the pinned tag
  doesn't exist yet, so the render's hooks fail to install; CI runs them from a
  copy of the config pointing at this checkout (the `sed` step in `ci.yaml`).
- CI also validates the render's config with the prek its `minimum_prek_version`
  names, runs `norms verify --deny-warnings`, so a render must have no failures
  or warnings, and checks the versions its applications report against
  `git describe`.

## Architecture

- Checks read files through `ProjectContext` (`context.rs`), which parses each
  at most once and returns a `ConfigStatus`, never by themselves. A component's
  own files are in its `ComponentContext`.
- The serde models in `config/` hold only the fields checks inspect, with
  `#[serde(default)]`, except `norms.toml`'s, which denies unknown fields.
- A new check is registered explicitly in `checks/runner.rs`.
- `report.must` records a check whose issue is a failure, `report.should` one
  whose issue is a warning, and `report.check` one whose issues differ; the
  Severity section of `report.rs` gives the rule for choosing.
- Every check has a stable kebab-case ID, subject then property
  (`cargo-toml-license`), which waivers name. Don't rename one a release has
  shipped: that is a breaking change. `norms github`'s IDs start with `github-`,
  which is how each command applies only its own waivers.
- The members of a Cargo workspace and the packages of a pnpm workspace aren't
  components: their results belong to the workspace's component and name the
  member's manifest.
- Only a project at the top of its repository has release tags (`git.rs`), so
  the fixtures don't see norms' own.

## Tests

`tests/fixtures.rs` runs `norms verify --json` on each project in
`tests/fixtures/` and compares the result with `tests/snapshots/<name>.txt`.

- When a change in findings is intended, rerun with `NORMS_BLESS=1`, review
  `git diff tests/snapshots`, and commit the snapshots with the change.
- A fix or new check that depends on a project's layout gets a fixture. Read
  `tests/README.md` first, to find the fixture that already covers the area, and
  update it in the same commit.
- When the template changes in a way the checks see, re-render the language
  fixtures with `NORMS_RENDER=1 cargo test --test fixtures`.
- Fixtures are kept exactly as written: the hooks skip them and `REUSE.toml`
  covers them, so one may be deliberately broken or lack headers. A `Cargo.toml`
  must still parse, since `cargo install --git` reads every one in the
  repository and prints an error for each it can't; write a malformed one in a
  test.

## Template

- `versions.yaml` holds every version the template pins. Each entry's
  `# renovate:` comment feeds the regex managers in `renovate.json`, so keep
  that format when adding one.
- `tests/versions.rs` fails unless each action `versions.yaml` pins is pinned
  identically in `.github/workflows/`, so every template action must also be
  used by norms' own workflows.
- `src/config/rumdl.rs` and `RUMDL_CONFIGS` in `src/detection.rs` follow how
  rumdl reads its configuration (the files it looks for, `[global]` against the
  top level, rule names in any case, option names in either case, `exclude` as
  gitignore patterns), which nothing checks against rumdl itself. When
  `hook_rumdl` moves to another minor release, check rumdl's changelog for
  changes to these or to the defaults of MD004, MD013 and MD024.
- `template/AGENTS.md.jinja` tells agents in a rendered project how to run the
  checks and what the standards ask of a change that no check catches. When
  changing a standard it covers, update it too, and keep out of it what the
  code, configuration or checks readily show.

## Commits and Documentation

- Commits follow Conventional Commits, with the types `prek.toml` allows.
  Subjects are lowercase imperative, ideally within 50 characters and never over
  72. A commit that adds a `**Breaking:**` changelog entry, or makes an entry
  breaking, adds `!` before the colon (`feat!: ...`).
- Source files start with SPDX headers in the form existing files use, with the
  year the file was created; Markdown and files without comments are covered by
  `REUSE.toml`.
- `TODO.md` lists the open work. When a change finishes an entry, or changes
  what it waits on, update or remove the entry in the same commit.
- `CHANGELOG.md` follows the Changelog section of `STANDARDS.md`. A change that
  users of norms or the template would notice gets an entry under `Unreleased`
  in the commit that makes it; a breaking one, by Versioning in `README.md`,
  starts with `**Breaking:**`.

At a release, in one commit:

- Check `Unreleased` against the commits since the last tag for anything it
  missed.
- Rename it to the new version with the date, add an empty `Unreleased` above
  it, and update the link definitions: the new version compares the previous tag
  with the new one, and `Unreleased` the new tag with `HEAD`.
- Set `version` in `Cargo.toml` to the new version, and run `cargo check` to
  update `Cargo.lock` (`norms verify` fails until it matches the release).
- Set `hook_norms` in `versions.yaml` to the new tag, so that projects rendered
  from the release run its hooks (`tests/versions.rs` fails until it matches the
  latest release in `CHANGELOG.md`).
- Re-render the language fixtures, bringing in the versions Renovate has updated
  since the last render: `NORMS_RENDER=1 cargo test --test fixtures`, with
  `NORMS_BLESS=1` too if the snapshots change.
