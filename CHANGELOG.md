# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/2.0.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.1] - 2026-12-14

norms 0.4.1 lets the hosted Renovate app update projects from the template,
which no longer needs `--trust`, starting with the release after this one.
Update to this one yourself, with `uvx copier update --trust --skip-tasks`, as
its entry under Changed describes. Projects that deny warnings, as the
standards' hook does, should expect one new warning, for a
`check-merge-conflict` hook without `--assume-in-merge`, which that update adds.
`STANDARDS.md` also follows the rumdl 0.4 update, after which a project with an
MkDocs or Zensical site needs to reformat its pages.

### Added

- Warn when the `check-merge-conflict` hook doesn't pass `--assume-in-merge`
  (`prek-merge-conflict-assume-in-merge`), as `STANDARDS.md` now asks. Without
  it, the hook passes unless a merge is in progress, so CI could pass on
  conflict markers that `copier update` left in a file no other hook parses,
  such as `.gitignore`. `copier update` brings the argument in; a project not
  rendered from the template adds it in `prek.toml`.

### Changed

- The template no longer runs commands of its own, so `copier copy` and
  `copier update` don't need `--trust`. Instead, Copier lists the commands that
  generate or update the lock files, and after `copier copy` the one that
  reflows the Markdown. To update from 0.4.0 or earlier, run
  `uvx copier update --trust --skip-tasks`. Copier's own error suggests
  `--trust` alone, as does a 0.4.0 project's `AGENTS.md`, but that runs the old
  version's tasks and then deletes the project's lock files, as if the template
  had dropped them.
- `STANDARDS.md` says that a person reviews each template update, which the
  shared Renovate preset never merges automatically, and that the hosted
  Renovate app can't update from a template that needs `--trust`.
- `STANDARDS.md` says to leave rumdl's `flavor` unset. rumdl 0.4, which the
  template now pins, then lints the pages of an MkDocs or Zensical site with its
  `mkdocs` flavor, which indents nested lists by four spaces and wraps the text
  of admonitions. A project with such a site runs `uvx rumdl@<version> fmt` when
  it moves to rumdl 0.4, and fixes by hand what that leaves.

### Fixed

- Let Renovate update projects from the template. The hosted app can't pass
  `--trust`, so its pull requests failed with "Template uses potentially unsafe
  feature: tasks" and changed nothing but a comment in `.copier-answers.yml`.
  Its pull request for this release still fails that way, since the version the
  project comes from has tasks, so make this update yourself, as above. Later
  ones work, and `README.md` and the template's `AGENTS.md` say how to finish
  them before merging.
- Name the package in the `cargo install` command in `README.md`. Without it,
  Cargo refused to choose between norms and the test fixtures' packages.
- Installing norms with `cargo install --git` no longer prints an "unclosed
  table" error, which came from a deliberately malformed test fixture.
- norms, and the template's Rust applications, report a release's version, such
  as `0.4.1`, when installed with `cargo install --git` and `--tag`. They
  reported `0.4.0+g883d2ce`, since Cargo builds in a clone without the tag; the
  build script now looks for the tag in Cargo's cache. `copier update` brings
  the change in.

## [0.4.0] - 2026-12-09

norms 0.4.0 replaces markdownlint-cli2 with rumdl, which also formats Markdown,
filling each paragraph's lines up to 80 columns. The change is breaking: six
check IDs are renamed, so rename their waivers, and projects reflow their
Markdown with `uvx rumdl@<version> fmt`, as its entry describes. Projects that
deny warnings, as the standards' hook does, should also expect new warnings for
a Copier `gh:` shorthand in `_src_path`, for `FORCE_COLOR` reaching pytest or
vitest, and for a changelog without an `[Unreleased]` section. A fix to the
`Cargo.toml` and `package.json` version checks, listed under Fixed, may also
find a release heading they used to miss. `STANDARDS.md` also follows the prek
0.6, cargo-deny 0.22.1 and pnpm 12.26 updates. The template now renders an
`AGENTS.md` for AI coding agents, colors its Python and TypeScript CI output,
and no longer requires setup-uv checksums. Rendering the template again with
`copier update` brings these in.

### Added

- Warn when a Copier answers file gives `_src_path` with Copier's `gh:` or `gl:`
  shorthand (`copier-answers-src-path`), as `STANDARDS.md` now forbids, since
  Renovate can't look up template updates with it. The warning names the full
  URL to use instead.
- Warn when `FORCE_COLOR` reaches the tests that a CI step runs with pytest
  (`python-ci-pytest-color`) or vitest (`typescript-ci-vitest-color`) itself,
  rather than through a script such as `pnpm test`. The value comes from the
  workflow's, job's or step's `env`, from an earlier step's `$GITHUB_ENV`, or
  from the step's script. Output the tests compare, such as `argparse`'s help on
  Python 3.14 or later, then gains escape codes in CI alone. pytest takes
  `--color=yes` instead; vitest has no such option.
- Warn when `CHANGELOG.md` doesn't start with an `[Unreleased]` section
  (`changelog-unreleased`), which `STANDARDS.md` has always required, such as in
  a changelog written only at releases. Projects that deny warnings, as the
  standards' hook does, fail on it until they add the section, as `STANDARDS.md`
  now describes.
