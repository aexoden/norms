# norms

norms is a set of standards for software projects, and a tool that checks
projects against them:

- [`STANDARDS.md`](STANDARDS.md) describes the standards: repository layout,
  licensing, commit messages, Git hooks, CI, dependency management, and the
  tooling for Rust, Python and TypeScript.
- The `norms` command line checks a project, and its GitHub repository, against
  those standards.
- A [Copier](https://copier.readthedocs.io/) template renders new projects that
  already follow them.

The standards are opinionated, written for the author's own projects, and still
evolving.

## Usage

### Running norms in a Project

Projects run norms through [prek](https://prek.j178.dev/), which builds it from
source at the pinned release (installing Rust first if needed). Add the hooks to
`prek.toml`, with the settings that install the commit message hook type and
keep the other hooks out of its stage, as the standards'
[Git hooks](STANDARDS.md#git-hooks) do:

```toml
default_install_hook_types = ["pre-commit", "commit-msg"]
default_stages = ["pre-commit"]

[priorities]
lock = 100
check = 200

[[repos]]
repo = "https://github.com/aexoden/norms"
rev = "vX.Y.Z"

[[repos.hooks]]
id = "norms-commit-msg"

[[repos.hooks]]
id = "norms-verify"
args = ["--deny-warnings"]
priority = "check"
```

- `norms-verify` runs `norms verify` on the whole project before each commit.
- `norms-commit-msg` checks the commit message.

Projects rendered from the template already have both. To run norms directly,
install it with Cargo:

```sh
cargo install --locked --git https://github.com/aexoden/norms --tag vX.Y.Z norms
```

### Commands

`norms verify <path>` checks the project at `<path>`:

```sh
norms verify .
norms verify --deny-warnings --json .
```

`norms github <path>` checks the GitHub repository of the checkout at `<path>`
against the [repository standards](STANDARDS.md#github-repository). It reads the
settings through the [GitHub CLI](https://cli.github.com/), so `gh` must be
installed and logged in, and most settings are readable only with admin access.
`--repo OWNER/NAME` checks another repository. Nothing runs it automatically,
since CI's token can't read the settings.

`norms commit-msg <file>` checks a commit message: the type must be lowercase,
the subject and body lines at most 72 characters (body lines holding a URL are
exempt), and a breaking change footer `BREAKING-CHANGE:`, which git reads as a
trailer, not `BREAKING CHANGE:`. It exits with 1 if the message breaks any of
these rules. With `--long-lines warn` (or `NORMS_COMMIT_MSG_LENGTH=warn`), long
lines only warn.

### Results

Each check has a stable ID, such as `cargo-toml-license`, and reports one of:

- **Failed**: a safeguard the standards require is missing or can't work, such
  as a missing file, an unparsable configuration, or a tool that never runs.
- **Warned**: the safeguard is there but differs from the standard (weaker
  settings, other flags or versions), norms can't be sure, or configuration is
  stale, such as an unneeded waiver.
- **Skipped**: the check is waived, or couldn't run, such as a GitHub setting
  the token can't read.
- **Passed**: the project meets the standard.

`norms github` fails on any setting that differs, since each setting is itself
the safeguard, except that Wikis or Projects being on, or a ruleset whose bypass
actors the token isn't shown, only warns. It skips what GitHub doesn't offer a
private repository without GitHub Pro, and the `Development` ruleset unless the
repository has a `dev` branch.

`norms verify` and `norms github` exit with 1 if any check failed, or, with
`--deny-warnings`, if any check failed or warned. `norms verify` also exits with
1 if the path isn't a directory. `norms github` exits with 2 if it couldn't
check the repository at all: the path isn't a directory, `norms.toml` is
invalid, or `gh` can't read the repository.

`--json` prints the results as JSON instead: an object with the `path`, a
`summary` of the counts, and the `results`, each with its check's `id` and
`name`, the `component` it inspected if any, its `status` and any `message`.
`norms verify` adds the `languages` and `components` it found, and
`norms github` the `repository`.

### Configuration

A project that departs from a standard records why in `norms.toml`, at the
repository root. Most projects don't need one.

```toml
[components]
exclude = ["tests/fixtures"]

[[waivers]]
check = "gitattributes-binary"
reason = "The repository holds no binary files."
```

- `[components] exclude` lists directories, relative to the root, that hold
  marker files but no real components, such as test fixtures. norms searches
  them neither for components nor for `.yml` files, though a pnpm workspace's
  packages there are still found, as pnpm finds them. Each entry is a plain
  relative path, without `.` or `..`, and one that names no directory warns.
- Each `[[waivers]]` entry names a check ID and gives a reason, which is
  required. The check is then reported as skipped, with the reason; a check that
  inspects several files or components is waived for all of them. A check may be
  waived only once, and the checks of `norms.toml` itself not at all.
- A waiver whose check passes or doesn't run warns, so waivers don't outlive
  their need.
- Waivers of `github-*` checks apply to `norms github`; the rest apply to
  `norms verify`.
- Unknown keys are errors.

### Components

norms finds a project's components by their marker files, at the root or in any
subdirectory: `Cargo.toml` (Rust), `pyproject.toml` (Python), `package.json`
(TypeScript) and `CMakeLists.txt` (C++, detected but not yet checked). Each
component's own files are checked in its directory, and repository-wide files,
such as the workflows, once.

- A marker inside a component of the same language, such as a Cargo workspace
  member or a pnpm workspace package, belongs to that component. Components of
  different languages may nest.
- The search skips hidden directories, `.gitignore`d paths, `node_modules`,
  `target`, `.venv`, and the directories `[components] exclude` lists. It
  doesn't follow symlinked directories, or symlinked markers that lead outside
  the project, and a directory it can't read warns.
- The members of a Cargo workspace are found as Cargo finds them, and the
  packages of a pnpm workspace as pnpm does. A member outside the workspace, or
  a pattern norms can't follow, warns.

Whether a component is an
[application or a library](STANDARDS.md#applications-and-libraries) decides
which standards apply to it.

## Project Template

Create a project for any combination of Rust, Python and TypeScript:

```sh
uvx copier copy https://github.com/aexoden/norms <path>
```

The template asks for the primary language, which lives at the repository root,
any secondary languages and their subdirectories, and whether the project is an
application or a library. When it's done, Copier lists the commands to run next
in the project, which generate the lock files. Give the template's full URL
rather than Copier's `gh:` shorthand: Copier records it in `.copier-answers.yml`
as `_src_path`, where Renovate looks up new template versions, and Renovate
can't follow the shorthand.

To bring a project up to date with the latest norms release, run this in the
project:

```sh
uvx copier update
```

It merges the changes between the template version recorded in
`.copier-answers.yml` and the latest one into the project's files, keeping the
project's own changes and marking conflicts where both changed the same lines.
Template versions are norms release tags (`vX.Y.Z`).

To update from 0.4.0 or earlier, when the template still ran commands of its
own, run `uvx copier update --trust --skip-tasks`. Copier's error suggests
`--trust` alone, but with that it deletes the project's lock files.

Renovate opens a pull request with the same update for each release, as a
starting point: it is never merged automatically, and usually needs finishing by
hand. Before merging it, even if its checks pass:

1. Resolve any conflicts marked in the files. They are common, since the
   template and the project's other updates change the same versions. Renovate
   lists the files in a comment, and the `renovate/artifacts` check fails.
2. Follow the upgrade steps in the release notes, which the pull request quotes,
   such as deleting a replaced configuration file.
3. Review any new answers in `.copier-answers.yml`. Renovate answers the
   template's new questions with their defaults. To answer one differently, run
   the update yourself instead.
4. Update the lock files of the manifests it changed, in each component's
   directory (`cargo update --workspace`, `uv lock` or `pnpm install`).

Push these to the pull request's branch, which Renovate then leaves alone, or
run the update yourself on a branch of your own.

The template renders an `AGENTS.md`, with a `CLAUDE.md` that imports it, which
tells AI coding agents how to run the checks and what the standards ask of a
change that no check catches, such as how to write commit messages, changelog
entries and the README. Add only what the code doesn't show, or shows only after
a long read, such as an architecture section of what is expensive to piece
together, and `copier update` merges the template's later changes around it.

The template renders only the repository's files. Once the rendered CI has
passed on a commit, configure the GitHub repository as
[GitHub Repository](STANDARDS.md#github-repository) describes, since its ruleset
waits for that CI, then check it with `norms github .`.

### Adopting norms in an Existing Project

Every commit should pass the checks in effect at it, but the rendered hooks and
CI fail until the project is fixed to pass them. So do the work in the working
tree first, then commit what the project's current checks already accept, and
switch to the new hooks and CI last. Start from a clean working tree, so that
`git diff` shows what each step changes.

1. Render the template over the project, answering its questions to match it:

   ```sh
   uvx copier copy https://github.com/aexoden/norms .
   ```

   Answer `changelog` no for a project that publishes no releases, since nothing
   flags a `CHANGELOG.md` it doesn't need. Copier leaves a `CHANGELOG.md` the
   project already has as it is, but offers to replace an `AGENTS.md` or
   `CLAUDE.md`: merge the template's sections into the project's own instead.
   Review what Copier changed, keeping the project's own changes where they
   still follow the standards. Then run the commands Copier lists, which
   generate the project's lock files, or update those it has to match the
   manifests. The rendered `.gitignore` leaves out editor and operating system
   files, which belong in each developer's global ignore file (see
   [Version Control](STANDARDS.md#version-control)), so move such entries of the
   old one there, and check `git status` for files that are no longer ignored
   before each `git add --all` below. Don't commit yet.

2. Run the formatters once. The hooks only check formatting, and the standards'
   formatters change files that passed the project's old ones: rumdl reflows
   Markdown paragraphs to fill each line, Tombi and prettier-plugin-packagejson
   reorder dependencies and `package.json` fields, and Prettier reindents JSON.
   Run those the project has, with rumdl and Tombi at the versions `prek.toml`
   pins for their hooks, since another may format differently:

   ```sh
   uvx rumdl@<version> fmt
   uvx tombi@<version> format
   cargo fmt --all
   uv run ruff format
   pnpm exec prettier --write .
   ```

3. Bring the changelog up to date, if the project keeps one. Without an
   `[Unreleased]` section, add one above the latest release, and fill it from
   the commits since the latest release tag, as
   [Changelog](STANDARDS.md#changelog) describes: written for the project's
   users, leaving out what was reverted and merging related changes, as if the
   release were being made now. A project that has released without a changelog
   starts one with a section for its latest release, since norms checks the
   manifests' versions against it.

4. Run the hooks, without installing them yet, and fix what they report,
   `norms-verify` among them, until they pass. First delete what the rendered
   files replace, rather than fixing what the hooks find in it: the old CI
   workflows, hook configuration such as a `.pre-commit-config.yaml` or a prek
   table in `pyproject.toml` or `Cargo.toml`, in subdirectories too, where prek
   would run it as a project of its own, and Renovate configuration outside the
   rendered `renovate.json`, which would otherwise silently lose to it. The
   hooks see only files Git tracks, so also mark the new files as intended to be
   added, without staging them:

   ```sh
   git add --intent-to-add --all
   prek run --all-files
   ```

   Linters' autofixes, such as `ruff check --fix`, `eslint --fix` or
   `cargo clippy --fix`, take care of many findings. Waive a check the project
   departs from on purpose in `norms.toml`, with a reason (see
   [Configuration](#configuration)). A finding that needs more than a quick fix,
   such as a new lint with many hits, may be allowed for now, as a
   [temporary allowance](STANDARDS.md#temporary-allowances): in the narrowest
   scope the tool offers, such as Rust's `#![expect(..., reason = "...")]` at
   the top of a crate or module, with an item in `TODO.md` or an issue to fix it
   and remove the allowance.

5. Commit the work so that each commit passes the checks in effect at it, and
   sign each, since the ruleset will require signed commits on `main`. First
   commit, each on its own, the changes the project's current hooks and CI
   already accept: fixes that don't need the new configuration, the formatters'
   changes where they can be told apart from the template's and the current
   checks accept them, and the changelog. Write their messages as
   [Commit Messages](STANDARDS.md#commit-messages) describes, since nothing
   checks them yet. `git stash` refuses files marked as intended to be added, so
   unmark them with `git reset` first. Stage each change with `git add -p`, or
   `git add` for a new file, then set the rest aside while running the current
   checks and committing, so that the current hooks see only what is committed,
   and don't refuse a commit while their configuration has unstaged changes:

   ```sh
   git stash push --keep-index --include-untracked
   # Run the project's current checks, then commit.
   git stash pop
   ```

   Run the old formatters before staging, so that the old hooks don't change the
   staged files and abort the commit, and the stash still applies.

   Then switch, in one commit of everything else: the rendered configuration,
   hooks and CI, the removal of what they replace, and the fixes and allowances
   only the new configuration needs, among them the formatters' other changes.
   Install the hooks first, so that they check the commit and its message. prek
   replaces pre-commit's hook scripts of the types it installs with its own.
   From prek 0.6.1 with Git 2.54 or later, it registers its other hooks in Git's
   configuration, and Git runs any other script in `.git/hooks` as well, so
   delete every one there that doesn't say it was generated by prek. With older
   versions, it writes a script for each hook, and `--force` replaces any other
   script it would otherwise keep running alongside its own. Remove old hooks of
   other types, such as a `pre-push` hook installed by pre-commit, which fails
   once its configuration is gone (`pre-commit uninstall -t pre-push`). Where a
   hook manager such as husky set `core.hooksPath`, remove it from the project
   and unset the setting (`git config --unset core.hooksPath`): from prek 0.6.1
   with Git 2.54 or later, Git keeps running its hooks alongside prek's, and
   otherwise prek installs into its directory. `--renormalize` converts files
   committed with CRLF line endings, as the rendered `.gitattributes` requires:

   ```sh
   prek install --force
   git add --all
   git add --renormalize .
   git commit
   ```

6. Push the commits to `dev`, or to a pull request, whose squash merge lands
   them as one commit, so that only the `dev` route needs the split of the
   previous step. CI tests only the last commit of a push, which is why the
   previous step checks each commit before making it. CI runs jobs the hooks
   don't, such as the oldest supported versions of a library, so where the
   switch fails, fix it in the switch commit itself (`git commit --fixup` and
   `git rebase --autosquash`) and force-push `dev`, rather than adding a fix on
   top: only the last commit's checks guard the push to `main`.

   Once the switch has passed CI, configure the GitHub repository, as above,
   replacing any branch protection or ruleset that would refuse the push to
   `main`, such as one requiring the old CI's checks or a pull request, since
   `norms github` reads only the rulesets the standards name. Check it with
   `norms github .` (which needs norms installed with Cargo, and `gh`), then
   fast-forward `main` (`git push origin dev:main`) or merge the pull request. A
   `dev` branch made just for this needs the `Development` ruleset, or deleting.

   Install the Renovate app only once the switch is on `main`, so that it finds
   the rendered `renovate.json`, or where it is already installed, close any
   onboarding pull request it opened. Other clones clean up their old hooks as
   above, and open pull requests are rebased onto the new `main`, since the old
   CI doesn't report `CI success`.

7. Fix each finding allowed for now in its own commit, which removes its
   allowance and removes or closes its item. A waiver that is no longer needed
   warns, and so does Rust's `#[expect]` once its lint no longer fires.

8. Check the dependencies for security advisories once. The standards check them
   only in `audit.yaml`, which runs on a schedule and on manual dispatch, from
   the default branch, rather than on each commit. Run its commands locally (see
   [Security Audit](STANDARDS.md#security-audit)), or dispatch it once merged.
   Fix what it reports, or, for Rust, ignore each advisory with a reason and an
   expiry, as [Dependency Policy](STANDARDS.md#dependency-policy) describes.

## Platform Support

norms is built and tested only on Linux, which includes WSL on Windows. That
covers the `norms` command line, its hooks, and the development tooling of the
projects the template renders. It may work on macOS or natively on Windows, but
nothing checks that it does, and on Windows some of what it reports names paths
with backslashes.

If you'd like to use norms on macOS or Windows,
[open an issue](https://github.com/aexoden/norms/issues), and it will get the
support and CI testing it needs.

## Versioning

norms follows [Semantic Versioning](https://semver.org/), applied to a linter as
[ESLint](https://github.com/eslint/eslint#semantic-versioning-policy) and
[Stylelint](https://stylelint.io/about/semantic-versioning/) apply it. Its
version numbers cover the `norms` command line (its commands, options, exit
codes, and the structure of its JSON output, but not the wording of a check's
`name` or `message`), the hooks, `norms.toml`, the check IDs, the template's
questions and what their answers mean, and which projects pass.

Every check currently runs by default, so:

- A major release may make a project that passed fail: through a new check that
  can fail, a stricter requirement in an existing one, a warning that becomes a
  failure, or a renamed check ID, which leaves the check's waivers behind. It
  may also change the command line, `norms.toml` or the template's questions
  incompatibly.
- A minor release may make a project fail through a bug fix, where a check
  didn't enforce what its standard says, and may add checks that only warn, as
  well as features.
- A patch release fixes bugs, and makes no project fail that passed.

A project passes when `norms verify` exits 0 without `--deny-warnings`, and its
GitHub repository when `norms github` does. A project that denies warnings, as
the standards' hook does, takes on the risk that a minor release adds one.
Removing a check isn't a breaking change, though a waiver of it then warns.
Changes to the files the template renders aren't breaking either, since
`copier update` presents them for review.

Before 1.0, as is common in Rust, a minor release (`0.X.0`) takes the place of a
major release, and a patch release takes the place of the others.

`CHANGELOG.md` marks each breaking change with **Breaking:**.

## Development

Install [prek](https://prek.j178.dev/installation/), then the hooks:

```sh
prek install
```

Rust uses [rustup](https://rustup.rs/), which installs the toolchain pinned in
`rust-toolchain.toml`. Install
[cargo-deny](https://embarkstudios.github.io/cargo-deny/#install-cargo-deny) for
the dependency policy hook, and
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov#installation) for the
test coverage hook.

`AGENTS.md` covers what contributors, AI agents among them, need beyond what the
code shows.

`TODO.md` lists the open work, most of it waiting on changes elsewhere.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE-2.0](LICENSE-APACHE-2.0) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <https://opensource.org/licenses/MIT>)

at your option.
