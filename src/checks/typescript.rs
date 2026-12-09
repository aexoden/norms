// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 Jason Lynch <jason@aexoden.com>

//! TypeScript-specific checks.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::config::{
    Command, FormatterRun, PackageJson, PrekConfig, PrekHook, TsCompilerOptions, TsConfig,
    Workflow, check_dev_engine, commands, program_args, runs_program,
};
use crate::context::{ComponentContext, ConfigStatus, ProjectContext};
use crate::models::{Language, slashed};
use crate::prettier_configs::{
    NestedPrettierConfig, NestedPrettierConfigs, PRETTIER_CONFIG, PRETTIER_CONFIGS,
};
use crate::report::{Issue, Outcome, Report, file_exists};

//
// Package configuration
//

/// Check that the component's `package.json`, and that of each package of its pnpm workspace, carries the version of
/// the project's latest release, as the one version of the whole repository.
pub(crate) fn check_package_json_version(
    project: &ProjectContext,
    ctx: &ComponentContext,
    report: &mut Report,
) {
    let Some(config) = ctx.package_json().as_ref_ok() else {
        return;
    };
    let release = project.release();

    let packages = ctx
        .pnpm_packages()
        .parsed()
        .map(|(path, package)| (package_manifest(path), package));
    for (label, manifest) in std::iter::once(("package.json".to_owned(), config)).chain(packages) {
        report.must(
            "package-json-version",
            format!("{label}: version of the latest release"),
            manifest.check_version(release),
        );
    }
}

pub(crate) fn check_package_json(ctx: &ComponentContext, report: &mut Report) {
    let Some(config) = report.require_parsed("package-json", "package.json", ctx.package_json())
    else {
        return;
    };

    check_package(ctx, "package.json", config, report);

    // Toolchain pins, which pnpm reads from the workspace root's package.json alone.
    report.should(
        "package-json-dev-engines-runtime",
        "package.json: pins Node.js in devEngines",
        check_dev_engine(config, "runtime", "node"),
    );
    report.should(
        "package-json-dev-engines-package-manager",
        "package.json: pins pnpm in devEngines",
        check_dev_engine(config, "packageManager", "pnpm"),
    );
}

/// Check a package, of the component itself or of its pnpm workspace, whose manifest, labeled `label`, is `config`.
fn check_package(ctx: &ComponentContext, label: &str, config: &PackageJson, report: &mut Report) {
    if let Some(license) = &config.license {
        report.check(
            "package-json-license-texts",
            format!("{label}: license has its texts in LICENSES/"),
            ctx.license_files().check_license(license.as_str()),
        );
    }

    // ESM module type
    report.should(
        "package-json-esm",
        format!("{label}: uses ESM (type: module)"),
        config.check_module_type(),
    );

    // Every TypeScript component is an application, which npm mustn't publish.
    report.should(
        "package-json-private",
        format!("{label}: private (application)"),
        config.check_private(),
    );

    // Version pinning. Every TypeScript component is an application.
    report.should(
        "package-json-dependencies-exact",
        format!("{label}: dependencies pinned exactly (application)"),
        config.check_dependencies_exact(),
    );

    report.should(
        "package-json-no-corepack-package-manager",
        format!("{label}: no Corepack packageManager field"),
        config.check_no_package_manager(),
    );

    // Prettier runs as a hook of its own, and eslint-config-prettier keeps ESLint out of its way.
    let fields = config.fields_listing(ESLINT_PLUGIN_PRETTIER);
    report.should(
        "package-json-no-eslint-plugin-prettier",
        format!("{label}: no {ESLINT_PLUGIN_PRETTIER}"),
        if fields.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "{ESLINT_PLUGIN_PRETTIER} is in {}: it runs Prettier through ESLint, which the prettier hook already \
                 runs; remove it and its import from eslint.config.ts",
                fields.join(" and ")
            ))
        },
    );
}

/// The plugin that runs Prettier as a lint rule, which the standards leave to Prettier's own hook.
const ESLINT_PLUGIN_PRETTIER: &str = "eslint-plugin-prettier";

/// The label of a pnpm workspace package's manifest, by its path from the component.
fn package_manifest(path: &Path) -> String {
    format!("{}/package.json", slashed(path))
}

/// Check that the packages of the component's pnpm workspace can be found, and that each has a valid manifest that
/// meets the standards for a package.
pub(crate) fn check_pnpm_workspace_packages(ctx: &ComponentContext, report: &mut Report) {
    if ctx
        .pnpm_workspace()
        .as_ref_ok()
        .is_none_or(|workspace| workspace.packages.is_none())
    {
        return;
    }

    let packages = ctx.pnpm_packages();
    report.should(
        "pnpm-workspace-packages",
        "pnpm-workspace.yaml: workspace packages found",
        if packages.errors.is_empty() {
            Outcome::Pass
        } else {
            Outcome::issue(packages.errors.join("; "))
        },
    );

    for (path, status) in &packages.packages {
        let label = package_manifest(path);
        if let Some(config) = report.require_parsed("package-json", &label, status) {
            check_package(ctx, &label, config, report);
        }
    }
}

//
// Package manager
//

pub(crate) fn check_pnpm(ctx: &ComponentContext, report: &mut Report) {
    if ctx.package_json().as_ref_ok().is_none() {
        return;
    }

    let typescript_root = ctx.path();

    // Lock file
    report.must(
        "pnpm-lock-exists",
        "pnpm: pnpm-lock.yaml exists",
        file_exists(&typescript_root.join("pnpm-lock.yaml")),
    );

    // Warn if competing lock files are present
    for (id, lockfile, manager) in [
        ("pnpm-no-npm-lock", "package-lock.json", "npm"),
        ("pnpm-no-yarn-lock", "yarn.lock", "yarn"),
    ] {
        if typescript_root.join(lockfile).exists() {
            report.should(
                id,
                format!("pnpm: no {manager} lock file"),
                Outcome::issue(format!(
                    "Found {lockfile}, though pnpm is the package manager"
                )),
            );
        }
    }
}

pub(crate) fn check_pnpm_workspace(ctx: &ComponentContext, report: &mut Report) {
    let Some(config) = report.require_parsed(
        "pnpm-workspace",
        "pnpm-workspace.yaml",
        ctx.pnpm_workspace(),
    ) else {
        return;
    };

    report.should(
        "pnpm-workspace-minimum-release-age",
        "pnpm: release age of 3 days (minimumReleaseAge)",
        config.check_minimum_release_age(),
    );
    report.should(
        "pnpm-workspace-minimum-release-age-exclude-prune",
        "pnpm: unused release age exemptions dropped (minimumReleaseAgeExcludePrune)",
        config.check_minimum_release_age_exclude_prune(),
    );
    report.should(
        "pnpm-workspace-permissions",
        "pnpm: records what dependencies may do (permissions)",
        config.check_permissions(),
    );
    report.should(
        "pnpm-workspace-no-legacy-build-settings",
        "pnpm: no older build settings",
        config.check_no_legacy_build_settings(),
    );
    report.should(
        "pnpm-workspace-builds-restricted",
        "pnpm: builds limited to permissions",
        config.check_builds_restricted(),
    );
    report.should(
        "pnpm-workspace-trust-policy",
        "pnpm: no trust downgrades (trustPolicy)",
        config.check_trust_policy(),
    );
}

//
// TypeScript configuration
//

pub(crate) fn check_tsconfig(ctx: &ComponentContext, report: &mut Report) {
    let Some(config) = report.require_parsed("tsconfig", "tsconfig.json", ctx.tsconfig()) else {
        return;
    };

    if config.is_solution_style() {
        check_tsconfig_solution_style(ctx, report);
    } else {
        check_tsconfig_single(config, report);
    }
}

/// Check a single (non-solution-style) tsconfig with inline `compilerOptions`, which differs from the standards'
/// solution-style config, though its options are checked all the same.
fn check_tsconfig_single(config: &TsConfig, report: &mut Report) {
    report.should(
        "tsconfig-project-references",
        "tsconfig.json: uses project references",
        Outcome::issue(
            "tsconfig.json has no references: it should reference tsconfig.app.json and tsconfig.node.json",
        ),
    );

    let Some(compiler_options) = &config.compiler_options else {
        report.must(
            "tsconfig-compiler-options",
            "tsconfig.json: has compilerOptions",
            Outcome::issue("Missing compilerOptions section"),
        );
        return;
    };

    report.must(
        "tsconfig-compiler-options",
        "tsconfig.json: has compilerOptions",
        Outcome::Pass,
    );
    check_compiler_options("tsconfig.json", compiler_options, report);
}

/// Check a solution-style tsconfig that delegates to referenced sub-projects.
fn check_tsconfig_solution_style(ctx: &ComponentContext, report: &mut Report) {
    // A solution-style config has references, which the context resolves, each to a config file.
    let referenced = ctx.typescript_referenced_configs();
    report.should(
        "tsconfig-project-references",
        "tsconfig.json: uses project references",
        check_references(referenced.iter().map(|(name, _)| name.as_str())),
    );

    // Validate each referenced config exists and is valid, then check its compilerOptions.
    for (name, status) in referenced {
        let Some(ref_config) = report.require_parsed("tsconfig-reference", name, status) else {
            continue;
        };
        if let Some(opts) = &ref_config.compiler_options {
            check_compiler_options(name, opts, report);
        } else {
            report.must(
                "tsconfig-reference-compiler-options",
                format!("{name}: has compilerOptions"),
                Outcome::issue("Missing compilerOptions section"),
            );
        }
    }
}

