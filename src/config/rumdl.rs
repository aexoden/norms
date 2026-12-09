// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 Jason Lynch <jason@aexoden.com>

//! Type-safe model for `.rumdl.toml`, rumdl's configuration, as rumdl 0.3 reads it.
//!
//! rumdl reads a global option from `[global]`, or from the top level when `[global]` doesn't set it, and a rule's
//! options from a table named after the rule, by its code or its name in any case. Option names may be written in
//! kebab or snake case. A configuration that `extends` another file is reported as such, since norms doesn't read it.

use serde::Deserialize;
use toml::{Table, Value};

/// The file name of rumdl's configuration, at the root of the project.
pub(crate) const RUMDL_TOML: &str = ".rumdl.toml";

/// The top-level tables of `.rumdl.toml` that aren't rules.
const NOT_RULES: [&str; 4] = [
    "global",
    "per-file-ignores",
    "per-file-flavor",
    "code-block-tools",
];

/// The rules whose options the standard sets: each one's code and name.
const MD004: [&str; 2] = ["MD004", "ul-style"];
const MD013: [&str; 2] = ["MD013", "line-length"];
const MD024: [&str; 2] = ["MD024", "no-duplicate-heading"];

/// The line length the standard wraps at, which is also rumdl's default.
const LINE_LENGTH: i64 = 80;

/// `.rumdl.toml`, kept as TOML wrote it.
#[derive(Debug, Deserialize, Default)]
#[serde(transparent)]
pub(crate) struct RumdlConfig(Table);

/// An option name as rumdl compares it: in kebab case.
fn normalized(key: &str) -> String {
    key.replace('_', "-")
}

/// The value of the option `name` (in kebab case) in `table`, written in either case.
fn option<'a>(table: &'a Table, name: &str) -> Option<&'a Value> {
    table
        .iter()
        .find(|(key, _)| normalized(key) == name)
        .map(|(_, value)| value)
}

