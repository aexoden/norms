// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 Jason Lynch <jason@aexoden.com>

//! Type-safe model for a Copier answers file, such as `.copier-answers.yml`.
//!
//! Only the subset of fields inspected by checks is modeled. All structs use `#[serde(default)]` so that missing keys
//! deserialize to `None` rather than causing a parse error.

use serde::Deserialize;
use serde_json::Value;

/// The shorthands Copier expands to a Git host's URL, with the URL each stands for.
const SHORTHANDS: [(&str, &str); 2] = [
    ("gh:", "https://github.com/"),
    ("gl:", "https://gitlab.com/"),
];

/// Top-level structure of a Copier answers file.
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub(crate) struct CopierAnswers {
    /// Where the template was rendered from, as it was given to `copier copy`. Kept unparsed, so that a value of
    /// another type doesn't fail parsing.
    #[serde(rename = "_src_path")]
    pub src_path: Option<Value>,
}

impl CopierAnswers {
    /// Check that `_src_path` doesn't use a shorthand of Copier's, such as `gh:`, which Renovate passes to Git as it is
    /// and so can't look up. Copier expands it, after an optional `/`, to the host's URL, which is suggested instead.
    pub(crate) fn check_src_path(&self) -> Result<(), String> {
        let Some(src_path) = self.src_path.as_ref().and_then(Value::as_str) else {
            return Ok(());
        };
        SHORTHANDS
            .iter()
            .find_map(|&(shorthand, url)| {
                let rest = src_path.strip_prefix(shorthand)?;
                Some(Err(format!(
                    "_src_path uses Copier's {shorthand} shorthand, which Renovate can't look up template updates \
                     with: set it to {url}{}",
                    rest.strip_prefix('/').unwrap_or(rest)
                )))
            })
            .unwrap_or(Ok(()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answers(yaml: &str) -> CopierAnswers {
        serde_saphyr::from_str(yaml).unwrap()
    }

    #[test]
    fn src_path_shorthands_are_flagged() {
        assert_eq!(
            answers("_src_path: gh:aexoden/norms\n").check_src_path(),
            Err(
                "_src_path uses Copier's gh: shorthand, which Renovate can't look up template updates with: set it \
                 to https://github.com/aexoden/norms"
                    .to_owned()
            )
        );
        assert_eq!(
            answers("_src_path: gl:/group/template.git\n").check_src_path(),
            Err(
                "_src_path uses Copier's gl: shorthand, which Renovate can't look up template updates with: set it \
                 to https://gitlab.com/group/template.git"
                    .to_owned()
            )
        );
    }

    #[test]
    fn other_src_paths_pass() {
        for yaml in [
            "_src_path: https://github.com/aexoden/norms\n",
            "_src_path: git@github.com:aexoden/norms.git\n",
            "_src_path: ../norms\n",
            "_src_path: 1\n",
            "_commit: v0.3.1\n",
            "{}\n",
        ] {
            assert_eq!(answers(yaml).check_src_path(), Ok(()), "{yaml}");
        }
    }
}