- The template renders an `AGENTS.md`, with a `CLAUDE.md` that imports it,
  telling AI coding agents how to run the checks and what the standards ask of a
  change that no check catches, such as how to write commit messages, changelog
  entries and the README. `STANDARDS.md` now recommends one for every project,
  holding only what the code doesn't show, or shows only after a long read,
  though nothing checks for it. `copier update` brings both files in; a project
  that already has them should merge the template's sections into its own.

### Changed

- **Breaking:** Markdown is checked by rumdl rather than markdownlint-cli2, and
  paragraphs must fill each line up to 80 columns, as rumdl's MD013 reflows them
  in `normalize` mode, so `uvx rumdl@<version> fmt` formats Markdown as Tombi
  formats TOML. The template renders a `.rumdl.toml`, a `rumdl-check` hook from
  `rvben/rumdl-pre-commit`, and a `rumdl` CI job running the `rvben/rumdl`
  action at the version in a `RUMDL_VERSION` variable, which must match the
  hook's. The checks `rumdl-exists`, `rumdl-valid`, `rumdl-rules`,
  `rumdl-settings`, `prek-rumdl` and `ci-rumdl` replace
  `markdownlint-cli2-exists`, `markdownlint-cli2-valid`,
  `markdownlint-cli2-rules`, `markdownlint-cli2-settings`, `prek-markdownlint`
  and `ci-markdownlint`, so rename any waivers of those. To upgrade, run
  `copier update`, delete `.markdownlint-cli2.jsonc` and any other markdownlint
  configuration, which rumdl reads in place of its own, and run
  `uvx rumdl@<version> fmt` to reflow the project's Markdown. Copier runs rumdl
  on the rendered `README.md` and `AGENTS.md`, and the `.prettierignore` of a
  TypeScript component lists `*.md`, so that Prettier leaves Markdown to rumdl.
- `STANDARDS.md` has a section on Operating Systems in CI. A project that
  supports macOS or Windows names every operating system it supports in a
  Platform Support section of its README, and only the CI jobs whose results can
  differ between them run over a matrix of those: the tests, always, and clippy,
  mypy and basedpyright when the code or its dependencies differ by platform.
  Formatting, lock file, Ruff, ESLint, `tsc` and the other jobs stay on Linux.
  Matrix jobs set `fail-fast: false` and run their steps in bash.
- The template's Python and TypeScript CI jobs color their output: the jobs that
  don't run tests set `FORCE_COLOR`, the mypy step also sets `TERM`, and pytest
  runs with `--color=yes`. The test jobs don't set `FORCE_COLOR`, since the
  tests would inherit it, and output they compare, such as `argparse`'s help,
  would gain escape codes in CI alone. `STANDARDS.md` now describes this, and
  `copier update` brings it in. `STANDARDS.md` also says that Python jobs leave
  `PYTHONUNBUFFERED` unset, since pytest and mypy flush their own output, and
  that a step running a long script of the project's own should set it.
- `STANDARDS.md` says more about writing the changelog: entries are written for
  the project's users, and `[Unreleased]` reads as if written at the release, so
  a later change updates or drops an entry still there rather than adding
  another. It also says how a changelog without an `[Unreleased]` section
  catches up, and the README's steps for adopting norms include that. The README
  standard now says what a README holds: what users need to know about the
  project as it is, not how it works inside or how it got there.
- The README's steps for adopting norms in an existing project keep every commit
  passing the checks in effect at it. They fix the project in the working tree
  first, running the hooks without installing them, then commit what the
  project's current checks already accept, and switch to the new hooks and CI in
  a last commit. A finding that needs more than a quick fix may be allowed for
  now, with an item to fix it later. The GitHub repository is configured only
  once the switch has passed CI, as the message after rendering the template now
  also says, since the ruleset waits for that CI. The steps also cover old hook
  managers, including the hook scripts that keep running alongside prek's once
  prek 0.6.1 registers its hooks in Git's configuration, Renovate configuration
  elsewhere, line endings and signing.
- `STANDARDS.md` describes temporary allowances, for a finding that needs more
  than a quick fix, such as a newly enabled lint with many hits. An allowance
  covers only those findings, in the narrowest scope the tool offers, says it is
  temporary, and has an item in the project's open work that goes with it. The
  template's `AGENTS.md` tells agents to ask before adding one, as for a waiver,
  and to remove it with its item. `copier update` brings that in.
- The template's `astral-sh/setup-uv` steps no longer set
  `require-checksums: true`, and `STANDARDS.md` now advises against it. setup-uv
  still checks uv's checksum, taking it from Astral's `astral-sh/versions` for a
  uv newer than its own release, which the option rejects. Since setup-uv
  releases trail uv's, almost every Renovate update of uv failed CI with it.
  `copier update` removes it.
- `STANDARDS.md` says that the hooks are configured only in the root
  `prek.toml`. prek, since 0.6.0, also reads them from `[tool.prek]` in
  `pyproject.toml` and from `[package.metadata.prek]` or
  `[workspace.metadata.prek]` in `Cargo.toml`, which it ignores at the root but
  which make a subdirectory a project with hooks of its own.
