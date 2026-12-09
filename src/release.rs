// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 Jason Lynch <jason@aexoden.com>

//! The project's latest release, whose version every manifest that carries one names.

use semver::Version;

use crate::context::ConfigStatus;

/// The version a project has released last, and where it was found.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Release {
    Version {
        version: Version,
        source: Source,
    },
    /// The latest release heading of `CHANGELOG.md` names something other than a version, such as `[v1.0.0]`.
    Invalid(String),
    /// `CHANGELOG.md` exists but can't be read, for the reason given, such as invalid UTF-8.
    Unreadable(String),
}

/// Where a [`Release`]'s version comes from.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Source {
    /// The first release heading of `CHANGELOG.md`.
    Changelog,
    /// The highest release tag, in a project without `CHANGELOG.md`.
    Tag,
    /// No release yet: version 0.0.0.
    Unreleased,
}

impl Release {
    /// The latest release of a project whose `CHANGELOG.md` is `changelog` and whose release tags (`vX.Y.Z`) are
    /// `tags`: the first release in its changelog, or, without one, its highest release tag. A project with neither
    /// has released nothing, which version 0.0.0 stands for.
    pub(crate) fn find(changelog: &ConfigStatus<String>, tags: &[String]) -> Self {
        let (heading, source) = match changelog {
            ConfigStatus::Ok(changelog) => (latest_in_changelog(changelog), Source::Changelog),
            ConfigStatus::NotFound => (
                highest_tag(tags).map(|version| version.to_string()),
                Source::Tag,
            ),
            ConfigStatus::ParseError { error } => return Self::Unreadable(error.clone()),
        };
        let Some(heading) = heading else {
            return Self::Version {
                version: Version::new(0, 0, 0),
                source: Source::Unreleased,
            };
        };
        Version::parse(&heading).map_or_else(
            |_| Self::Invalid(heading.clone()),
            |version| Self::Version { version, source },
        )
    }

    /// Check that a manifest's `version` is this release's.
    pub(crate) fn check(&self, version: Option<&str>) -> Result<(), String> {
        let (expected, source) = match self {
            Self::Version {
                version: released,
                source,
            } => (released.to_string(), source),
            Self::Invalid(heading) => {
                return Err(format!(
                    "CHANGELOG.md's latest release, [{heading}], isn't a semantic version, such as 1.0.0, to compare \
                     the version with"
                ));
            }
            Self::Unreadable(error) => {
                return Err(format!(
                    "CHANGELOG.md, which names the latest release to compare the version with, can't be read: {error}"
                ));
            }
        };
        let source = match source {
            Source::Changelog => "the latest release in CHANGELOG.md",
            Source::Tag => "the latest release tag",
            Source::Unreleased => "as the project has no release yet",
        };
        match version {
            Some(version) if version == expected => Ok(()),
            Some(version) => Err(format!("version is {version}, not {expected}, {source}")),
            None => Err(format!(
                "Missing version, which should be {expected}, {source}"
            )),
        }
    }
}

/// The highest version among the release tags `tags` (`vX.Y.Z`).
fn highest_tag(tags: &[String]) -> Option<Version> {
    tags.iter()
        .filter_map(|tag| Version::parse(tag.strip_prefix('v')?).ok())
        .max()
}

/// The text of each second-level heading of the Markdown `changelog`, such as `[Unreleased]` or
/// `[0.2.0] - 2026-11-10`: each ATX heading `## ...`, indented by at most three spaces, without its closing `#`s,
/// outside fenced code blocks.
pub(crate) fn section_headings(changelog: &str) -> impl Iterator<Item = &str> {
    let mut fence: Option<(char, usize)> = None;
    changelog.lines().filter_map(move |line| {
        let trimmed = line.trim_start_matches(' ');
        if line.len() - trimmed.len() > 3 {
            return None;
        }
        let marker = trimmed.chars().next()?;
        if marker == '`' || marker == '~' {
            let rest = trimmed.trim_start_matches(marker);
            let run = trimmed.len() - rest.len();
            if run >= 3 {
                match fence {
                    None => {
                        fence = Some((marker, run));
                        return None;
                    }
                    Some((open, length))
                        if open == marker && run >= length && rest.trim().is_empty() =>
                    {
                        fence = None;
                        return None;
                    }
                    Some(_) => {}
                }
            }
        }
        if fence.is_some() {
            return None;
        }
        let rest = trimmed.strip_prefix("##")?;
        if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
            return None;
        }
        let text = rest.trim();
        let unclosed = text.trim_end_matches('#');
        Some(
            if unclosed.len() < text.len()
                && (unclosed.is_empty() || unclosed.ends_with([' ', '\t']))
            {
                unclosed.trim_end()
            } else {
                text
            },
        )
    })
}

