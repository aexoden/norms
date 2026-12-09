// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: 2026 Jason Lynch <jason@aexoden.com>

//! Common checks that apply to all projects regardless of language.

mod ci;
mod files;
mod prek;

pub(crate) use ci::{SETUP_UV, check_github_actions, jobs_in_workflows};
pub(crate) use files::{
    check_agent_guidance, check_changelog, check_changelog_unreleased, check_components,
    check_copier_answers, check_dependabot, check_devbox, check_editorconfig, check_gitattributes,
    check_gitignore, check_licenses, check_markdownlint, check_norms_config, check_readme,
    check_renovate, check_security_policy, check_yaml_extension,
};
pub(crate) use prek::check_prek;