/// The configs a solution-style `tsconfig.json` references: the application's, and the tooling files'.
const REFERENCED_CONFIGS: [&str; 2] = ["tsconfig.app.json", "tsconfig.node.json"];

/// Check that a solution-style `tsconfig.json`, referencing the config files named `names`, references each of
/// [`REFERENCED_CONFIGS`], whose roles decide their module settings.
fn check_references<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    let names: Vec<_> = names.into_iter().collect();
    let missing: Vec<_> = REFERENCED_CONFIGS
        .into_iter()
        .filter(|config| !names.contains(config))
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "tsconfig.json doesn't reference {}",
            missing.join(" or ")
        ))
    }
}

/// Check compiler options common to both single and solution-style configs.
///
/// The `label` is used as a prefix in check names so that solution-style configs produce per-reference results (e.g.
/// "tsconfig.app.json: strict mode enabled").
fn check_compiler_options(label: &str, opts: &TsCompilerOptions, report: &mut Report) {
    // Strict mode
    report.should(
        "tsconfig-strict",
        format!("{label}: strict mode enabled"),
        option_enabled("strict", opts.strict),
    );

    // noUncheckedIndexedAccess
    check_enabled(
        "tsconfig-no-unchecked-indexed-access",
        label,
        "noUncheckedIndexedAccess",
        opts.no_unchecked_indexed_access,
        report,
    );

    // Module settings, which depend on what loads the config's files
    let role = ConfigRole::of(label);
    report.should(
        "tsconfig-module",
        format!("{label}: module is {}", role.module()),
        option_is("module", opts.module.as_deref(), role.module()),
    );
    report.should(
        "tsconfig-module-resolution",
        format!("{label}: {}", role.module_resolution_name()),
        role.check_module_resolution(opts.module_resolution.as_deref()),
    );
    if role == ConfigRole::Node {
        // Node loads the tooling files' relative imports by the names of the TypeScript files.
        check_enabled(
            "tsconfig-allow-importing-ts-extensions",
            label,
            "allowImportingTsExtensions",
            opts.allow_importing_ts_extensions,
            report,
        );
    }

    // ECMAScript version, which may be left to TypeScript's default, the newest
    report.should(
        "tsconfig-target",
        format!("{label}: target is ES{MIN_ES_YEAR} or newer"),
        check_target(opts.target.as_deref()),
    );
    report.should(
        "tsconfig-lib",
        format!("{label}: lib includes ES{MIN_ES_YEAR} or newer"),
        check_lib(opts.lib.as_deref()),
    );

    // verbatimModuleSyntax
    check_enabled(
        "tsconfig-verbatim-module-syntax",
        label,
        "verbatimModuleSyntax",
        opts.verbatim_module_syntax,
        report,
    );

    // Checks of unused code and unsafe imports and switches
    for (id, option, value) in [
        (
            "tsconfig-no-unchecked-side-effect-imports",
            "noUncheckedSideEffectImports",
            opts.no_unchecked_side_effect_imports,
        ),
        (
            "tsconfig-no-fallthrough-cases-in-switch",
            "noFallthroughCasesInSwitch",
            opts.no_fallthrough_cases_in_switch,
        ),
        (
            "tsconfig-no-unused-locals",
            "noUnusedLocals",
            opts.no_unused_locals,
        ),
        (
            "tsconfig-no-unused-parameters",
            "noUnusedParameters",
            opts.no_unused_parameters,
        ),
    ] {
        check_enabled(id, label, option, value, report);
    }

    report.should(
        "tsconfig-module-detection",
        format!("{label}: moduleDetection is force"),
        check_module_detection(opts.module_detection.as_deref()),
    );

    // erasableSyntaxOnly, which rejects the syntax that Node's type stripping can't remove
    check_enabled(
        "tsconfig-erasable-syntax-only",
        label,
        "erasableSyntaxOnly",
        opts.erasable_syntax_only,
        report,
    );

    // noEmit, which leaves the output to Vite, so that the build script's `tsc -b` writes nothing beside the sources
    check_enabled("tsconfig-no-emit", label, "noEmit", opts.no_emit, report);
}

/// Check that the boolean compiler option `option`, whose value in the config labeled `label` is `value`, is enabled.
fn check_enabled(id: &str, label: &str, option: &str, value: Option<bool>, report: &mut Report) {
    report.should(
        id,
        format!("{label}: {option} enabled"),
        option_enabled(option, value),
    );
}

/// Whether the boolean compiler option `option`, whose value is `value`, is enabled.
fn option_enabled(option: &str, value: Option<bool>) -> Result<(), String> {
    match value {
        Some(true) => Ok(()),
        Some(false) => Err(format!("{option} is false")),
        None => Err(format!("Missing {option}")),
    }
}

/// Check that `moduleDetection` is `force`, so that every file is a module.
fn check_module_detection(value: Option<&str>) -> Result<(), String> {
    option_is("moduleDetection", value, "force")
}

/// Whether the string compiler option `option`, whose value is `value`, is `expected`. TypeScript reads these values
/// case-insensitively.
fn option_is(option: &str, value: Option<&str>, expected: &str) -> Result<(), String> {
    match value {
        Some(value) if value.eq_ignore_ascii_case(expected) => Ok(()),
        Some(value) => Err(format!("{option} is {value:?}, not \"{expected}\"")),
        None => Err(format!("Missing {option}")),
    }
}

/// The oldest ECMAScript version, as a year, that a tsconfig's `target` and `lib` may name. The standards choose the
/// newest version the code's runtime fully supports, which norms can't tell, so it only rejects versions older than
/// any such runtime.
const MIN_ES_YEAR: u32 = 2022;

/// The ECMAScript version that a `target` or `lib` value names, as the year of its edition, with `esnext` newer than
/// any: `None` for a value that names none, such as `dom`, or only part of a version's library, such as
/// `es2023.array`. TypeScript reads the values case-insensitively.
fn es_year(value: &str) -> Option<u32> {
    let value = value.to_ascii_lowercase();
    match value.strip_prefix("es")? {
        "next" => Some(u32::MAX),
        "3" => Some(1999),
        "5" => Some(2009),
        "6" => Some(2015),
        "7" => Some(2016),
        year => year.parse().ok().filter(|&year| year >= 2015),
    }
}

/// Check that `target`, if set, names ECMAScript [`MIN_ES_YEAR`] or newer. Left unset, it defaults to the newest
/// version TypeScript knows, since TypeScript 6, which the standards use.
fn check_target(target: Option<&str>) -> Result<(), String> {
    match target.and_then(|target| Some((target, es_year(target)?))) {
        Some((target, year)) if year < MIN_ES_YEAR => {
            Err(format!("target is {target:?}, older than ES{MIN_ES_YEAR}"))
        }
        _ => Ok(()),
    }
}

/// Check that `lib`, if set, includes ECMAScript [`MIN_ES_YEAR`] or newer, which decides the APIs that code may use.
/// Left unset, it follows `target`. A `lib` naming no version, which TypeScript can't check code with, isn't judged.
fn check_lib(lib: Option<&[String]>) -> Result<(), String> {
    let newest = lib
        .into_iter()
        .flatten()
        .filter_map(|entry| Some((entry, es_year(entry)?)))
        .max_by_key(|&(_, year)| year);
    match newest {
        Some((entry, year)) if year < MIN_ES_YEAR => Err(format!(
            "lib's newest ECMAScript version is {entry:?}, older than ES{MIN_ES_YEAR}"
        )),
        _ => Ok(()),
    }
}

/// What loads the files a tsconfig covers, which decides how it resolves their imports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ConfigRole {
    /// Code that Vite bundles, such as the application's: `module` is `esnext`, with `bundler` resolution.
    Bundled,
    /// Tooling files, such as `vite.config.ts`, which Node loads itself: `module` is `nodenext`, which sets the
    /// resolution to match, and relative imports name the TypeScript files, which `allowImportingTsExtensions` lets
    /// TypeScript accept.
    Node,
}

impl ConfigRole {
    /// The role of the config file named `name`: `tsconfig.node.json` covers the tooling files, and any other config
    /// code that Vite bundles.
    fn of(name: &str) -> Self {
        if name == "tsconfig.node.json" {
            Self::Node
        } else {
            Self::Bundled
        }
    }

    /// The `module` setting of a config of this role.
    const fn module(self) -> &'static str {
        match self {
            Self::Bundled => "esnext",
            Self::Node => "nodenext",
        }
    }

    /// The name of the `moduleResolution` check of a config of this role.
    const fn module_resolution_name(self) -> &'static str {
        match self {
            Self::Bundled => "moduleResolution is bundler",
            Self::Node => "moduleResolution unset, following module",
        }
    }

    /// Check a config's `moduleResolution`, `value`: `bundler` for bundled code, and for tooling files unset, so that
    /// it follows `module`.
    fn check_module_resolution(self, value: Option<&str>) -> Result<(), String> {
        match (self, value) {
            (Self::Bundled, value) => option_is("moduleResolution", value, "bundler"),
            (Self::Node, None) => Ok(()),
            (Self::Node, Some(value)) => Err(format!(
                "moduleResolution is {value:?}: leave it unset, so that it follows module \"nodenext\""
            )),
        }
    }
}