- `STANDARDS.md`'s Security Audit section says that since cargo-deny 0.22.1,
  which the template's `cargo-deny-action` now runs, the daily audit fails on an
  ignored advisory once every dependent can update to a patched,
  semver-compatible version, so update the crate rather than wait for the
  ignore's `expiry`.
- `STANDARDS.md` says that since pnpm 12.26, which the template now pins,
  `minimumReleaseAge` also holds back the Node.js that `devEngines` pins,
  counting from the end of its release day, so a Renovate update of Node.js
  shows an artifact error for about a day, which the template's `AGENTS.md`
  tells agents to wait out. To take a Node.js security release early, add
  `node@version` to `minimumReleaseAgeExclude`.

### Fixed

- A `description` longer than 80 characters no longer leaves the rendered
  `README.md` failing the Markdown check.
- The `Cargo.toml` and `package.json` version checks no longer take a release
  heading in a fenced code block of `CHANGELOG.md` for the latest release, and
  no longer miss one indented by up to three spaces or closed with `#`s.
- Rendering the template over a project that already has a `CHANGELOG.md` leaves
  its changelog as it is, rather than offering to replace it with the template's
  empty one, and `copier update` no longer merges changes to the template's copy
  into it.
- `README.md` and `copier.yaml` give the template as
  `https://github.com/aexoden/norms` rather than `gh:aexoden/norms`. Copier
  records the source in `.copier-answers.yml` as `_src_path`, and Renovate,
  which passes it to Git as it is, can't follow the `gh:` shorthand, so it never
  proposed template updates. In a project rendered with the shorthand, set
  `_src_path` in `.copier-answers.yml` to `https://github.com/aexoden/norms`.

## [0.3.1] - 2026-11-25

norms 0.3.1 follows the zizmor-action 0.9, setup-uv 10.4 and cargo-deny 0.22
updates. It adds three warnings, which projects that deny warnings, as the
standards' hook does, should expect: one for pnpm's
`minimumReleaseAgeExcludePrune`, one for the zizmor hook's `--strict-collection`
and one for zizmor-action's `strict-collection`. The template sets all three,
and its setup-uv steps now require checksums. Rendering the template again with
`copier update` brings them in.

### Added

- Warn unless `pnpm-workspace.yaml` sets `minimumReleaseAgeExcludePrune: true`
  (`pnpm-workspace-minimum-release-age-exclude-prune`), so that pnpm drops an
  exemption from the release age, such as the one Renovate adds for a security
  fix, once the lock file no longer uses that version. The template sets it.
- Warn unless the zizmor hook passes `--strict-collection`
  (`prek-zizmor-strict-collection`) and `zizmorcore/zizmor-action` sets
  `strict-collection: true` (`ci-zizmor-strict-collection`), as the standards
  now require, so that zizmor fails on a workflow or action it can't parse
  rather than skipping it with a warning. The template sets both.

### Changed

- The template's `astral-sh/setup-uv` steps, which pin uv, set
  `require-checksums: true`, as `STANDARDS.md` now requires, so that setup-uv
  fails rather than install a uv whose checksum it doesn't know. A Renovate
  update of uv may then fail until a setup-uv release knows its checksum.
- `STANDARDS.md`'s Security Audit section says that `audit.yaml`'s cargo-deny,
  since 0.22, reports an unmaintained crate only when the project depends on it
  directly, and that the template's `deny.toml` leaves that default rather than
  setting `[advisories] unmaintained = "all"`.

### Fixed

- `STANDARDS.md`'s Urgent Updates section says that Renovate exempts the new
  version of a pnpm package in a vulnerability alert pull request itself, adding
  it to `minimumReleaseAgeExclude`, rather than leaving it to be exempted by
  hand as uv and Cargo packages are.

## [0.3.0] - 2026-11-20

norms 0.3.0 moves the hooks from pre-commit to prek, adds `norms github` to
check a repository's GitHub settings, and adds many checks. Projects that passed
0.2.0 should expect findings from its breaking changes, each listed first in its
section with how to upgrade, and from a few fixes, listed under Fixed, to checks
that let through what their standard forbids. The largest changes are moving to
prek, with the hook checks renamed (rename their waivers), and running norms
itself: the `norms-verify` and `norms-commit-msg` hooks and a CI job, which the
template now adds. Projects also need a `SECURITY.md`, a gate job named
`CI success`, manifest versions matching the latest release and basedpyright for
Python, and with `--deny-warnings`, as the standards' hook runs, Clippy's
restriction lints for Rust. Rendering the template again with `copier update`
brings in most of what the checks expect.

### Added

- **Breaking:** Fail when `ci.yaml`'s gate job isn't named `CI success`
  (`ci-gate-name`), the check branch protection requires: GitHub shows a job's
  check by its `name`, so the required check would never report. Set
  `name: CI success`.
- **Breaking:** Fail when a project has no `SECURITY.md` at its root
  (`security-md-exists`). The template adds one, which asks for vulnerabilities
  to be reported through the repository's private vulnerability reporting and
  says that only the latest release (or, without releases, `main`) gets fixes.
  Add the one the template renders.
