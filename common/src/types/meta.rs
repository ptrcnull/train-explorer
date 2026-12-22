use std::borrow::Cow;

use maud::{Markup, html};

use crate::GIT_REPO;

#[derive(Debug)]
pub struct CommitInfo {
    pub sha: Cow<'static, str>,
    pub date: Cow<'static, str>,
    pub dirty: bool,
}

#[derive(Debug)]
pub enum VersionInfo {
    Release(Cow<'static, str>),
    Commit(CommitInfo),
    Unknown,
}

impl VersionInfo {
    pub fn meta_headers(&self) -> Markup {
        match self {
            VersionInfo::Release(ver) => {
                html! { meta name="server-version" content=(ver); }
            }
            VersionInfo::Commit(commit) => {
                html! {
                    meta name="server-commit-sha" content=(commit.sha);
                    meta name="server-commit-date" content=(commit.date);

                    @if commit.dirty {
                        meta name="server-commit-dirty" content="1";
                    }
                }
            }
            VersionInfo::Unknown => html! {},
        }
    }

    pub fn display(&self) -> Markup {
        match self {
            VersionInfo::Release(ver) => html! { (ver) },
            VersionInfo::Commit(commit) => html! {
                "git "
                a href={ (GIT_REPO) "/commit/" (commit.sha) } {
                    (commit.sha)
                }
                " (" (commit.date) ")"

                @if commit.dirty {
                    " (dirty)"
                }
            },
            VersionInfo::Unknown => html! { "unknown" },
        }
    }
}

#[macro_export]
macro_rules! get_version_info {
    () => {
        if let Some(commit) = option_env!("BUILD_COMMIT_SHA") {
            common::types::meta::VersionInfo::Commit(common::types::meta::CommitInfo {
                sha: std::borrow::Cow::Borrowed(commit),
                date: std::borrow::Cow::Borrowed(env!("BUILD_COMMIT_DATE")),
                dirty: option_env!("BUILD_COMMIT_DIRTY").is_some(),
            })
        } else if let Some(version) = option_env!("BUILD_VERSION") {
            common::types::meta::VersionInfo::Release(std::borrow::Cow::Borrowed(version))
        } else {
            common::types::meta::VersionInfo::Unknown
        }
    };
}