//
// Linting
//

/// typescript-eslint's `strictTypeChecked` config, as `eslint.config.ts` includes it, such as
/// `tseslint.configs.strictTypeChecked`. The variant ending in `Only`, which leaves out the rules of the configs it
/// builds on, doesn't count.
static STRICT_TYPE_CHECKED: LazyLock<Regex> = LazyLock::new(|| {
    #[expect(clippy::unwrap_used, reason = "the pattern is a valid constant")]
    Regex::new(r"\bstrictTypeChecked\b").unwrap()
});

/// typescript-eslint's `stylisticTypeChecked` config, as for [`STRICT_TYPE_CHECKED`].
static STYLISTIC_TYPE_CHECKED: LazyLock<Regex> = LazyLock::new(|| {
    #[expect(clippy::unwrap_used, reason = "the pattern is a valid constant")]
    Regex::new(r"\bstylisticTypeChecked\b").unwrap()
});

/// `projectService` enabled in the parser options, as `true` or an object of its options.
static PROJECT_SERVICE: LazyLock<Regex> = LazyLock::new(|| {
    #[expect(clippy::unwrap_used, reason = "the pattern is a valid constant")]
    Regex::new(r"\bprojectService\s*:\s*(?:true\b|\{)").unwrap()
});

/// An import of `eslint-config-prettier`, or of its `flat` entry point.
static CONFIG_PRETTIER_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    #[expect(clippy::unwrap_used, reason = "the pattern is a valid constant")]
    Regex::new(r#"\bfrom\s*["']eslint-config-prettier(?:/flat)?["']"#).unwrap()
});

/// The text of `eslint.config.ts` without its comments, so that a commented-out config, or one named in a note, doesn't
/// count. Strings are kept whole, so that a `//` in a URL doesn't start a comment; each comment becomes a space, or the
/// line breaks it spans. Regular expression literals aren't recognized, which a configuration rarely has.
fn eslint_config_code(text: &str) -> String {
    let mut code = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => {
                while chars.next_if(|&next| next != '\n').is_some() {}
                code.push(' ');
            }
            '/' if chars.peek() == Some(&'*') => {
                chars.next();
                let mut previous = ' ';
                for next in chars.by_ref() {
                    if previous == '*' && next == '/' {
                        break;
                    }
                    if next == '\n' {
                        code.push('\n');
                    }
                    previous = next;
                }
                code.push(' ');
            }
            '"' | '\'' | '`' => {
                code.push(c);
                while let Some(next) = chars.next() {
                    code.push(next);
                    if next == '\\' {
                        if let Some(escaped) = chars.next() {
                            code.push(escaped);
                        }
                    } else if next == c {
                        break;
                    }
                }
            }
            _ => code.push(c),
        }
    }
    code
}

/// The configuration files `ESLint` looks for, in the order it does.
const ESLINT_CONFIGS: [&str; 6] = [
    "eslint.config.js",
    "eslint.config.mjs",
    "eslint.config.cjs",
    ESLINT_CONFIG,
    "eslint.config.mts",
    "eslint.config.cts",
];

/// The `ESLint` configuration file the standard names.
const ESLINT_CONFIG: &str = "eslint.config.ts";

pub(crate) fn check_eslint(ctx: &ComponentContext, report: &mut Report) {
    // ESLint uses the first configuration file it finds, so another one before eslint.config.ts takes its place.
    if let Some(name) = ctx
        .first_existing(&ESLINT_CONFIGS)
        .filter(|name| *name != ESLINT_CONFIG)
    {
        report.should(
            "eslint-config-exists",
            format!("{ESLINT_CONFIG}: exists"),
            Outcome::issue(format!("ESLint uses {name} rather than {ESLINT_CONFIG}")),
        );
        return;
    }

    // An eslint.config.ts that can't be read, such as a directory, fails here, rather than leaving out the checks of
    // its contents.
    if let Some(text) = report.require_parsed("eslint-config", ESLINT_CONFIG, ctx.eslint_config()) {
        let code = eslint_config_code(text);
        for (id, name, pattern, message) in [
            (
                "eslint-strict-type-checked",
                "ESLint: includes typescript-eslint's strictTypeChecked",
                &STRICT_TYPE_CHECKED,
                "Doesn't include strictTypeChecked",
            ),
            (
                "eslint-stylistic-type-checked",
                "ESLint: includes typescript-eslint's stylisticTypeChecked",
                &STYLISTIC_TYPE_CHECKED,
                "Doesn't include stylisticTypeChecked",
            ),
            (
                "eslint-project-service",
                "ESLint: projectService enabled for type-aware rules",
                &PROJECT_SERVICE,
                "Doesn't enable projectService in the parser options",
            ),
            (
                "eslint-config-prettier",
                "ESLint: eslint-config-prettier turns off rules Prettier covers",
                &CONFIG_PRETTIER_IMPORT,
                "Doesn't import eslint-config-prettier",
            ),
        ] {
            report.should(
                id,
                name,
                if pattern.is_match(&code) {
                    Ok(())
                } else {
                    Err(message.to_owned())
                },
            );
        }
    }
}

//
// Formatting
//

/// The Prettier plugin that formats `package.json`, sorting its dependencies.
const PACKAGEJSON_PLUGIN: &str = "prettier-plugin-packagejson";

/// The line length the standards set for Prettier, as for Ruff's `line-length`.
const PRETTIER_PRINT_WIDTH: u64 = 120;

/// Where Prettier takes its configuration from, if not the standard's `.prettierrc`: the `prettier` key in
/// `package.json`, which it reads first, or another configuration file it finds before `.prettierrc`, as the first
/// that exists when `.prettierrc` doesn't.
fn other_prettier_config(ctx: &ComponentContext) -> Option<String> {
    if ctx
        .package_json()
        .as_ref_ok()
        .is_some_and(PackageJson::configures_prettier)
    {
        return Some("the prettier key in package.json".to_owned());
    }
    ctx.first_existing(&PRETTIER_CONFIGS)
        .filter(|name| *name != PRETTIER_CONFIG)
        .map(str::to_owned)
}

/// Check that no subdirectory has a Prettier configuration of its own, naming each that does and what Prettier uses
/// there, along with anything that kept a directory from being searched.
fn check_nested_prettier_configs(nested: &NestedPrettierConfigs) -> Outcome {
    let issues: Vec<String> = nested
        .configs
        .iter()
        .map(|config| {
            let directory = config.directory_label();
            let label = config.label();
            match config {
                NestedPrettierConfig::PackageJson(_) => format!(
                    "Prettier uses the prettier key in {label} rather than {PRETTIER_CONFIG} below {directory}"
                ),
                NestedPrettierConfig::File(_) => {
                    format!("Prettier uses {label} rather than {PRETTIER_CONFIG} below {directory}")
                }
            }
        })
        .chain(nested.errors.iter().cloned())
        .collect();
    if issues.is_empty() {
        Outcome::Pass
    } else {
        Outcome::issue(issues.join("; "))
    }
}

pub(crate) fn check_prettier(ctx: &ComponentContext, report: &mut Report) {
    // .prettierignore
    let ignore = file_exists(&ctx.path().join(".prettierignore"));

    let config = if let Some(other) = other_prettier_config(ctx) {
        report.should(
            "prettier-config-exists",
            ".prettierrc: exists",
            Outcome::issue(format!(
                "Prettier uses {other} rather than {PRETTIER_CONFIG}"
            )),
        );
        None
    } else {
        report.require_parsed("prettier-config", PRETTIER_CONFIG, ctx.prettier())
    };

    report.must(
        "prettier-ignore-exists",
        "Prettier: .prettierignore exists",
        ignore,
    );

    // Configuration below the component's root, which takes the place of .prettierrc for the files below it
    report.should(
        "prettier-config-nested",
        "Prettier: no configuration in subdirectories",
        check_nested_prettier_configs(ctx.nested_prettier_configs()),
    );

    let Some(config) = config else {
        return;
    };

    // Line length, as for Ruff
    report.should(
        "prettier-config-print-width",
        format!(".prettierrc: printWidth is {PRETTIER_PRINT_WIDTH}"),
        config.check_print_width(PRETTIER_PRINT_WIDTH),
    );

    // package.json formatting, which sorts its dependencies
    report.should(
        "prettier-plugin-packagejson",
        "Prettier: formats package.json with prettier-plugin-packagejson",
        if config.has_plugin(PACKAGEJSON_PLUGIN) {
            Ok(())
        } else {
            Err(format!(
                "{PACKAGEJSON_PLUGIN} isn't in .prettierrc's plugins"
            ))
        },
    );
}

//
// Scripts
//

