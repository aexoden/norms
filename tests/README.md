# Test Fixtures

Each directory in `tests/fixtures/` is a project for norms to check.
`tests/fixtures.rs` runs `norms verify --json` on each one and compares what it
reports with `tests/snapshots/<name>.txt`. `AGENTS.md` has the rules for
changing them; this file records what each fixture is for. Keep it current when
adding or changing a fixture.

## Template Renders

The language fixtures are renders of the template, which
`NORMS_RENDER=1 cargo test --test fixtures` remakes from the template in the
working tree, with the Copier version `ci.yaml` pins, before comparing the
snapshots. It renders each with the answers in `RENDERS` in `tests/fixtures.rs`,
drops `.copier-answers.yml`, generates `Cargo.lock`, and writes stubs of
`uv.lock` and `pnpm-lock.yaml`, which the checks only look for.

- `rust`, `python` and `typescript` are applications in each language.
- `rust-typescript` is a Rust application with a TypeScript frontend in
  `frontend/`.
- `python-rust-library`, the only library render, is a Python library with Rust
  in `rust/`.

Renovate updates the versions the template pins, but not the fixtures, so their
versions fall behind between renders. That is harmless, since the checks don't
compare them, and the template job in CI checks fresh renders. The fixtures job
in CI re-renders the fixtures and compares the snapshots, so it fails when a
template change the checks see wasn't re-rendered. Each release re-renders them,
as `AGENTS.md` describes.

## Hand-Written Fixtures

- `empty` has only a `.gitkeep`.
- `devbox` has a services-only `devbox.json` beside a stub marker file for each
  language.
- `invalid-ci` has a malformed `ci.yaml` beside a stub `Cargo.toml`, with a
  malformed workflow named `.yml` and a valid one beside it, and files that
  aren't workflows, which norms skips.
- `components` has stub markers laid out to exercise detection: a Cargo
  workspace member and a nested pnpm package to fold, two TypeScript components,
  a Python one, and markers under `node_modules/`, a hidden directory and an
  excluded `vendor/` to skip; its `norms.toml` also excludes a missing
  directory. Of the TypeScript components, one has a single `tsconfig.json` and
  the other one that references only `tsconfig.app.json`. Its Copier answers
  files give `_src_path` with the `gh:` shorthand at the root, as a full URL
  under another template's name in `apps/web/`, and as malformed YAML in
  `apps/admin/`; those under `node_modules/` and `vendor/` are skipped.