- **Breaking:** Check that projects run norms: the `norms-commit-msg` and
  `norms-verify` hooks, the latter with `--deny-warnings`, a CI job running
  `norms verify` with the whole history, and a CI step running the commit
  message hooks (`prek run --stage commit-msg`). The template adds the hooks and
  a `norms-verify` CI job that runs them as pinned, checking the message of the
  commit CI tests, rejecting autosquash and merge subjects and only warning
  about long lines, and caching prek's hook environments so that it builds norms
  only when prek or `prek.toml` changes. Add them as the template does.
- **Breaking:** Check that every `Cargo.toml` and `package.json`, those of Cargo
  workspace members and pnpm workspace packages included, carries the
  repository's one version: that of the latest release in `CHANGELOG.md` (or,
  without one, the latest release tag), or `0.0.0` before the first release, at
  which the template now starts Rust packages as it did TypeScript ones. Set
  `version` to it, and change it in the commit that makes each release.
- **Breaking:** Check the packages of a TypeScript component's pnpm workspace,
  those its `pnpm-workspace.yaml`'s `packages` patterns match, as the
  component's own `package.json` is checked: each must parse, carry the
  release's version, use ESM, be private, pin its dependencies exactly, and
  leave out Corepack's `packageManager`. Fix or waive what each package reports.
- **Breaking:** Settle the Clippy restriction lints in `STANDARDS.md`, and warn
  when a package, or a member of its workspace, leaves out any of them
  (`clippy-restriction-lints`). Set each, as the template does. Setting one to
  `allow` is accepted as a deliberate choice.
- **Breaking:** Type check Python with basedpyright beside mypy: the template
  adds it to the `dev` group, sets `typeCheckingMode = "recommended"` in
  `[tool.basedpyright]`, and runs `uv run basedpyright` in a `basedpyright` hook
  and CI job. Check the hook and the CI step, and warn when
  `[tool.basedpyright]` doesn't set that mode or a `pyrightconfig.json` takes
  its place, sets `failOnWarnings = false`, or turns a rule off (`false`,
  `"none"`, `"information"` or `"hint"`) without a comment on its line saying
  why (`basedpyright-rule-reasons`). Add them as the template does, and fix or
  turn off, with a comment such as
  `reportAny = false  # The JSON API returns Any.`, what basedpyright reports.
- Warn when a hook that runs before each commit isn't in its priority group
  (`prek-priorities`): the lock file hooks in `priority = "lock"`, the builtin
  hooks and `reuse` in none, and the rest in `priority = "check"`. Otherwise a
  hook runs alongside hooks it shouldn't, such as `reuse` while others create
  caches, and fails only now and then. Set the priorities the template does.
- Warn when a package in a Python library's `src/` has no `py.typed` marker
  (`python-py-typed`), without which type checkers ignore the library's
  annotations, or when a published library doesn't list the `Typing :: Typed`
  classifier (`pyproject-typed-classifier`), as the standards require. Add them,
  as the template does.
- Warn when `audit.yaml` runs `uv audit` without `--locked` (`python-audit-uv`),
  which relocks a stale `uv.lock` rather than failing, and audits versions that
  aren't committed. Run `uv audit --locked`, as the template does.
- Warn when a tsconfig doesn't set `"noEmit": true` (`tsconfig-no-emit`), as the
  standards require: without it, the `build` script's `tsc -b` writes JavaScript
  beside the sources. Set it in `tsconfig.app.json` and `tsconfig.node.json`, as
  the template does.
- Warn when the repository has a `.github/dependabot.yml` or
  `.github/dependabot.yaml` (`dependabot-absent`), which has Dependabot open
  version update pull requests beside Renovate's. Remove it.
- Warn when the `pnpm-lock` or `pnpm-peer-dependencies` hook of a TypeScript
  component in a subdirectory runs pnpm with `--dir` rather than through
  `exec pnpm` (`typescript-prek-pinned-pnpm`). pnpm switches to the version
  `devEngines` pins only in the directory it starts in, so the hook ran
  whichever pnpm was installed. Write
  `pnpm --dir <path> exec pnpm install --frozen-lockfile`, as the template does.
- Warn when a hook that should only check rewrites files: a `tombi-format` hook
  without `--check` (`prek-tombi`), or a lock file hook that updates a stale
  lock file rather than failing on it, a `cargo-lock` hook without
  `cargo update --workspace --locked` (`rust-prek-cargo-lock`), a `uv-lock` hook
  without `uv lock --check` (`python-prek-uv-lock`) or a `pnpm-lock` hook
  without `pnpm install --frozen-lockfile` (`typescript-prek-pnpm-lock`). Add
  the flags, as the template does.
- Warn when `pyproject.toml` has Ruff ignore a rule beyond the template's, in
  `ignore` or `per-file-ignores`, without a comment on the rule's line saying
  why (`ruff-lint-ignore-reasons`), as the standards require. Add one, as in
  `"line-contains-todo",  # Tracked in issues instead.`
- Warn when a `package.json` depends on `eslint-plugin-prettier`
  (`package-json-no-eslint-plugin-prettier`), which runs Prettier again inside
  ESLint. Remove it and its import from `eslint.config.ts`.
- Warn when a CI job that installs Rust with
  `actions-rust-lang/setup-rust-toolchain` adds a `Swatinem/rust-cache` step
  (`rust-ci-separate-cache`), which setup-rust-toolchain already runs. Remove
  the step.