pub(crate) fn check_scripts(ctx: &ComponentContext, report: &mut Report) {
    let Some(config) = ctx.package_json().as_ref_ok() else {
        return;
    };

    if config.scripts.is_none() {
        report.should(
            "package-json-scripts",
            "package.json: has scripts",
            Outcome::issue("No scripts defined in package.json"),
        );
        return;
    }

    report.should(
        "package-json-scripts",
        "package.json: has scripts",
        Outcome::Pass,
    );

    // Build script
    report.check(
        "package-json-script-build",
        "Scripts: has 'build' (tsc -b)",
        script_type_checks(config.script("build"), "build", solution_style(ctx)),
    );

    // Lint script
    report.should(
        "package-json-script-lint",
        "Scripts: has 'lint' (eslint with --max-warnings 0)",
        config.script("lint").map_or_else(
            || Err("Missing 'lint' script".to_owned()),
            lint_script_strict,
        ),
    );

    // Format script
    report.check(
        "package-json-script-format",
        "Scripts: has 'format' (prettier --check)",
        config.script("format").map_or_else(
            || Err(Issue::warn("Missing 'format' script")),
            format_script_checks,
        ),
    );

    // Type check script
    report.check(
        "package-json-script-typecheck",
        "Scripts: has 'typecheck' (tsc -b)",
        script_type_checks(config.script("typecheck"), "typecheck", solution_style(ctx)),
    );

    // Test script
    report.should(
        "package-json-script-test",
        "Scripts: has 'test'",
        if config.has_script("test") {
            Outcome::Pass
        } else {
            Outcome::issue("Missing 'test' script")
        },
    );
}

//
// prek integration
//

/// The IDs of TypeScript's language hooks, which the standard's hook table lists.
const LANGUAGE_HOOKS: [&str; 7] = [
    "pnpm-lock",
    "pnpm-peer-dependencies",
    "prettier",
    "eslint",
    "tsc",
    "vite-build",
    "vitest",
];

pub(crate) fn check_prek_hooks(ctx: &ProjectContext, report: &mut Report) {
    let Some(prek) = ctx.prek().as_ref_ok() else {
        return;
    };

    report.check(
        "typescript-prek-pnpm-lock",
        "TypeScript prek: pnpm-lock hook (pnpm install --frozen-lockfile)",
        prek.check_hook_command(
            "pnpm-lock",
            "",
            installs_frozen,
            "The pnpm-lock hook doesn't run pnpm install with --frozen-lockfile, so it updates a stale \
             pnpm-lock.yaml rather than failing on it",
        ),
    );
    report.check(
        "typescript-prek-pnpm-peer-dependencies",
        "TypeScript prek: pnpm-peer-dependencies hook",
        prek.check_commit_hook("pnpm-peer-dependencies"),
    );
    report.should(
        "typescript-prek-pinned-pnpm",
        "TypeScript prek: pnpm's own commands run the pinned pnpm",
        pnpm_hooks_pinned(prek),
    );
    report.check(
        "typescript-prek-eslint",
        "TypeScript prek: eslint hook (--max-warnings 0)",
        eslint_hooks(prek),
    );
    report.check(
        "typescript-prek-prettier",
        "TypeScript prek: prettier hook (--check)",
        prek.check_formatter_hook("prettier", "prettier", prettier_run),
    );
    report.check(
        "typescript-prek-tsc",
        "TypeScript prek: tsc hook (tsc -b)",
        tsc_hooks(prek, every_tsconfig_solution_style(ctx)),
    );
    report.check(
        "typescript-prek-vite-build",
        "TypeScript prek: vite-build hook",
        prek.check_commit_hook("vite-build"),
    );
    report.check(
        "typescript-prek-vitest",
        "TypeScript prek: vitest hook (with coverage)",
        vitest_hooks(prek),
    );
    report.should(
        "typescript-prek-local-hooks",
        "TypeScript prek: language hooks are local, system, take no file names and run their tools directly",
        prek.check_language_hooks(&LANGUAGE_HOOKS),
    );
}

//
// CI integration
//

/// Whether a command's words run a Vite build: `vite build`, directly or through `pnpm exec`, or the `build` script,
/// which runs it after `tsc -b`. CI sets the job's working directory for a component in a subdirectory, so pnpm options
/// before the script, such as `--dir`, aren't recognized.
fn vite_build(words: &[&str]) -> bool {
    runs_program(words, "vite", &["build"])
        || runs_program(words, "pnpm", &["build"])
        || runs_program(words, "pnpm", &["run", "build"])
}

pub(crate) fn check_ci(ctx: &ProjectContext, report: &mut Report) {
    let ConfigStatus::Ok(workflow) = ctx.ci_workflow() else {
        return;
    };

    // Peer dependencies
    report.must(
        "typescript-ci-pnpm-peer-dependencies",
        "TypeScript CI: peer dependencies",
        workflow.runs(checks_peer_dependencies),
    );

    // Lint step
    report.check(
        "typescript-ci-lint",
        "TypeScript CI: lint check (--max-warnings 0)",
        eslint_in_ci(workflow),
    );

    // Format check
    report.check(
        "typescript-ci-format",
        "TypeScript CI: format check",
        workflow.check_formatter("prettier", prettier_run),
    );

    // Type check
    report.check(
        "typescript-ci-tsc",
        "TypeScript CI: type check (tsc -b)",
        tsc_in_ci(workflow, every_tsconfig_solution_style(ctx)),
    );

    // Tests
    report.check(
        "typescript-ci-test",
        "TypeScript CI: tests (with coverage)",
        vitest_in_ci(workflow),
    );
    report.should(
        "typescript-ci-vitest-color",
        "TypeScript CI: vitest runs without FORCE_COLOR",
        vitest_without_force_color(workflow),
    );

    // Build
    report.must(
        "typescript-ci-vite-build",
        "TypeScript CI: Vite build",
        workflow.runs(vite_build),
    );
}

/// Whether a command's words run `prettier`, and if so how: with `--check`, which fails on unformatted files instead
/// of rewriting them, with its short form `-c` or with `--list-different` (or `-l`), which fail on them too, with
/// `--write` (or `-w`), which rewrites them, or with none of them, when Prettier only prints the formatted files.
fn prettier_run(words: &[&str]) -> Option<FormatterRun> {
    let args = program_args(words, "prettier")?;
    let run = FormatterRun::from_args(args, &["--check"], &["-c", "--list-different", "-l"]);
    Some(
        if run == FormatterRun::Rewrites && !args.iter().any(|&arg| arg == "--write" || arg == "-w")
        {
            FormatterRun::Prints
        } else {
            run
        },
    )
}

/// Whether a command's words run `eslint`, and if so, whether with `--max-warnings 0`, which fails on warnings as well as
/// errors.
fn eslint_max_warnings_zero(words: &[&str]) -> Option<bool> {
    let mut args = program_args(words, "eslint")?.iter();
    let mut strict = false;
    while let Some(&arg) = args.next() {
        let value = if arg == "--max-warnings" {
            args.next().copied()
        } else {
            arg.strip_prefix("--max-warnings=")
        };
        if let Some(value) = value {
            // ESLint takes the last value given.
            strict = value == "0";
        }
    }
    Some(strict)
}

/// Whether a `lint` script fails on warnings from `eslint`: each command of it that runs `eslint` passes
/// `--max-warnings 0`. A script that doesn't run `eslint` itself, such as one running another script, isn't judged.
fn lint_script_strict(script: &str) -> Result<(), String> {
    if commands(script)
        .iter()
        .map(Command::words)
        .any(|words| eslint_max_warnings_zero(&words) == Some(false))
    {
        Err("The lint script runs eslint without --max-warnings 0".to_owned())
    } else {
        Ok(())
    }
}

/// Whether a `format` script checks the formatting rather than rewriting files: each command of it that runs
/// `prettier` does so with `--check`. A script that doesn't run `prettier` itself, such as one running another script,
/// isn't judged.
fn format_script_checks(script: &str) -> Result<(), Issue> {
    let runs: Vec<_> = commands(script)
        .iter()
        .map(Command::words)
        .filter_map(|words| prettier_run(&words))
        .collect();
    FormatterRun::check_each(
        &runs,
        "prettier",
        Issue::warn("The format script runs prettier without --check, so it rewrites files"),
    )
}

/// Check that each `eslint` hook passes `--max-warnings 0`, as [`eslint_hook_strict`] tells, since each may lint another
/// component.
fn eslint_hooks(prek: &PrekConfig) -> Result<(), Issue> {
    if prek
        .commit_hooks("eslint")?
        .into_iter()
        .all(eslint_hook_strict)
    {
        Ok(())
    } else {
        Err(Issue::warn("The eslint hook doesn't pass --max-warnings 0"))
    }
}

/// Whether an `eslint` hook passes `--max-warnings 0`, in its entry or the args prek appends to it. A hook without
/// an entry, as a remote hook may leave it to the hook's repository, is taken to run `eslint`.
fn eslint_hook_strict(hook: &PrekHook) -> bool {
    hook.map_command("eslint", eslint_max_warnings_zero) == Some(true)
}

/// Check that some step runs `eslint` with `--max-warnings 0`. A step running the `lint` script doesn't count, since the
/// flag would have to be found in the script of the right component.
fn eslint_in_ci(workflow: &Workflow) -> Result<(), Issue> {
    let runs = workflow.filter_map_commands(eslint_max_warnings_zero);
    if runs.contains(&true) {
        Ok(())
    } else if !runs.is_empty() {
        Err(Issue::warn("ESLint runs without --max-warnings 0"))
    } else if workflow.runs_command("pnpm lint") || workflow.runs_command("pnpm run lint") {
        Err(Issue::warn(
            "CI runs the lint script rather than eslint with --max-warnings 0",
        ))
    } else {
        Err(Issue::fail("No step runs eslint"))
    }
}

/// Whether a command's words run `vitest`, and if so, whether with `--coverage`, which reports the lines the tests
/// miss.
fn vitest_coverage(words: &[&str]) -> Option<bool> {
    program_args(words, "vitest").map(|args| args.contains(&"--coverage"))
}