/// The first release heading in `changelog` after `[Unreleased]`, such as `0.2.0`, which may not be a version.
fn latest_in_changelog(changelog: &str) -> Option<String> {
    section_headings(changelog)
        .filter_map(|heading| heading.strip_prefix('[')?.split_once(']'))
        .map(|(version, _)| version.trim())
        .find(|version| !version.is_empty() && !version.eq_ignore_ascii_case("unreleased"))
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHANGELOG: &str =
        "# Changelog\n\n## [Unreleased]\n\n## [0.2.0] - 2026-11-10\n\n## [0.1.0] - 2026-01-10\n";

    fn release(changelog: Option<&str>, tags: &[&str]) -> Release {
        let changelog = changelog.map_or(ConfigStatus::NotFound, |changelog| {
            ConfigStatus::Ok(changelog.to_owned())
        });
        let tags: Vec<String> = tags.iter().map(|&tag| tag.to_owned()).collect();
        Release::find(&changelog, &tags)
    }

    #[test]
    fn the_changelog_names_the_latest_release() {
        assert_eq!(
            release(Some(CHANGELOG), &["v0.3.0"]),
            Release::Version {
                version: Version::new(0, 2, 0),
                source: Source::Changelog,
            }
        );
    }

    const UNRELEASED: Release = Release::Version {
        version: Version::new(0, 0, 0),
        source: Source::Unreleased,
    };

    #[test]
    fn a_changelog_without_releases_is_unreleased() {
        assert_eq!(
            release(Some("# Changelog\n\n## [Unreleased]\n"), &["v0.3.0"]),
            UNRELEASED
        );
    }

    #[test]
    fn a_release_heading_that_isnt_a_version_is_invalid() {
        let changelog =
            "# Changelog\n\n## [Unreleased]\n\n## [v1.0.0] - 2026-11-12\n\n## [0.9.0]\n";
        let invalid = release(Some(changelog), &[]);
        assert_eq!(invalid, Release::Invalid("v1.0.0".to_owned()));
        assert_eq!(
            invalid.check(Some("0.9.0")),
            Err(
                "CHANGELOG.md's latest release, [v1.0.0], isn't a semantic version, such as 1.0.0, to compare the \
                 version with"
                    .to_owned()
            )
        );
    }

    #[test]
    fn an_unreadable_changelog_isnt_replaced_by_the_tags() {
        let unreadable = Release::find(
            &ConfigStatus::ParseError {
                error: "Could not read file: invalid UTF-8".to_owned(),
            },
            &["v0.1.0".to_owned()],
        );
        assert_eq!(
            unreadable,
            Release::Unreadable("Could not read file: invalid UTF-8".to_owned())
        );
        assert!(
            unreadable.check(Some("0.1.0")).is_err_and(
                |error| error.starts_with("CHANGELOG.md, which names the latest release")
            )
        );
    }

    #[test]
    fn section_headings_follow_markdown() {
        let changelog = "# Changelog\n\n```md\n## [9.0.0]\n~~~\n## [8.0.0]\n```\n\n   ## [Unreleased] ##\n\n    ## [7.0.0]\n\
                         ##[6.0.0]\n### [5.0.0]\n## [0.2.0] - 2026-11-10 #1\n~~~~\n## [4.0.0]\n~~~\n## [3.0.0]\n~~~~\n##\n";
        assert_eq!(
            section_headings(changelog).collect::<Vec<_>>(),
            ["[Unreleased]", "[0.2.0] - 2026-11-10 #1", ""]
        );
        assert_eq!(latest_in_changelog(changelog).as_deref(), Some("0.2.0"));
    }

    #[test]
    fn without_a_changelog_the_highest_tag_is_the_latest_release() {
        let tagged = release(None, &["v0.10.0", "v0.9.0"]);
        assert_eq!(
            tagged,
            Release::Version {
                version: Version::new(0, 10, 0),
                source: Source::Tag,
            }
        );
        assert_eq!(
            tagged.check(Some("0.9.0")),
            Err("version is 0.9.0, not 0.10.0, the latest release tag".to_owned())
        );
    }

    #[test]
    fn without_a_changelog_or_tags_nothing_is_released() {
        assert_eq!(release(None, &[]), UNRELEASED);
    }

    #[test]
    fn checks_versions_against_the_release() {
        let released = release(Some(CHANGELOG), &[]);
        assert_eq!(released.check(Some("0.2.0")), Ok(()));
        assert_eq!(
            released.check(Some("0.1.0")),
            Err("version is 0.1.0, not 0.2.0, the latest release in CHANGELOG.md".to_owned())
        );
        assert_eq!(
            UNRELEASED.check(None),
            Err(
                "Missing version, which should be 0.0.0, as the project has no release yet"
                    .to_owned()
            )
        );
    }
}