- Warn when a language hook runs its tool through Devbox (`devbox run`) or a
  shell (`bash -c "cd web && ..."`) (`rust-prek-local-hooks`,
  `python-prek-local-hooks`, `typescript-prek-local-hooks`). Run the tool
  directly, reaching a component in a subdirectory with `--manifest-path`,
  `uv --directory` or `pnpm --dir`, as the template does.
- Warn when `deny.toml` ignores an advisory that never expires
  (`deny-toml-ignore-expiry`): give it an `expiry`, a date or a duration from
  the advisory's publication such as `"P90D"`, or set a default with
  `[advisories] ignore-expiry`. Both need cargo-deny 0.21.0 or later.
- The template's `uv-lock` job and `uv audit` job set `enable-cache: false`, and
  norms warns on a job that runs only `uv lock` or `uv audit` with setup-uv's
  cache on (`python-ci-uv-cache`). setup-uv shares one cache among all jobs on
  the same Python version, in every workflow, so such a job, finishing first,
  saved it without the packages the others install. Add `enable-cache: false` to
  the `astral-sh/setup-uv` step of those jobs.
- Set Cargo's own `pedantic` lint group, new in Rust 1.100, to `warn` in the
  template's `[lints.cargo]`, and warn when a package doesn't (`cargo-lints`).
  Add the table as the template does, or inherit it from
  `[workspace.lints.cargo]`.
- Add `norms github <path>`, which checks the GitHub repository's rulesets and
  settings against `STANDARDS.md`'s GitHub Repository section, reading them
  through the GitHub CLI (`gh`). Its checks' IDs start with `github-`, and
  `norms.toml` waives them as it does the others; `norms verify` ignores those
  waivers.
- `copier copy` points to the section of `STANDARDS.md` on configuring the new
  project's GitHub repository, which the template can't do.
- Add `--long-lines warn` to `norms commit-msg`, also set by
  `NORMS_COMMIT_MSG_LENGTH=warn`, which reports lines over 72 characters without
  failing, for checking a commit that has already been made. A type not in
  lowercase still fails.
- The template's builds report the version `git describe` gives, such as
  `0.2.0-5-gf8a4d2b` between releases: a `build.rs` in Rust applications sets
  `BUILD_VERSION`, which `--version` reports, and Vite's `define` sets
  `__APP_VERSION__` in TypeScript components.
- Warn about YAML files named `.yml`, anywhere in the project but `.git`,
  `node_modules`, `target`, `.venv` and the directories `.gitignore` or
  `[components] exclude` leave out. Rename them to `.yaml`;
  `.copier-answers.yml`, `.github/FUNDING.yml` and
  `.github/ISSUE_TEMPLATE/config.yml` keep their names, the only ones Copier and
  GitHub document for them.
- Warn about Prettier configuration in a TypeScript component's subdirectories,
  such as a `.prettierrc` there or a `prettier` key in a workspace package's
  `package.json`, which takes the place of the component's `.prettierrc` for the
  files below it. Directories Prettier skips, those its `.gitignore` and
  `.prettierignore` match included, aren't searched, while those
  `[components] exclude` lists are, as Prettier formats them.