/// Check that each `vitest` hook runs `vitest` with `--coverage`, in its entry or the args prek appends to it, since
/// each may test another component. A hook without an entry of its own, as a remote hook may leave it to the hook's
/// repository, warns, since norms can't see its arguments.
fn vitest_hooks(config: &PrekConfig) -> Result<(), Issue> {
    let mut issues: Vec<Issue> = config
        .commit_hooks("vitest")?
        .into_iter()
        .filter_map(|hook| {
            if hook.entry.is_none() {
                Some(Issue::warn(
                    "The vitest hook sets no entry, so norms can't see whether it reports coverage",
                ))
            } else if hook.map_command("vitest", vitest_coverage) == Some(true) {
                None
            } else {
                Some(Issue::warn("The vitest hook doesn't pass --coverage"))
            }
        })
        .collect();
    issues.sort_by(|a, b| a.message.cmp(&b.message));
    issues.dedup();
    Issue::combine(issues)
}

/// Check that no job runs vitest with `FORCE_COLOR` set to a value that forces color: any but `0` or `false`. Between
/// them, the libraries tests color with read every other value so: Node's own `util` takes `''`, `1`, `true`, `2` and
/// `3`, chalk any number, and picocolors any value. The tests inherit it, so output they compare, such as
/// `util.styleText()`'s, gains escape codes in CI alone. vitest has no option of its own to color its output instead.
fn vitest_without_force_color(workflow: &Workflow) -> Result<(), String> {
    let jobs = workflow.jobs_running_with(
        "FORCE_COLOR",
        |value| !matches!(value, "0" | "false"),
        "vitest",
    );
    if jobs.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "Jobs that run vitest with FORCE_COLOR, which the tests inherit, so output they compare, such as \
             util.styleText()'s, gains escape codes in CI alone: {}",
            jobs.join(", ")
        ))
    }
}

/// Check that some step runs `vitest` with `--coverage`. A step running the `test` script doesn't count, since the flag
/// would have to be found in the script of the right component.
fn vitest_in_ci(workflow: &Workflow) -> Result<(), Issue> {
    let runs = workflow.filter_map_commands(vitest_coverage);
    if runs.contains(&true) {
        Ok(())
    } else if !runs.is_empty() {
        Err(Issue::warn("No step runs vitest with --coverage"))
    } else if workflow.runs_command("pnpm test") || workflow.runs_command("pnpm run test") {
        Err(Issue::warn(
            "CI runs the test script rather than vitest with --coverage",
        ))
    } else {
        Err(Issue::fail("No step runs vitest"))
    }
}

/// Whether a command's words run `tsc`, and if so, whether in build mode, with `-b` (or `--build`). Only build mode
/// follows the references of a solution-style `tsconfig.json`, which lists no files of its own, so `tsc` without it
/// checks nothing.
fn tsc_builds(words: &[&str]) -> Option<bool> {
    program_args(words, "tsc").map(|args| args.iter().any(|arg| matches!(*arg, "-b" | "--build")))
}

/// The issue of a `tsc` run outside build mode: a failure if `solution_style`, when the `tsconfig.json` it reads
/// references the configs and lists no files of its own, so that it checks nothing, and otherwise a warning, since a
/// single config is still checked, though not as the standard runs it.
fn tsc_without_build(solution_style: bool) -> Issue {
    if solution_style {
        Issue::fail(
            "tsc runs without -b, so it checks none of the configs tsconfig.json references",
        )
    } else {
        Issue::warn("tsc runs without -b, the build mode the standard runs it in")
    }
}

/// Whether the component's `tsconfig.json` is solution-style, as the standard's is.
fn solution_style(ctx: &ComponentContext) -> bool {
    ctx.tsconfig()
        .as_ref_ok()
        .is_some_and(TsConfig::is_solution_style)
}

/// Whether the project has TypeScript components and every one's `tsconfig.json` is solution-style, so that a hook or
/// CI step running `tsc` outside build mode checks nothing, whichever component it runs in.
fn every_tsconfig_solution_style(ctx: &ProjectContext) -> bool {
    let mut components = ctx
        .component_contexts()
        .iter()
        .filter(|component| component.component().language == Language::TypeScript)
        .peekable();
    components.peek().is_some() && components.all(solution_style)
}

/// Check that a script, named `name`, exists, a warning if not, and that each command of it that runs `tsc` does so in
/// build mode, as [`tsc_builds`] tells. `solution_style` tells whether the component's `tsconfig.json` is.
fn script_type_checks(script: Option<&str>, name: &str, solution_style: bool) -> Result<(), Issue> {
    let script = script.ok_or_else(|| Issue::warn(format!("Missing '{name}' script")))?;
    if commands(script)
        .iter()
        .map(Command::words)
        .any(|words| tsc_builds(&words) == Some(false))
    {
        Err(tsc_without_build(solution_style))
    } else {
        Ok(())
    }
}

/// Check that each `tsc` hook runs `tsc` in build mode, as [`tsc_builds`] tells. A hook that runs it nowhere norms can
/// see warns, as does one without an entry of its own, as a remote hook may leave it to the hook's repository.
/// `solution_style` tells whether every component's `tsconfig.json` is.
fn tsc_hooks(config: &PrekConfig, solution_style: bool) -> Result<(), Issue> {
    let issues = config.commit_hooks("tsc")?.into_iter().map(|hook| {
        if hook.entry.is_none() {
            return Err(Issue::warn(
                "The tsc hook sets no entry, so norms can't see whether it runs in build mode",
            ));
        }
        match hook.map_command("tsc", tsc_builds) {
            None => Err(Issue::warn("The tsc hook doesn't run tsc")),
            Some(false) => Err(tsc_without_build(solution_style)),
            Some(true) => Ok(()),
        }
    });
    Issue::combine(issues.filter_map(Result::err))
}

/// Check that some step runs `tsc`, and that each that does runs it in build mode, as [`tsc_builds`] tells, since each
/// may check another component. `solution_style` tells whether every component's `tsconfig.json` is.
fn tsc_in_ci(workflow: &Workflow, solution_style: bool) -> Result<(), Issue> {
    let runs = workflow.filter_map_commands(tsc_builds);
    if runs.is_empty() {
        Err(Issue::fail("No step runs tsc"))
    } else if runs.contains(&false) {
        Err(tsc_without_build(solution_style))
    } else {
        Ok(())
    }
}

/// Check that the hooks running pnpm's own commands, `pnpm-lock` and `pnpm-peer-dependencies`, run the pnpm that
/// `devEngines` pins. pnpm switches to that version only in the directory it starts in, so in a component in a
/// subdirectory, `pnpm --dir <path> install` runs whichever pnpm is installed, and `pnpm --dir <path> exec pnpm
/// install` the pinned one.
fn pnpm_hooks_pinned(prek: &PrekConfig) -> Result<(), String> {
    let unpinned: Vec<&str> = ["pnpm-lock", "pnpm-peer-dependencies"]
        .into_iter()
        .filter(|id| {
            prek.commit_hooks(id).is_ok_and(|hooks| {
                hooks.iter().any(|hook| {
                    hook.map_command("", |words| runs_unpinned_pnpm(words).then_some(()))
                        .is_some()
                })
            })
        })
        .collect();
    if unpinned.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} run pnpm with --dir rather than through exec pnpm, so they run the pnpm installed globally rather \
             than the one devEngines pins",
            unpinned.join(" and ")
        ))
    }
}

/// Whether a command's words run one of pnpm's own commands in another directory, with `--dir` or `-C`, other than
/// through `exec`, as [`pnpm_hooks_pinned`] describes.
fn runs_unpinned_pnpm(words: &[&str]) -> bool {
    program_args(words, "pnpm").is_some_and(|rest| {
        rest.iter()
            .any(|word| matches!(*word, "--dir" | "-C") || word.starts_with("--dir="))
            && !rest.contains(&"exec")
    })
}

/// Whether a command's words install with `pnpm install --frozen-lockfile`, which fails on a stale `pnpm-lock.yaml`
/// rather than updating it, as for [`checks_peer_dependencies`].
fn installs_frozen(words: &[&str]) -> bool {
    program_args(words, "pnpm").is_some_and(|rest| {
        rest.iter().any(|word| matches!(*word, "install" | "i"))
            && rest.contains(&"--frozen-lockfile")
    })
}

/// Whether a command's words check peer dependencies with `pnpm peers check`, which may follow pnpm options such as
/// `--dir`, or a second `pnpm` run through `exec`.
fn checks_peer_dependencies(words: &[&str]) -> bool {
    program_args(words, "pnpm")
        .is_some_and(|rest| rest.windows(2).any(|pair| pair == ["peers", "check"]))
}