/// A value as a message names it: a string as itself, anything else as TOML writes it.
fn value_name(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

/// The strings of an array option, empty if it is missing or not an array. Entries that aren't strings are left out.
fn strings(value: Option<&Value>) -> Vec<&str> {
    value
        .and_then(Value::as_array)
        .map_or_default(|values| values.iter().filter_map(Value::as_str).collect())
}

impl RumdlConfig {
    /// The global option `name` (in kebab case): from `[global]`, which wins, or from the top level.
    fn global(&self, name: &str) -> Option<&Value> {
        self.0
            .get("global")
            .and_then(Value::as_table)
            .and_then(|global| option(global, name))
            .or_else(|| option(&self.0, name).filter(|value| !value.is_table()))
    }

    /// The tables configuring the rule `names` (its code and its name), in any case.
    fn rule_tables<'a>(&'a self, names: &[&str]) -> impl Iterator<Item = (&'a String, &'a Table)> {
        self.0.iter().filter_map(move |(key, value)| {
            let table = value.as_table()?;
            (!NOT_RULES.contains(&normalized(key).as_str())
                && names.iter().any(|name| name.eq_ignore_ascii_case(key)))
            .then_some((key, table))
        })
    }

    /// The option `name` (in kebab case) of the rule `names`.
    fn rule_option(&self, names: &[&str], name: &str) -> Option<&Value> {
        self.rule_tables(names)
            .find_map(|(_, table)| option(table, name))
    }

    /// Whether the configuration stands alone: rumdl applies it over the file its `extends` names, which norms doesn't
    /// read, so a rule turned off there would go unseen.
    fn check_not_extended(&self) -> Result<(), String> {
        option(&self.0, "extends").map_or(Ok(()), |extends| {
            Err(format!(
                "extends {}, which norms doesn't read",
                value_name(extends)
            ))
        })
    }

    /// The glob patterns of `exclude`, the files rumdl doesn't lint. Entries that aren't strings are left out.
    pub(crate) fn exclude(&self) -> Vec<&str> {
        strings(self.global("exclude"))
    }

    /// Whether rumdl runs every default rule on every Markdown file: no rule is turned off, by name or for some files,
    /// `enable` doesn't limit the rules that run, and `include` doesn't limit the files.
    pub(crate) fn check_rules(&self) -> Result<(), String> {
        self.check_not_extended()?;
        let mut issues = Vec::new();

        let enable = strings(self.global("enable"));
        if !enable.is_empty() && !enable.iter().any(|rule| rule.eq_ignore_ascii_case("all")) {
            issues.push(format!("Only enabled: {}", enable.join(", ")));
        }

        // A rule's own `enabled = true` turns it on whatever `disable` says.
        let enabled = |rule: &str| {
            self.rule_tables(&[rule])
                .any(|(_, table)| option(table, "enabled").and_then(Value::as_bool) == Some(true))
        };
        let mut off: Vec<String> = ["disable", "extend-disable"]
            .into_iter()
            .flat_map(|name| strings(self.global(name)))
            .filter(|rule| !enabled(rule))
            .map(str::to_owned)
            .collect();
        off.extend(self.0.iter().filter_map(|(key, value)| {
            let table = value.as_table()?;
            (!NOT_RULES.contains(&normalized(key).as_str())
                && option(table, "enabled").and_then(Value::as_bool) == Some(false))
            .then(|| key.clone())
        }));
        if off.iter().any(|rule| rule.eq_ignore_ascii_case("all")) {
            issues.push("Every rule is turned off".to_owned());
        } else if !off.is_empty() {
            off.sort_by_key(|rule| rule.to_ascii_uppercase());
            off.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
            issues.push(format!("Turned off: {}", off.join(", ")));
        }

        if self
            .0
            .get("per-file-ignores")
            .and_then(Value::as_table)
            .is_some_and(|ignores| !ignores.is_empty())
        {
            issues.push("per-file-ignores turns off rules for some files".to_owned());
        }

        let include = strings(self.global("include"));
        if !include.is_empty() {
            issues.push(format!("include lints only {}", include.join(", ")));
        }

        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues.join("; "))
        }
    }

    /// Whether the standard's rule options hold, after rumdl's defaults for those left out: MD004 requires dashes,
    /// MD013 checks paragraphs and headings at 80 columns, exempts tables and code blocks, and reflows paragraphs to
    /// fill the line in `normalize` mode, and MD024 allows repeated headings under different parents.
    pub(crate) fn check_settings(&self) -> Result<(), String> {
        self.check_not_extended()?;
        let mut issues = Vec::new();

        match self.rule_option(&MD004, "style") {
            Some(Value::String(style)) if style == "dash" => {}
            style => issues.push(format!(
                "MD004 style is {}, not dash",
                style.map_or_else(|| "consistent".to_owned(), value_name)
            )),
        }

        // MD013 takes the global line length unless it sets its own.
        let line_length = self
            .rule_option(&MD013, "line-length")
            .or_else(|| self.global("line-length"));
        if let Some(length) = line_length
            && length.as_integer() != Some(LINE_LENGTH)
        {
            issues.push(format!(
                "MD013 line-length is {}, not {LINE_LENGTH}",
                value_name(length)
            ));
        }
        if let Some(length) = self.rule_option(&MD013, "heading-line-length")
            && length.as_integer() != Some(LINE_LENGTH)
        {
            issues.push(format!(
                "MD013 heading-line-length is {}, not {LINE_LENGTH}",
                value_name(length)
            ));
        }
        // Left out, paragraphs and headings are checked, tables aren't, and code blocks are.
        for (name, expected, default) in [
            ("paragraphs", true, true),
            ("headings", true, true),
            ("tables", false, false),
            ("code-blocks", false, true),
            ("reflow", true, false),
        ] {
            if self
                .rule_option(&MD013, name)
                .map_or(Some(default), Value::as_bool)
                != Some(expected)
            {
                issues.push(format!("MD013 {name} isn't {expected}"));
            }
        }
        // `fixable` limits the rules rumdl fixes to those it lists, and `unfixable` names rules it doesn't fix.
        let names = |list: &str| strings(self.global(list));
        let lists_md013 = |rules: &[&str]| {
            rules.iter().any(|rule| {
                ["all", MD013[0], MD013[1]]
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(rule))
            })
        };
        let fixable = names("fixable");
        if !fixable.is_empty() && !lists_md013(&fixable) || lists_md013(&names("unfixable")) {
            issues.push("MD013 isn't fixable, so rumdl fmt doesn't reflow".to_owned());
        }
        match self.rule_option(&MD013, "reflow-mode") {
            Some(Value::String(mode)) if mode == "normalize" => {}
            mode => issues.push(format!(
                "MD013 reflow-mode is {}, not normalize",
                mode.map_or_else(|| "default".to_owned(), value_name)
            )),
        }

        if self
            .rule_option(&MD024, "siblings-only")
            .is_some_and(|siblings| siblings.as_bool() != Some(true))
        {
            issues.push("MD024 siblings-only isn't true".to_owned());
        }

        if issues.is_empty() {
            Ok(())
        } else {
            Err(issues.join("; "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STANDARD: &str = r#"
        exclude = ["tests/fixtures/**"]

        [MD004]
        style = "dash"

        [MD013]
        line-length = 80
        tables = false
        code-blocks = false
        reflow = true
        reflow-mode = "normalize"

        [MD024]
        siblings-only = true
    "#;

    fn config(toml: &str) -> RumdlConfig {
        toml::from_str(toml).unwrap()
    }

    #[test]
    fn standard_config_passes() {
        let config = config(STANDARD);
        assert_eq!(config.check_rules(), Ok(()));
        assert_eq!(config.check_settings(), Ok(()));
        assert_eq!(config.exclude(), ["tests/fixtures/**"]);
    }

    #[test]
    fn missing_config_uses_defaults() {
        let config = config("");
        assert_eq!(config.check_rules(), Ok(()));
        assert_eq!(
            config.check_settings(),
            Err("MD004 style is consistent, not dash; MD013 code-blocks isn't false; MD013 reflow isn't true; MD013 \
                 reflow-mode is default, not normalize"
                .to_owned())
        );
    }

    #[test]
    fn settings_follow_names_case_and_global_options() {
        for toml in [
            // Rules by name or in lower case, options in snake case.
            r#"
                [ul-style]
                style = "dash"
                [md013]
                code_blocks = false
                reflow = true
                reflow_mode = "normalize"
                heading_line_length = 80
            "#,
            // The global line length, which MD013 takes when it sets none.
            r#"
                [global]
                line-length = 80
                [MD004]
                style = "dash"
                [line-length]
                code-blocks = false
                reflow = true
                reflow-mode = "normalize"
                [MD024]
                siblings_only = true
            "#,
            // MD013's own line length wins, and the rules fixed may be limited, as long as MD013 is one of them.
            r#"
                line-length = 100
                fixable = ["md004", "MD013"]
                unfixable = ["MD009"]
                [MD004]
                style = "dash"
                [MD013]
                line-length = 80
                code-blocks = false
                reflow = true
                reflow-mode = "normalize"
            "#,
        ] {
            assert_eq!(config(toml).check_settings(), Ok(()), "{toml}");
        }
    }

    #[test]
    fn settings_report_each_departure() {
        for (toml, error) in [
            (
                r#"
                    line-length = 100
                    unfixable = ["line-length"]
                    [MD004]
                    style = "asterisk"
                    [MD013]
                    tables = true
                    reflow = true
                    reflow-mode = "sentence-per-line"
                    [MD024]
                    siblings-only = false
                "#,
                "MD004 style is asterisk, not dash; MD013 line-length is 100, not 80; MD013 tables isn't false; MD013 \
                 code-blocks isn't false; MD013 isn't fixable, so rumdl fmt doesn't reflow; MD013 reflow-mode is \
                 sentence-per-line, not normalize; MD024 siblings-only isn't true",
            ),
            (
                r#"
                    fixable = ["MD004"]
                    [MD004]
                    style = "DASH"
                    [MD013]
                    line-length = 0
                    heading-line-length = 100
                    paragraphs = false
                    headings = false
                    code-blocks = false
                    reflow = "yes"
                    reflow-mode = "normalize"
                "#,
                "MD004 style is DASH, not dash; MD013 line-length is 0, not 80; MD013 heading-line-length is 100, not \
                 80; MD013 paragraphs isn't true; MD013 headings isn't true; MD013 reflow isn't true; MD013 isn't fixable, so \
                 rumdl fmt doesn't reflow",
            ),
        ] {
            assert_eq!(
                config(toml).check_settings(),
                Err(error.to_owned()),
                "{toml}"
            );
        }
    }

    #[test]
    fn rules_must_all_run() {
        for toml in [
            // `[global]` wins over the top level, and a rule's own `enabled = true` over `disable`.
            "disable = [\"MD013\"]\n[global]\ndisable = []",
            "[global]\ndisable = [\"md041\"]\n[MD041]\nenabled = true",
            "enable = [\"ALL\"]\nextend-enable = [\"MD060\"]",
            "[per-file-ignores]",
        ] {
            assert_eq!(config(toml).check_rules(), Ok(()), "{toml}");
        }
        for (toml, error) in [
            ("[global]\ndisable = [\"all\"]", "Every rule is turned off"),
            (
                "disable = [\"MD033\", \"line-length\"]\nextend_disable = [\"md033\"]\n[MD041]\nenabled = false",
                "Turned off: line-length, MD033, MD041",
            ),
            (
                "enable = [\"MD001\", \"MD013\"]\ninclude = [\"docs/**\"]\n[per-file-ignores]\n\"README.md\" = \
                 [\"MD013\"]",
                "Only enabled: MD001, MD013; per-file-ignores turns off rules for some files; include lints only \
                 docs/**",
            ),
        ] {
            assert_eq!(config(toml).check_rules(), Err(error.to_owned()), "{toml}");
        }
    }

    #[test]
    fn extended_config_is_reported() {
        let config = config(&format!("extends = \"../base.toml\"\n{STANDARD}"));
        let error = Err("extends ../base.toml, which norms doesn't read".to_owned());
        assert_eq!(config.check_rules(), error);
        assert_eq!(config.check_settings(), error);
    }
}