- `unpinned` has applications whose manifests break the pinning standards (one
  also pins pnpm through Corepack's `packageManager`), beside a Python library
  that isn't checked for them, and release ages other than 3 days.
- `reuse` breaks the licensing standards: two license texts whose root copies
  are misnamed or differ, a `REUSE.toml` of the wrong version, hooks and CI that
  don't run `reuse lint` on the whole project, and a Rust, Python and TypeScript
  manifest whose licenses lack a text or aren't SPDX expressions.
- `toolchain` has two Rust components in subdirectories, one with a conforming
  `rust-toolchain.toml` of its own and a `.clippy.toml` and `.deny.toml`, which
  should be named `clippy.toml` and `deny.toml`, and one using the root's files,
  whose toolchain pins no exact channel and lacks clippy and llvm-tools, whose
  `clippy.toml` doesn't allow `panic` in tests and allows four path segments,
  and whose `deny.toml` conforms.
- `classifiers` has Python components whose classifiers are checked against
  `requires-python`: an application and a library with gaps in its range, each
  with its own `.python-version`, one capped by `requires-python` without a pin,
  one open-ended whose only pin is in its parent directory, which uv ignores,
  and one capped whose `.python-version` isn't a plain version. The library with
  gaps lacks the `Typing :: Typed` classifier, and of its two packages only one
  ships `py.typed`. A private library, marked `Private :: Do Not Upload`, ships
  no `py.typed` and lacks the classifier, which only a published library needs.
- `python-pin` breaks the Python pinning standards: one component's
  `.python-version` pins only a minor version, two applications'
  `requires-python` name another version or a range, and a library's range
  excludes its pin.
- `workspace` is a virtual Cargo workspace with a binary and a library member
  matched by a glob, an excluded crate, a member found only as a path
  dependency, and an unrelated crate that isn't a member. The library matched by
  the glob is on the 2021 edition, while the binary and the path dependency
  inherit 2024. Its `CHANGELOG.md` has a release, whose version the binary and
  the path dependency inherit, while the library sets an older one.
  `tests/verify.rs` adds a malformed member to a copy of it.
- `pnpm-workspace` is a TypeScript component whose `pnpm-workspace.yaml` lists
  packages by a single-level glob, a recursive one, a negated one and one
  leading outside its directory. The packages it finds are one that conforms,
  one that breaks the package standards (an unknown license, no `type` or
  `private`, a range among its dependencies, a Corepack `packageManager` and a
  development dependency on `eslint-plugin-prettier`), a malformed one, one the
  recursive glob matches, and one inside it, in a `tests` directory, which pnpm
  doesn't skip. Of the `package.json` files it doesn't find, one is excluded by
  the negated pattern and one is in a directory no pattern names. Its
  `CHANGELOG.md` has a release, whose version the conforming packages carry,
  while the nonconforming one carries an older one and the one the recursive
  glob matches none.
- `msrv` is a virtual Cargo workspace of libraries whose members set
  `rust-version` themselves, inherit it from `[workspace.package]`, or lack it.
- `workflows` breaks the Actions standards, beside stub `Cargo.toml` and
  `pyproject.toml` files:
  - a Rust library target whose doctests no hook or CI step runs;
  - a zizmor hook that doesn't run its pedantic persona, and a CI step running
    zizmor itself beside a zizmor-action step that doesn't fail on findings,
    which decides, the hook and the zizmor-action step without strict
    collection;
  - a job without `timeout-minutes`, beside a call to a reusable workflow, which
    can't set one;
  - workflows whose `concurrency` is missing or doesn't cancel;
  - a `ci.yaml` that filters pull requests by branch and path and names `main`
    and a glob, but not `dev`, among its push branches;
  - a gate job and a zizmor-action job on `ubuntu-latest`, the gate without
    `if: always()` that misses a job and doesn't fail on every result, and that,
    like another job, sets `continue-on-error`;
  - a `norms-verify` job running the hook from a shallow checkout, and no step
    running the `commit-msg` hooks;
  - a `pytest` job setting `FORCE_COLOR`, which the tests would inherit;
  - an unscheduled `audit.yaml` that runs `uv audit` without `--locked`, but not
    cargo-deny's advisories check;
  - a `release.yaml` job that only checks formatting but leaves
    setup-rust-toolchain's cache on, beside jobs that build or turn it off, one
    of which adds a `Swatinem/rust-cache` step of its own, and a job pinning a
    tool in a `_VERSION` variable without a `# renovate:` comment, beside the
    inline prek versions of `ci.yaml`;
  - a `.github/dependabot.yml` configuring version updates beside Renovate.
- `prek` has only a `prek.toml`, which breaks the Git hook standards: its
  `default_install_hook_types` lacks `pre-commit`, it runs only some of the
  common hooks, from pre-commit-hooks rather than prek's builtin repo, its
  `check-merge-conflict` hook doesn't pass `--assume-in-merge`, its reuse repo's
  `rev` comes before its `repo`, its `reuse` hook runs in the wrong stage and
  its `tombi-format` hook only in the `manual` one, its conventional-pre-commit
  hook runs in the wrong stage with other commit types than the standard's, its
  `norms-commit-msg` hook runs in the `pre-commit` stage and its `norms-verify`
  hook without `--deny-warnings`, and among remote and local hooks whose IDs or
  aliases collide, some have aliases of their own and some can't be selected
  alone. None of its hooks has a priority.
- `markdown` breaks the Markdown standards: its `.rumdl.toml` names rules by
  name and in lower case, turns some off globally, by rule and for some files,
  and sets other options than the standard's; its rumdl hook fixes files rather
  than only checking them, and its CI action runs `fmt-check` on `docs` alone at
  an older rumdl than its hook's. Its `CLAUDE.md` names `AGENTS.md` beside it,
  but only in prose and a code span, which don't import it. Its `SECURITY.md` is
  in `.github/` rather than at the root, and its `CHANGELOG.md` starts with a
  release rather than `[Unreleased]`, which appears only in a code block above
  it.
- `versioning` has Python components in subdirectories, checked against the
  versioning standards: one that conforms but lacks the `raw-options` a
  component below the root needs, one with a static version and another build
  backend, whose `.git_archival.txt` has the older `ref-names` form and isn't
  marked `export-subst`, and one uv doesn't build (`package = false`), which the
  versioning checks skip. Its `ci.yaml` has setup-uv steps that pin uv exactly,
  that pin no version in a job running `uv`, and that pin none in a job only
  running `uvx`, which needn't; its `uv-lock` job, which installs nothing,
  leaves setup-uv's cache on. The components' `required-version` is a minimum or
  an exact version. Its `.gitattributes` sets `diff=python` on `*.py` but not on
  `*.pyi`.
- `hooks` has language hooks and a `ci.yaml` that come close to the standards'
  hook and CI tables, beside stub `pyproject.toml` and `package.json` files:
  - a `uv-lock` hook and CI step run through uv's global options, and of the
    jobs that `uv run`, one syncs with `--frozen`, one syncs with `--locked`
    only afterwards, and the others sync or run with `--locked`;
  - neither the `pytest` hook nor the job running pytest passes `--cov`, nor the
    `vitest` hook `--coverage`;
  - `pnpm peers check` runs through `pnpm --dir . exec`;
  - the `eslint` hook passes `--max-warnings 10` while CI lints through the
    `lint` script, which runs plain `eslint .`;
  - its `ruff-format` and `prettier` jobs run the formatters without `--check`,
    so they rewrite files rather than fail, as do its `prettier` hook and
    `format` script, while its `ruff-format` hook checks with `--diff`;
  - its `ruff-check` hook is remote, its `mypy` hook has
    `language = "unsupported"` and runs through `devbox run`, and its `tsc` hook
    doesn't set `pass_filenames = false`;
  - its `prek` job's `PREK_SKIP` lists some of the hooks with jobs of their own,
    but not `pytest`, `eslint`, `mypy` or `ruff-check`.
- `typescript-config` breaks the TypeScript configuration standards:
  - its `package.json` sets `private` to the string `"true"`;
  - its two referenced tsconfigs lack, turn off or set to another value some of
    the required compiler options, one spelling `moduleDetection` in another
    case, which TypeScript accepts;
  - the tooling's config has the application's module settings rather than
    `nodenext`, and the application's `lib` and the tooling's `target` name
    versions older than ES2022;
  - its `pnpm-workspace.yaml` lists `permissions` as a sequence, keeps the older
    `allowBuilds` and `onlyBuiltDependencies`, lets unreviewed dependencies'
    build scripts through, turns off `minimumReleaseAgeExcludePrune`, and turns
    `trustPolicy` off;
  - its `eslint.config.ts` includes typescript-eslint's `recommendedTypeChecked`
    and an `Only` variant of `stylisticTypeChecked` rather than the standard's
    configs, comments out `strictTypeChecked`, sets `project` rather than
    `projectService`, and takes Prettier's config from `eslint-plugin-prettier`,
    which its `package.json` depends on.
- `layout` breaks the layout standards: a TypeScript component has npm's and
  yarn's lock files beside `pnpm-lock.yaml`, an `eslint.config.js` beside
  `eslint.config.ts`, a `prettier` key in `package.json` beside `.prettierrc`,
  Prettier configuration in two subdirectories (a `prettier` key in a nested
  `package.json` and a `.prettierrc.json`) and in a third that its
  `.prettierignore` skips, and a Python component's `src/` holds a module and a
  namespace package, but no package with an `__init__.py`, while a `ruff.toml`,
  `mypy.ini`, `pyrightconfig.json`, `pytest.ini` and `uv.toml` beside its
  `pyproject.toml` take the place of its tables.
- `ruff-ignores` is a Python component whose Ruff configuration ignores rules
  beyond the template's: one explained by a comment on its line, one by a
  comment above it, which doesn't count, and one not at all, and in
  `per-file-ignores`, an unexplained extra rule for tests and an explained rule
  for another pattern. Its basedpyright configuration turns one rule off with a
  comment and one without, and makes another stricter, which needs none.

Symlinks and `.gitignore` handling have no fixture, and are covered by the unit
tests in `src/detection.rs` instead: a fixture's `.gitignore` would also apply
to this repository, so the files it ignores couldn't be committed.