/// Check that `audit.yaml` runs `pnpm audit`.
pub(crate) fn check_audit(ctx: &ProjectContext, report: &mut Report) {
    let ConfigStatus::Ok(workflow) = ctx.audit_workflow() else {
        return;
    };

    report.must(
        "typescript-audit-pnpm",
        "TypeScript audit: pnpm audit",
        workflow.runs_command("pnpm audit"),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Component, Language, Status};

    #[test]
    fn boolean_compiler_options_are_enabled() {
        assert_eq!(option_enabled("erasableSyntaxOnly", Some(true)), Ok(()));
        assert_eq!(
            option_enabled("erasableSyntaxOnly", Some(false)),
            Err("erasableSyntaxOnly is false".to_owned())
        );
        assert_eq!(
            option_enabled("erasableSyntaxOnly", None),
            Err("Missing erasableSyntaxOnly".to_owned())
        );
    }

    #[test]
    fn module_detection_is_force_in_any_case() {
        for value in ["force", "Force"] {
            assert_eq!(check_module_detection(Some(value)), Ok(()), "{value}");
        }
        assert_eq!(
            check_module_detection(Some("auto")),
            Err("moduleDetection is \"auto\", not \"force\"".to_owned())
        );
        assert_eq!(
            check_module_detection(None),
            Err("Missing moduleDetection".to_owned())
        );
    }

    #[test]
    fn single_tsconfig_warns() {
        let config: TsConfig = serde_json::from_str(
            r#"{"compilerOptions": {"strict": true, "module": "esnext", "moduleResolution": "bundler"}}"#,
        )
        .unwrap();
        let mut report = Report::new(std::path::PathBuf::new(), Vec::new());
        check_tsconfig_single(&config, &mut report);
        let warned: Vec<_> = report
            .results
            .iter()
            .filter(|result| result.status == Status::Warn)
            .map(|result| result.id.as_str())
            .collect();
        assert!(
            warned.contains(&"tsconfig-project-references"),
            "{warned:?}"
        );
        // The config's own options are still checked.
        assert!(
            report
                .results
                .iter()
                .any(|result| result.id == "tsconfig-module" && result.status == Status::Pass),
            "{:?}",
            report.results
        );

        assert_eq!(
            check_references([
                "tsconfig.app.json",
                "tsconfig.node.json",
                "tsconfig.test.json"
            ]),
            Ok(())
        );
        assert_eq!(
            check_references(["tsconfig.app.json"]),
            Err("tsconfig.json doesn't reference tsconfig.node.json".to_owned())
        );
        assert_eq!(
            check_references([]),
            Err(
                "tsconfig.json doesn't reference tsconfig.app.json or tsconfig.node.json"
                    .to_owned()
            )
        );
    }

    #[test]
    fn target_and_lib_are_es2022_or_newer() {
        for (value, year) in [
            ("ES2022", Some(2022)),
            ("es2025", Some(2025)),
            ("ESNext", Some(u32::MAX)),
            ("ES6", Some(2015)),
            ("es7", Some(2016)),
            ("ES5", Some(2009)),
            ("es2023.array", None),
            ("DOM", None),
            ("esnext.disposable", None),
        ] {
            assert_eq!(es_year(value), year, "{value}");
        }

        for target in [None, Some("ES2022"), Some("esnext"), Some("unknown")] {
            assert_eq!(check_target(target), Ok(()), "{target:?}");
        }
        assert_eq!(
            check_target(Some("ES2020")),
            Err("target is \"ES2020\", older than ES2022".to_owned())
        );

        let lib = |entries: &[&str]| {
            check_lib(Some(
                &entries
                    .iter()
                    .map(|&entry| entry.to_owned())
                    .collect::<Vec<_>>(),
            ))
        };
        assert_eq!(check_lib(None), Ok(()));
        assert_eq!(lib(&["ES2022", "DOM", "DOM.Iterable"]), Ok(()));
        assert_eq!(lib(&["ES2020", "ES2025"]), Ok(()));
        assert_eq!(lib(&["DOM"]), Ok(()));
        assert_eq!(
            lib(&["ES2020", "ES2023.Array", "DOM"]),
            Err("lib's newest ECMAScript version is \"ES2020\", older than ES2022".to_owned())
        );
    }

    #[test]
    fn module_settings_follow_the_config_role() {
        assert_eq!(ConfigRole::of("tsconfig.app.json"), ConfigRole::Bundled);
        assert_eq!(ConfigRole::of("tsconfig.json"), ConfigRole::Bundled);
        assert_eq!(ConfigRole::of("tsconfig.node.json"), ConfigRole::Node);

        assert_eq!(option_is("module", Some("ESNext"), "esnext"), Ok(()));
        assert_eq!(
            option_is("module", Some("ES2022"), "esnext"),
            Err("module is \"ES2022\", not \"esnext\"".to_owned())
        );

        let bundled = |value| ConfigRole::Bundled.check_module_resolution(value);
        assert_eq!(bundled(Some("Bundler")), Ok(()));
        assert_eq!(
            bundled(Some("nodenext")),
            Err("moduleResolution is \"nodenext\", not \"bundler\"".to_owned())
        );
        assert_eq!(bundled(None), Err("Missing moduleResolution".to_owned()));

        let node = |value| ConfigRole::Node.check_module_resolution(value);
        assert_eq!(node(None), Ok(()));
        assert_eq!(
            node(Some("NodeNext")),
            Err(
                "moduleResolution is \"NodeNext\": leave it unset, so that it follows module \"nodenext\""
                    .to_owned()
            )
        );
        assert_eq!(
            node(Some("bundler")),
            Err(
                "moduleResolution is \"bundler\": leave it unset, so that it follows module \"nodenext\""
                    .to_owned()
            )
        );
    }

    #[test]
    fn eslint_fails_on_warnings_with_max_warnings_zero() {
        let strict = |line: &str| {
            let words: Vec<&str> = line.split_whitespace().collect();
            eslint_max_warnings_zero(&words)
        };
        for line in [
            "pnpm exec eslint . --max-warnings 0",
            "node_modules/.bin/eslint --max-warnings=0 src",
            "eslint --max-warnings 10 . --max-warnings 0",
        ] {
            assert_eq!(strict(line), Some(true), "{line}");
        }
        for line in [
            "pnpm exec eslint .",
            "eslint . --max-warnings 10",
            "eslint . --max-warnings",
            "eslint --max-warnings 0 . --max-warnings=5",
        ] {
            assert_eq!(strict(line), Some(false), "{line}");
        }
        assert_eq!(strict("pnpm lint --max-warnings 0"), None);

        let hook = |entry: Option<&str>, args: &[&str]| PrekHook {
            id: "eslint".to_owned(),
            entry: entry.map(str::to_owned),
            args: args.iter().map(|&arg| arg.to_owned()).collect(),
            ..PrekHook::default()
        };
        assert!(eslint_hook_strict(&hook(
            Some("pnpm exec eslint . --max-warnings 0"),
            &[]
        )));
        assert!(eslint_hook_strict(&hook(
            Some("pnpm exec eslint ."),
            &["--max-warnings=0"]
        )));
        assert!(eslint_hook_strict(&hook(None, &["--max-warnings", "0"])));
        assert!(!eslint_hook_strict(&hook(Some("pnpm exec eslint ."), &[])));
        assert!(!eslint_hook_strict(&hook(None, &[])));
        for script in [
            "eslint . --max-warnings 0",
            "eslint . --max-warnings=0 && prettier --check .",
            "pnpm run lint:all",
        ] {
            assert_eq!(lint_script_strict(script), Ok(()), "{script}");
        }
        for script in ["eslint .", "tsc -b && eslint . --max-warnings 5"] {
            assert!(lint_script_strict(script).is_err(), "{script}");
        }
        assert!(!eslint_hook_strict(&hook(
            Some("pnpm exec eslint '--max-warnings 0'"),
            &[]
        )));
        // Each copy of the hook, as for another component, must pass it.
        let hooks = |entries: &[&str]| {
            eslint_hooks(&PrekConfig::with_repo(
                "local",
                entries.iter().map(|entry| hook(Some(entry), &[])).collect(),
            ))
        };
        assert_eq!(
            hooks(&[
                "pnpm --dir web exec eslint . --max-warnings 0",
                "pnpm --dir admin exec eslint . --max-warnings 0"
            ]),
            Ok(())
        );
        assert_eq!(
            hooks(&[
                "pnpm --dir web exec eslint . --max-warnings 0",
                "pnpm --dir admin exec eslint ."
            ]),
            Err(Issue::warn("The eslint hook doesn't pass --max-warnings 0"))
        );

        let workflow = |run: &str| -> Workflow {
            serde_saphyr::from_str(&format!("jobs:\n  lint:\n    steps:\n      - run: {run}\n"))
                .unwrap()
        };
        assert_eq!(
            eslint_in_ci(&workflow("pnpm exec eslint . --max-warnings 0")),
            Ok(())
        );
        assert_eq!(
            eslint_in_ci(&workflow("pnpm exec eslint .")),
            Err(Issue::warn("ESLint runs without --max-warnings 0"))
        );
        assert_eq!(
            eslint_in_ci(&workflow("pnpm run lint")),
            Err(Issue::warn(
                "CI runs the lint script rather than eslint with --max-warnings 0"
            ))
        );
        assert_eq!(
            eslint_in_ci(&workflow("pnpm exec tsc -b")),
            Err(Issue::fail("No step runs eslint"))
        );
    }

    #[test]
    fn eslint_config_includes_the_typed_configs() {
        let code = eslint_config_code(
            "export default defineConfig(\n    ...tseslint.configs.strictTypeChecked,\n    \
             tseslint.configs.stylisticTypeCheckedOnly,\n    // tseslint.configs.stylisticTypeChecked,\n);\n",
        );
        assert!(STRICT_TYPE_CHECKED.is_match(&code));
        assert!(!STYLISTIC_TYPE_CHECKED.is_match(&code));
        assert!(!STRICT_TYPE_CHECKED.is_match("tseslint.configs.strictTypeCheckedOnly"));

        for text in [
            "parserOptions: { projectService: true }",
            "projectService:true,",
            "projectService: {\n    allowDefaultProject: [\"*.js\"],\n}",
        ] {
            assert!(PROJECT_SERVICE.is_match(text), "{text}");
        }
        for text in [
            "parserOptions: { project: true }",
            "projectService: false",
            "// projectService: true",
            "project: true, // not projectService: true yet",
            "/* projectService: true,\n */ project: true",
        ] {
            assert!(
                !PROJECT_SERVICE.is_match(&eslint_config_code(text)),
                "{text}"
            );
        }
    }

    #[test]
    fn eslint_config_code_drops_comments_but_not_strings() {
        assert_eq!(
            eslint_config_code("a, // b\nc, /* d\ne */ f, /**/g"),
            "a,  \nc, \n  f,  g"
        );
        for text in [
            "url: \"https://example.com\", x",
            "glob: '**/*.js', x",
            "s: `a /* b */ c`, x",
            "q: \"a \\\" // b\", x",
        ] {
            assert_eq!(eslint_config_code(text), text, "{text}");
        }
        assert_eq!(eslint_config_code("/* never closed"), " ");
    }

    #[test]
    fn eslint_config_imports_eslint_config_prettier() {
        for code in [
            "import prettier from \"eslint-config-prettier\";",
            "import prettier from 'eslint-config-prettier/flat';",
        ] {
            assert!(CONFIG_PRETTIER_IMPORT.is_match(code), "{code}");
        }
        for code in [
            "import prettier from \"eslint-plugin-prettier/recommended\";",
            "import prettier from \"eslint-config-prettier-extended\";",
        ] {
            assert!(!CONFIG_PRETTIER_IMPORT.is_match(code), "{code}");
        }
    }

    #[test]
    fn pnpm_runs_its_own_commands_elsewhere_through_exec() {
        let unpinned =
            |line: &str| runs_unpinned_pnpm(&line.split_whitespace().collect::<Vec<_>>());
        for line in [
            "pnpm --dir web install --frozen-lockfile",
            "pnpm -C web peers check",
            "pnpm --dir=web install",
        ] {
            assert!(unpinned(line), "{line}");
        }
        for line in [
            "pnpm --dir web exec pnpm install --frozen-lockfile",
            "pnpm install --frozen-lockfile",
            "pnpm peers check",
        ] {
            assert!(!unpinned(line), "{line}");
        }
    }

    #[test]
    fn lock_file_is_checked_by_a_frozen_install() {
        let checks = |line: &str| installs_frozen(&line.split_whitespace().collect::<Vec<_>>());
        for line in [
            "pnpm install --frozen-lockfile",
            "pnpm --dir web exec pnpm install --frozen-lockfile",
            "pnpm i --frozen-lockfile",
        ] {
            assert!(checks(line), "{line}");
        }
        for line in [
            "pnpm install",
            "pnpm peers check",
            "npm install --frozen-lockfile",
        ] {
            assert!(!checks(line), "{line}");
        }
    }

    #[test]
    fn peer_dependencies_are_checked_by_pnpm_peers_check() {
        let checks = |line: &str| {
            let words: Vec<&str> = line.split_whitespace().collect();
            checks_peer_dependencies(&words)
        };
        for line in [
            "pnpm peers check",
            "pnpm --dir frontend exec pnpm peers check",
            "corepack pnpm peers check --json",
        ] {
            assert!(checks(line), "{line}");
        }
        for line in [
            "pnpm peers",
            "peers check",
            "pnpm install --frozen-lockfile",
        ] {
            assert!(!checks(line), "{line}");
        }
    }

    #[test]
    fn vite_build_runs_vite_or_the_build_script() {
        let runs = |line: &str| {
            commands(line)
                .iter()
                .any(|command| vite_build(&command.words()))
        };
        for line in [
            "pnpm exec vite build",
            "vite build --mode production",
            "pnpm run build",
            "pnpm install && pnpm build",
            "npx vite@7.1.0 build",
        ] {
            assert!(runs(line), "{line}");
        }
        for line in [
            "pnpm run build:docs",
            "pnpm build-storybook",
            "vite preview",
            "pnpm exec vite",
            "echo 'vite build'",
            "pnpm install # then pnpm build",
        ] {
            assert!(!runs(line), "{line}");
        }
    }

    #[test]
    fn format_script_checks_with_check() {
        for script in [
            "prettier --check .",
            "prettier --check . && prettier --check docs",
            "pnpm run format:all",
        ] {
            assert_eq!(format_script_checks(script), Ok(()), "{script}");
        }
        assert_eq!(
            format_script_checks("prettier --write ."),
            Err(Issue::warn(
                "The format script runs prettier without --check, so it rewrites files"
            ))
        );
        assert_eq!(
            format_script_checks("prettier --check . && prettier -l docs"),
            Err(Issue::warn("prettier runs with -l rather than --check"))
        );
        assert_eq!(
            format_script_checks("prettier ."),
            Err(Issue::fail(
                "prettier runs without --check or --write, so it only prints the formatted files and fails on none"
            ))
        );
    }

    #[test]
    fn prettier_in_ci_checks_rather_than_writes() {
        let checks = |line: &str| prettier_run(&line.split_whitespace().collect::<Vec<_>>());
        for line in [
            "pnpm exec prettier --check .",
            "node_modules/.bin/prettier . --check",
        ] {
            assert_eq!(checks(line), Some(FormatterRun::Checks), "{line}");
        }
        assert_eq!(
            checks("prettier -c src"),
            Some(FormatterRun::ChecksWith("-c"))
        );
        assert_eq!(
            checks("prettier --list-different ."),
            Some(FormatterRun::ChecksWith("--list-different"))
        );
        assert_eq!(
            checks("pnpm exec prettier -l ."),
            Some(FormatterRun::ChecksWith("-l"))
        );
        for line in ["pnpm exec prettier --write .", "prettier -w src"] {
            assert_eq!(checks(line), Some(FormatterRun::Rewrites), "{line}");
        }
        assert_eq!(checks("prettier ."), Some(FormatterRun::Prints));
        assert_eq!(
            FormatterRun::check(&[FormatterRun::Prints], "prettier", Issue::warn("rewrites")),
            Err(Issue::fail(
                "prettier runs without --check or --write, so it only prints the formatted files and fails on none"
            ))
        );
        assert_eq!(
            FormatterRun::check(
                &[FormatterRun::Prints, FormatterRun::Rewrites],
                "prettier",
                Issue::warn("rewrites")
            ),
            Err(Issue::warn("rewrites"))
        );
        for line in [
            "pnpm format",
            "pnpm exec eslint --check .",
            "echo prettier-check",
        ] {
            assert_eq!(checks(line), None, "{line}");
        }
    }

    #[test]
    fn vitest_runs_without_force_color() {
        let check = |env: &str, run: &str| {
            let yaml = format!(
                "jobs:\n  vitest:\n    {env}steps:\n      - run: {run}\n  eslint:\n    env: {{FORCE_COLOR: '1'}}\n    \
                 steps:\n      - run: pnpm exec eslint .\n"
            );
            vitest_without_force_color(&serde_saphyr::from_str(&yaml).expect("workflow parses"))
        };
        assert_eq!(check("", "pnpm exec vitest run --coverage"), Ok(()));
        // Some library the tests use forces color for any value but 0 or false, an empty one included.
        for value in ["0", "false"] {
            assert_eq!(
                check(
                    &format!("env: {{FORCE_COLOR: '{value}'}}\n    "),
                    "pnpm exec vitest run"
                ),
                Ok(())
            );
        }
        for (env, run) in [
            ("env: {FORCE_COLOR: '1'}\n    ", "pnpm exec vitest run"),
            (
                "env: {FORCE_COLOR: ''}\n    ",
                "pnpm --dir web exec vitest run",
            ),
            ("", "FORCE_COLOR=3 pnpm exec vitest run"),
        ] {
            assert_eq!(
                check(env, run),
                Err("Jobs that run vitest with FORCE_COLOR, which the tests inherit, so output they compare, such \
                     as util.styleText()'s, gains escape codes in CI alone: vitest"
                    .to_owned()),
                "{env}{run}"
            );
        }
    }

    #[test]
    fn vitest_reports_coverage() {
        let coverage = |line: &str| vitest_coverage(&line.split_whitespace().collect::<Vec<_>>());
        assert_eq!(coverage("pnpm exec vitest run --coverage"), Some(true));
        assert_eq!(
            coverage("pnpm --dir web exec vitest run --coverage"),
            Some(true)
        );
        assert_eq!(coverage("pnpm exec vitest run"), Some(false));
        assert_eq!(coverage("pnpm test"), None);

        let ci = |run: &str| {
            let yaml = format!("jobs:\n  vitest:\n    steps:\n      - run: {run}\n");
            vitest_in_ci(&serde_saphyr::from_str(&yaml).expect("workflow parses"))
        };
        assert_eq!(ci("pnpm exec vitest run --coverage"), Ok(()));
        assert_eq!(
            ci("pnpm exec vitest run"),
            Err(Issue::warn("No step runs vitest with --coverage"))
        );
        assert_eq!(
            ci("pnpm run test"),
            Err(Issue::warn(
                "CI runs the test script rather than vitest with --coverage"
            ))
        );
        assert_eq!(ci("pnpm build"), Err(Issue::fail("No step runs vitest")));

        let vitest = |entry: &str, args: &[&str]| {
            vitest_hooks(&PrekConfig::with_repo(
                "local",
                vec![PrekHook {
                    args: args.iter().map(|arg| (*arg).to_owned()).collect(),
                    ..PrekHook::new("vitest", Some(entry))
                }],
            ))
        };
        assert_eq!(vitest("pnpm exec vitest run --coverage", &[]), Ok(()));
        // prek appends the args to the entry.
        assert_eq!(vitest("pnpm exec vitest run", &["--coverage"]), Ok(()));
        assert_eq!(
            vitest("pnpm exec vitest run", &[]),
            Err(Issue::warn("The vitest hook doesn't pass --coverage"))
        );
        // Each copy of the hook, as for another component, must report coverage.
        assert_eq!(
            vitest_hooks(&PrekConfig::with_repo(
                "local",
                vec![
                    PrekHook::new("vitest", Some("pnpm exec vitest run")),
                    PrekHook::new("vitest", Some("pnpm --dir web exec vitest run --coverage")),
                    PrekHook::new("vitest", Some("pnpm --dir admin exec vitest run")),
                ]
            )),
            Err(Issue::warn("The vitest hook doesn't pass --coverage"))
        );
        assert_eq!(
            vitest_hooks(&PrekConfig::with_repo(
                "https://example.com/hooks",
                vec![PrekHook::new("vitest", None)]
            )),
            Err(Issue::warn(
                "The vitest hook sets no entry, so norms can't see whether it reports coverage"
            ))
        );
    }

    #[test]
    fn tsc_runs_in_build_mode() {
        let builds = |line: &str| tsc_builds(&line.split_whitespace().collect::<Vec<_>>());
        for line in [
            "pnpm exec tsc -b --noEmit",
            "pnpm --dir frontend exec tsc --build --noEmit",
            "node_modules/.bin/tsc -b",
        ] {
            assert_eq!(builds(line), Some(true), "{line}");
        }
        for line in ["pnpm exec tsc --noEmit", "tsc -p tsconfig.app.json"] {
            assert_eq!(builds(line), Some(false), "{line}");
        }
        for line in ["pnpm typecheck", "echo tsconfig"] {
            assert_eq!(builds(line), None, "{line}");
        }

        assert_eq!(
            script_type_checks(Some("tsc -b --noEmit"), "typecheck", true),
            Ok(())
        );
        assert_eq!(
            script_type_checks(Some("tsc -b && vite build"), "build", true),
            Ok(())
        );
        // A script that doesn't run tsc itself isn't judged.
        assert_eq!(
            script_type_checks(Some("vite build"), "build", true),
            Ok(())
        );
        // Outside build mode, tsc checks nothing of a solution-style tsconfig.json, but all of a single one.
        assert_eq!(
            script_type_checks(Some("tsc && vite build"), "build", true),
            Err(tsc_without_build(true))
        );
        assert_eq!(
            script_type_checks(Some("tsc --noEmit"), "typecheck", false),
            Err(Issue::warn(
                "tsc runs without -b, the build mode the standard runs it in"
            ))
        );
        assert_eq!(
            script_type_checks(None, "typecheck", true),
            Err(Issue::warn("Missing 'typecheck' script"))
        );
    }

    #[test]
    fn tsc_hooks_and_ci_run_in_build_mode() {
        let hooks = |entries: &[&str]| {
            let hooks: Vec<_> = entries.iter().map(|entry| ("tsc", *entry)).collect();
            tsc_hooks(&PrekConfig::with_local_hooks(&hooks), true)
        };
        assert_eq!(hooks(&["pnpm exec tsc -b --noEmit"]), Ok(()));
        // Every copy of the hook must build.
        assert_eq!(
            hooks(&[
                "pnpm exec tsc -b --noEmit",
                "pnpm --dir web exec tsc --noEmit"
            ]),
            Err(tsc_without_build(true))
        );
        assert_eq!(
            hooks(&["pnpm typecheck"]),
            Err(Issue::warn("The tsc hook doesn't run tsc"))
        );
        // A hook without an entry runs its repository's, which norms can't see.
        assert_eq!(
            tsc_hooks(
                &PrekConfig::with_repo(
                    "https://example.com/hooks",
                    vec![PrekHook::new("tsc", None)]
                ),
                true
            ),
            Err(Issue::warn(
                "The tsc hook sets no entry, so norms can't see whether it runs in build mode"
            ))
        );

        let ci = |runs: &[&str], solution_style: bool| {
            let steps = runs
                .iter()
                .map(|run| format!("      - run: {run}\n"))
                .collect::<Vec<_>>()
                .concat();
            let yaml = format!("jobs:\n  tsc:\n    steps:\n{steps}");
            tsc_in_ci(
                &serde_saphyr::from_str(&yaml).expect("workflow parses"),
                solution_style,
            )
        };
        assert_eq!(ci(&["pnpm exec tsc -b --noEmit"], true), Ok(()));
        // Each step may check another component, so each must build.
        assert_eq!(
            ci(
                &[
                    "pnpm --dir web exec tsc --noEmit",
                    "pnpm exec tsc -b --noEmit"
                ],
                true
            ),
            Err(tsc_without_build(true))
        );
        assert_eq!(
            ci(&["pnpm exec tsc --noEmit"], false),
            Err(tsc_without_build(false))
        );
        assert_eq!(
            ci(&["pnpm typecheck"], true),
            Err(Issue::fail("No step runs tsc"))
        );
    }

    #[test]
    fn each_broken_reference_fails_once() {
        let dir = tempfile::tempdir().unwrap();
        for (file, content) in [
            (
                "tsconfig.json",
                r#"{"files": [], "references": [{"path": "./tsconfig.app.json"}, {"path": "./tsconfig.node.json"}, {"path": "./tsconfig.extra.json"}]}"#,
            ),
            ("tsconfig.app.json", "{"),
            ("tsconfig.node.json", "{}"),
        ] {
            std::fs::write(dir.path().join(file), content).unwrap();
        }
        let component = Component {
            language: Language::TypeScript,
            path: std::path::PathBuf::new(),
        };
        let project = ProjectContext::new(dir.path().to_path_buf());
        let ctx = ComponentContext::new(&project, &component);
        let mut report = Report::new(dir.path().to_path_buf(), Vec::new());
        check_tsconfig(&ctx, &mut report);
        let failures: Vec<_> = report
            .results
            .iter()
            .filter(|result| result.status == Status::Fail)
            .map(|result| (result.id.as_str(), result.name.as_str()))
            .collect();
        assert_eq!(
            failures,
            [
                ("tsconfig-reference-valid", "tsconfig.app.json: valid"),
                (
                    "tsconfig-reference-compiler-options",
                    "tsconfig.node.json: has compilerOptions"
                ),
                ("tsconfig-reference-exists", "tsconfig.extra.json: exists"),
            ]
        );
    }

    #[test]
    fn prettier_and_eslint_configs_are_found_as_the_tools_find_them() {
        // The prettier-config-exists and eslint-config-exists results for a component, given its files.
        let results = |files: &[(&str, &str)]| {
            let dir = tempfile::tempdir().unwrap();
            for (file, content) in files {
                std::fs::write(dir.path().join(file), content).unwrap();
            }
            let component = Component {
                language: Language::TypeScript,
                path: std::path::PathBuf::new(),
            };
            let project = ProjectContext::new(dir.path().to_path_buf());
            let ctx = ComponentContext::new(&project, &component);
            let mut report = Report::new(dir.path().to_path_buf(), Vec::new());
            check_prettier(&ctx, &mut report);
            check_eslint(&ctx, &mut report);
            report
                .results
                .iter()
                .filter(|result| result.id.ends_with("-config-exists"))
                .map(|result| (result.status, result.message.clone()))
                .collect::<Vec<_>>()
        };
        let pass = (Status::Pass, String::new());

        assert_eq!(
            results(&[(".prettierrc", "{}"), ("eslint.config.ts", "")]),
            [pass.clone(), pass.clone()]
        );
        assert_eq!(
            results(&[(".prettierrc.json", "{}"), ("eslint.config.mts", "")]),
            [
                (
                    Status::Warn,
                    "Prettier uses .prettierrc.json rather than .prettierrc".to_owned()
                ),
                (
                    Status::Warn,
                    "ESLint uses eslint.config.mts rather than eslint.config.ts".to_owned()
                ),
            ]
        );
        // A file Prettier looks for later doesn't take the place of .prettierrc, nor one ESLint looks for later of
        // eslint.config.ts.
        assert_eq!(
            results(&[
                (".prettierrc", "{}"),
                ("prettier.config.js", ""),
                ("eslint.config.ts", ""),
                ("eslint.config.cts", ""),
            ]),
            [pass.clone(), pass]
        );
        // The prettier key in package.json comes first, unless its value is falsy.
        assert_eq!(
            results(&[
                (".prettierrc", "{}"),
                ("package.json", r#"{"prettier": "@acme/prettier-config"}"#)
            ])
            .first()
            .map(|(status, _)| *status),
            Some(Status::Warn)
        );
        assert_eq!(
            results(&[
                (".prettierrc", "{}"),
                ("package.json", r#"{"prettier": null}"#)
            ])
            .first()
            .map(|(status, _)| *status),
            Some(Status::Pass)
        );
    }
}
