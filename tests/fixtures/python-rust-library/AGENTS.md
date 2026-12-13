# AGENTS.md

A demo.

The project follows the
[norms standards](https://github.com/aexoden/norms/blob/main/STANDARDS.md); read
them for conventions not covered here. The link shows the latest standards,
which may be newer than the norms release `prek.toml` pins for its hooks: where
they differ, follow the standards at that release's tag.

This file holds only what the code doesn't show, or shows only after a long
read. Keep it that way: add what would otherwise cost an agent a mistake or a
long search, such as an Architecture section of what is expensive to piece
together from the code, not a description of what the code does.

## Checks

Every check is a prek hook (`prek.toml`), and CI runs the same checks, besides
jobs that test the oldest versions the library supports. Run each once:

- While working, run only what the change touches, such as one test with
  `uv run pytest -k <name>`, or one hook as configured with
  `prek run <hook-id> --all-files`.
- `git commit` runs the hooks (after `prek install`, once per clone): those for
  file types on the staged files, and the language checks, the tests included,
  on the whole project. Don't run them separately first. After a failed commit,
  rerun only the failing hook with `prek run <hook-id> --all-files` until it
  passes, then commit again.
- To check without committing, or a commit made with hooks skipped (as in a
  rebase), run `prek run --all-files`.
- The hooks check formatting without fixing it, so run the formatters
  themselves. Nothing installs rumdl, which formats Markdown, reflowing each
  paragraph to fill its lines, or Tombi, which formats TOML, so run them with
  `uvx rumdl@<version> fmt` and `uvx tombi@<version> format`, at the versions
  `prek.toml` pins for their hooks. Where rumdl can't reflow a paragraph because
  a line would start with `1.`, reword it.
- Fix what a check reports rather than working around it. A deliberate departure
  from the standards is a waiver in `norms.toml`, with its reason. Don't add
  one, or weaken a tool's configuration, just to get a check passing: ask first.
  That includes a temporary allowance, for a finding too large to fix at once,
  which the standards' Temporary Allowances section describes. Fixing the
  finding removes the allowance and its open-work item together.
- Package managers refuse releases less than three days old. Don't work around
  it: Renovate proposes updates once they are old enough, and a security fix
  that can't wait follows the standards' Urgent Updates section.

## Commits and Documentation

- Commits follow Conventional Commits, with the types `prek.toml` allows.
  Subjects are lowercase imperative, ideally within 50 characters and never over
  72, such as `fix: reject empty names`. The body, wrapped at 72, says why the
  change was made, not what the code already shows. Dependency updates are
  `fix(deps)` for runtime dependencies and `chore(deps)` for the rest. Commits
  written with an AI agent carry a `Co-Authored-By` trailer naming it. Pull
  requests are squash-merged, so their titles follow the same rules.
- Notable changes get an entry under `[Unreleased]` in `CHANGELOG.md` in the
  same commit (Keep a Changelog). Write the section for its users as if at
  release time, not as a commit log: say what changed for them and what they
  need to do, merge changes that together make one difference into one entry,
  and update or drop an entry still unreleased when a later change alters or
  reverts it. Refactoring and the project's own tests and CI get no entry. A
  breaking change, one that breaks what the README says the version numbers
  cover, starts its entry with `**Breaking:**` and says briefly how to upgrade,
  and its commit type carries `!`, as in `feat!: drop the <name> option`.
- Releases, and catching up a changelog that lacks `[Unreleased]`, follow the
  standards' Changelog section.
- Source files start with SPDX headers in the form existing files use, with the
  year the file was created. Files that can't carry them, such as Markdown, are
  annotated in `REUSE.toml`. The `reuse` hook checks only that headers exist.
- `README.md` is a quick reference for users, not a manual or design document.
  Add to it only what describes at a high level what the project does, tells
  users how to do something, or might change what they do: an option or setting
  and what it is for, a requirement, a trade-off, a behavior they must plan
  around. Leave out how it decides or works inside, however interesting, and
  what its own output already tells users where they need it. If the only
  response a user could have to a sentence is "huh" or "that's nice", it doesn't
  belong. Prefer changing or removing a sentence over adding one. A change to
  what users install, run or configure updates `README.md` in the same commit.
- Open work is kept in the issue tracker, or in `TODO.md` and `ROADMAP.md` at
  the root. A change that finishes an entry updates or removes it in the same
  commit.
- Files the template rendered are updated with `uvx copier update`. Don't edit
  `.copier-answers.yml` by hand. Renovate's pull request for a new norms release
  only runs that command, so before it is merged, resolve any conflicts marked
  in the files, bring the lock files up to date, and follow the upgrade steps in
  the release notes, whether or not the checks pass.