- Measure Rust test coverage with cargo-llvm-cov, as Python and TypeScript
  already do: the `cargo-test` hook and CI job run
  `cargo llvm-cov --workspace --all-features --show-missing-lines`,
  `rust-toolchain.toml` adds the `llvm-tools` component, and libraries get a
  `cargo-doctest` hook and job running
  `cargo test --workspace --all-features --doc`, since cargo-llvm-cov runs
  doctests only on nightly. Warn when the `cargo-test` hook or CI tests run
  without coverage, `rust-toolchain.toml` lacks `llvm-tools`, or no hook or CI
  step runs a library target's doctests, beside a binary or not. Install
  [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov#installation) to
  run the hook.
- Warn about a remote repository in `prek.toml` whose `rev` the shared Renovate
  preset can't update: one not written as `repo = "https://github.com/..."` with
  `rev = "..."` on the next line, as with inline tables.
- Warn about a tool version in a workflow that Renovate can't update: one
  written inline, as in `taiki-e/install-action`'s `tool: x@1.2.3`,
  `uvx x@1.2.3`, `uv run --with x==1.2.3`, `cargo install x --version 1.2.3`,
  `npx x@1.2.3` or `pnpm dlx x@1.2.3`, or an environment variable ending in
  `_VERSION` without a `# renovate:` comment above it. Pin each in such a
  variable under such a comment.
- `README.md` documents how to run norms: its hooks and commands, what its
  results and exit codes mean, `norms.toml`, and how it finds components. It
  describes adopting norms in an existing project: rendering the template over
  it, committing the first reformat on its own, and running the advisory audit
  once. It also says that norms supports only Linux.

### Changed

- **Breaking:** A Python component that uv doesn't build
  (`[tool.uv] package = false`), such as a service run with `uv run`, is an
  application: its dependencies are pinned exactly, its `requires-python` names
  the pinned version, and it needs no `pytest-min-python` job. Some checks
  treated it as a library. Pin its dependencies with `==`, and set
  `requires-python` to `==` the version in `.python-version`.
- **Breaking:** Run the Git hooks with [prek](https://prek.j178.dev/) rather
  than pre-commit, configured in `prek.toml` rather than
  `.pre-commit-config.yaml`, which norms no longer reads. Language hooks have
  `language = "system"`. CI installs prek with `taiki-e/install-action` at the
  version in `PREK_VERSION`, and runs `prek run` in a `prek` job, in the
  `norms-verify` job, where it also runs `prek run --stage commit-msg`. To
  upgrade, install prek, run `prek util yaml-to-toml`, lay the result out as the
  template does, with a `[[repos]]` table for each repository and a
  `[[repos.hooks]]` table for each hook, delete `.pre-commit-config.yaml`, run
  `prek install` to replace pre-commit's Git hooks, and update the workflows as
  the template does, setting `PREK_SKIP` rather than `SKIP`. prek builds the
  `norms-verify` hook with `cargo install --locked`, so with the dependency
  versions norms' `Cargo.lock` pins.
- **Breaking:** Run the common hooks, such as `check-yaml` and
  `trailing-whitespace`, from prek's builtin repo (`repo = "builtin"`) rather
  than pre-commit-hooks, so that prek needn't clone it and install Python for
  it, and warn about a common hook from another repo. Replace the
  pre-commit-hooks repo with `repo = "builtin"` and drop its `rev`.
- **Breaking:** Rename the checks of the hook configuration for prek:
  `precommit-*` becomes `prek-*` (`precommit-pre-commit-hooks` becomes
  `prek-builtin-hooks`), `rust-precommit-*`, `python-precommit-*` and
  `typescript-precommit-*` become `rust-prek-*`, `python-prek-*` and
  `typescript-prek-*`, and `ci-pre-commit` and `ci-pre-commit-skip` become
  `ci-prek` and `ci-prek-skip`. Rename any waivers of them in `norms.toml`.
- **Breaking:** `norms commit-msg` fails on a breaking change footer written
  `BREAKING CHANGE:`, with a space, as the Conventional Commits specification
  allows: git doesn't read it as a trailer, and then reads none of the footers
  beside it, such as `Co-Authored-By`. Write `BREAKING-CHANGE:`.
- **Breaking:** `norms commit-msg` rejects a commit type that isn't in
  lowercase, such as `Feat:`, which `conventional-pre-commit` lets through.
  `STANDARDS.md` writes commit types in lowercase, marks a breaking change in a
  commit message with `!` before the colon, matching the changelog's
  `**Breaking:**` entries, and gives footers git's trailer format. Write the
  type in lowercase.
- Check every `eslint`, `vitest`, `pytest` and `cargo-test` hook, such as one
  per component, rather than passing when any one of them has the flags the
  standards give it (`typescript-prek-eslint`, `typescript-prek-vitest`,
  `python-prek-pytest`, `rust-prek-cargo-test`), as the `tsc`, `clippy` and
  `cargo-deny` hooks already were. Add the flags to each, as the template does.
  Likewise, warn when any copy of a `ruff-format`, `rustfmt`, `prettier` or
  `tombi-format` hook doesn't run its formatter where norms can see it, rather
  than only when none does.
- `ci-yaml-push` warns when `ci.yaml`'s `push` has no branch filter, which runs
  CI on every branch, rather than accepting it. Name the branches, as in
  `push: branches: [dev, main]`.
- `STANDARDS.md` describes only the standards, more concisely, leaving how norms
  checks them to the README and the code. It's reorganized, with the GitHub
  settings in a GitHub Repository section and each language's standards in a
  section of its own.
- The template's `.editorconfig` indents JSONC files by two spaces, as JSON
  files are, and its `.markdownlint-cli2.jsonc` is indented by two spaces rather
  than four. `editorconfig-indent-size-data` warns unless `*.jsonc` gets
  `indent_size = 2`: add `jsonc` to the `[*.{yml,yaml,json,toml}]` section, and
  reindent `.markdownlint-cli2.jsonc` by two spaces.
- In a project with TypeScript at the root, the template's Prettier formats
  `.markdownlint-cli2.jsonc` too, rather than `.prettierignore` leaving it out,
  and the template writes the file as Prettier does, with trailing commas. To
  follow, remove the file from `.prettierignore` and run
  `pnpm exec prettier --write .markdownlint-cli2.jsonc`.
- `deny-toml-exists` warns on a `.config/deny.toml`, which cargo-deny reads
  since 0.21.0, as it does on `.deny.toml` and `.cargo/deny.toml`: rename it
  `deny.toml`. Before, norms looked past it to a `deny.toml` further up.
- `STANDARDS.md`'s Urgent Updates section says that a package manager still
  applies its release age to Renovate's vulnerability alert PRs, which show an
  artifact error until their branch updates the package early. For Cargo, it
  says to raise an exact pin before running the override, that the override
  takes the update's new dependencies unaged, and that until the release passes
  the release age, `cargo update` without it, Renovate's lock file maintenance
  included, fails on the pin or downgrades the package again.
- Deny Clippy's warnings with `cargo clippy --config 'build.warnings="deny"'`
  rather than `-- -D warnings`, which leaves Cargo's own lints, new in Rust
  1.100, such as `unused_dependencies`, as warnings that pass. `norms verify`
  warns on a `clippy` hook or CI job that still uses `-D warnings`, or denies
  warnings through `RUSTFLAGS` or `CARGO_BUILD_WARNINGS`. Change the command as
  the template does, on Rust 1.97 or later, since earlier toolchains ignore
  `build.warnings`.
- The template's hooks run concurrently with prek's hook priorities: the lock
  file checks first (`priority = "lock"`), then every other hook outside the
  builtin repository (`priority = "check"`) except `reuse`, which runs alone
  before them so that caches the other hooks create don't fail it. This makes
  `prek run` about three times faster on a project in all three languages, and
  its `prek.toml` sets `minimum_prek_version` to 0.4.11, the oldest prek that
  runs it, so that an older prek reports that it is too old rather than failing
  on the priority aliases. To adopt them, copy the template's `[priorities]`
  table, `minimum_prek_version` and the `priority` of each hook.
- `norms --version` reports the version `git describe` gives in a build from a
  git checkout, such as `0.2.0-5-gf8a4d2b` between releases.
- `STANDARDS.md` keeps GitHub's default squash merge message rather than "Pull
  request title and commit details", so that a pull request with a single commit
  is merged with the commit message CI checks. Set it back to "Default message"
  in the repository's settings.
- `STANDARDS.md` settles the commit types of dependency updates on Renovate's
  defaults: `fix(deps)` for runtime dependencies, `chore(deps)` for the rest.
- `STANDARDS.md` allows an optional `TODO.md` and `ROADMAP.md` for open work.
- `STANDARDS.md` keeps `.gitignore` to what the project generates, leaving
  editor and OS files to each developer's global ignore file.
- `STANDARDS.md` protects a `dev` branch with a ruleset of its own,
  `Development`, which restricts deletions and requires linear history and
  signed commits, but allows force pushes. Add it to a repository that keeps
  `dev`.
- `STANDARDS.md` lists the GitHub settings each repository sets besides its
  rulesets: the Renovate app; Wikis and Projects off unless used; only squash
  merging, always suggesting branch updates and deleting head branches after
  merge, without auto-merge; read-only workflow permissions, without Actions
  approving pull requests, and actions pinned to commit SHAs; and private
  vulnerability reporting, Dependabot alerts without its security updates, and
  secret scanning with push protection. Set them in the repository's settings.
- The template's Rust packages enable Clippy's `unnecessary_rest_pattern` in
  place of `rest_pat_in_fully_bound_structs`, which it covers along with struct
  variants of enums.
- `STANDARDS.md` asks for an operating system matrix in CI only across the
  platforms a project supports.
- The template's `.gitignore` also ignores rustc's internal compiler error
  reports (`rustc-ice-*.txt`), pytest-cov's HTML report (`htmlcov/`), and Vite's
  local environment files (`.env.local`, `.env.*.local`), which hold secrets.
  `STANDARDS.md` counts such local files with what a project generates. Add the
  entries for the project's languages.

### Removed

- `uv-required-version-ci`, which failed when CI pinned a uv that
  `[tool.uv] required-version` rejects: uv itself fails the job then, with an
  error naming both versions. Remove any waiver of it.
- `tsconfig-reference-any-compiler-options`, which failed a second time when a
  referenced tsconfig was missing, malformed or without `compilerOptions`, each
  of which `tsconfig-reference-exists`, `tsconfig-reference-valid` or
  `tsconfig-reference-compiler-options` already fails. Remove any waiver of it.

### Fixed

- Read a `devbox.json` whose `shell.init_hook` is a single string, as Devbox
  allows, rather than failing every Devbox check on it as malformed.
- Don't report that a Python component without a `[project]` table, which
  `pyproject-project` already fails, lacks a job testing its oldest Python
  (`python-ci-min-python`): it isn't a library.
- Don't count `ruff check --fix` as checking: it fails `python-ci-ruff-check` in
  CI, where it fixes what it can and passes, and warns in the `ruff-check` hook
  (`python-prek-ruff-check`), where it rewrites files. Run `ruff check` without
  `--fix`, as the template does.
- Check the values of Ruff's settings, not only that they're set: warn unless
  `ignore` lists `missing-trailing-comma` (`ruff-lint-ignores`), pydocstyle's
  `convention` is `google` (`ruff-lint-pydocstyle`), and isort's
  `lines-between-types` is 1 (`ruff-lint-isort`), as the standards give them.
- Fail `rust-ci-rustfmt`, rather than only warning about the step's form, when
  CI runs `cargo fmt` without `--check` in place of `actions-rust-lang/rustfmt`:
  such a step rewrites the files and passes every commit. Use the action, as the
  template does.
- Fail `rust-ci-test` when CI runs only the doctests (`cargo test --doc` or
  `cargo llvm-cov --doc`) or builds the tests without running them
  (`cargo test --no-run`), rather than passing: the unit and integration tests
  never ran. Run them with `cargo llvm-cov`, as the template does.
- Require a committed `Cargo.lock` in Rust libraries too (`cargo-lock-exists`),
  as the standards require of every project, not only in applications. Commit
  the lock file.
- The template's `.gitignore` ignores `.coverage.*`, the files coverage.py
  writes beside `.coverage` while pytest runs. With a TypeScript component at
  the root, Prettier checked them too, and failed when one was gone before it
  was read. Add `.coverage.*` below `.coverage`.
- Recognize Cargo commands that pass global options before the subcommand, such
  as `cargo --locked test` or `cargo -C rust clippy`, in the Rust hook and CI
  checks.
- Split the commands of workflow `run` scripts and `package.json` scripts, which
  the checks read for the tools they run, as the shell splits them: a quoted
  word stays whole without its quotes, and a shell operator or `#` inside quotes
  doesn't end the command. Where CI must run `ruff check`, `mypy`, `uv audit`,
  `pnpm audit`, `tombi format --check`, a Vite build, or the `lint` or `test`
  script, the checks read these commands rather than the text: a quoted or
  commented-out mention, such as `echo 'ruff check'` or `# uv audit`, no longer
  counts as running the tool, nor does a `--check` given to another command than
  `tombi format`, or a script whose name only starts the same, such as
  `pnpm lint:fix`.
- List `coverage/` and `dist/` in the `.prettierignore` of the template's
  TypeScript component in a subdirectory, since Prettier, run there, doesn't
  read the root `.gitignore`. The `prettier` hook no longer fails after a
  `vite build`.

## [0.2.0] - 2026-11-10

norms 0.2.0 replaces the Python prototype of 0.1.0 with a rewrite in Rust, and
adds the standards it checks, a Copier template for new projects, and pre-commit
hooks. Projects that passed 0.1.0 should expect findings from the new checks:
each says what it expects, `STANDARDS.md` explains the standard behind it, and
`norms.toml` can waive a check that a project departs from on purpose.

### Added

- Add `STANDARDS.md`, the standards `norms verify` checks projects against.
- Add a Copier template that renders new projects following the standards, for
  Rust, Python and TypeScript in any combination, with every version it pins
  kept in `versions.yml`.
- Add the `norms-verify` and `norms-commit-msg` pre-commit hooks.
- Add `norms commit-msg`, which checks a commit message's subject and body line
  lengths.
- Add `norms --version`, which prints the version of norms.
- Add `--deny-warnings` to `norms verify`, which then also fails when a check
  warns.
- Add `norms.toml`, which waives checks with a reason and excludes directories
  from component detection.
- Give every check a stable ID, shown in the text and JSON reports.
- Add the detected components, each result's component and the number of skipped
  checks to `norms verify --json`.
- Detect components anywhere in the project by their marker files, label each
  finding with its component, and check Cargo workspace members with their
  workspace. C++ components are detected but not yet checked.
- **Breaking:** Check the repository's own files: the changelog, `AGENTS.md` and
  `CLAUDE.md`, markdownlint's configuration, and REUSE licensing.
- **Breaking:** Check the pre-commit configuration: the required hooks and how
  they run, their stages, the installed hook types, and unique hook IDs.
- **Breaking:** Check the GitHub Actions workflows: the jobs CI must run and how
  they run them, the gate job, triggers, timeouts, concurrency, runners, zizmor
  and the scheduled audit.
- Check that `renovate.json` uses the shared preset and that `devbox.json`
  installs no toolchains.
- **Breaking:** Require a `devbox.lock` beside `devbox.json`.
- **Breaking:** Check Rust components: the toolchain pin, Cargo manifests and
  lints, exact dependency pins in applications, the release age, the Clippy and
  cargo-deny configuration, and that libraries test their MSRV.
- **Breaking:** Check Python components: the Python and uv pins, classifiers,
  exact dependency pins in applications, the release age, versions from git
  tags, the `src/` layout, the Ruff, mypy, pytest and uv configuration, kept in
  `pyproject.toml` rather than files of their own, and that libraries test their
  oldest Python.
- **Breaking:** Check TypeScript components: `package.json`, the Node.js and
  pnpm pins, exact dependency pins in applications, pnpm's release age and build
  settings, the tsconfig compiler options, the ESLint, Prettier, Vite and Vitest
  setup, and that each tool has one lock or configuration file.

### Changed

- **Breaking:** Rewrite norms in Rust. Run it through the hooks, or install it
  with `cargo install --git https://github.com/aexoden/norms --tag v0.2.0`,
  rather than as a Python package.
- License norms under MIT OR Apache-2.0.
- **Breaking:** Leave out a result's `message` in `norms verify --json` when it
  is empty, rather than give an empty string. Treat a missing `message` as
  empty.
- Check the properties `.editorconfig` gives each file and the line endings and
  diff drivers `.gitattributes` sets, rather than only a few `.editorconfig`
  settings and whether `.gitattributes` exists.
- Check `devbox.json` only when it exists, rather than requiring it.
- **Breaking:** Fail when `renovate.json` is missing, rather than warn.
- **Breaking:** Require license texts in `LICENSES/`, each named by its SPDX
  identifier and with an identical copy at the root, rather than a single
  `LICENSE` file: copy `LICENSE` to `LICENSES/`, under its license's identifier.

### Removed

- Stop warning when norms finds no language it checks.

## [0.1.0] - 2026-01-10

### Added

- Add initial version of the `norms` verification tool.

[Unreleased]: https://github.com/aexoden/norms/compare/v0.4.1...HEAD
[0.4.1]: https://github.com/aexoden/norms/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/aexoden/norms/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/aexoden/norms/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/aexoden/norms/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/aexoden/norms/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/aexoden/norms/releases/tag/v0.1.0
