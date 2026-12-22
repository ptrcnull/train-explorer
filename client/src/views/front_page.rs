use std::borrow::Cow;

use crate::{app::AppData, error::Error, set_title, views::View};
use async_trait::async_trait;
use common::{
    fragments, get_version_info,
    types::meta::{CommitInfo, VersionInfo},
};
use web_sys::{Element, window};

pub struct FrontPageView {
    el: Element,
    server_version: VersionInfo,
}

fn get_meta(name: &str) -> Option<String> {
    let window = window()?;
    let document = window.document()?;
    let Ok(meta) = document.query_selector(&format!("meta[name={name}]")) else {
        return None;
    };
    let elem = meta?;
    let content = elem.get_attribute("content")?;
    Some(content)
}

fn get_server_version() -> VersionInfo {
    let unknown = VersionInfo::Unknown;

    if let Some(ver) = get_meta("server-version") {
        return VersionInfo::Release(Cow::Owned(ver));
    }

    let Some(commit_sha) = get_meta("server-commit-sha") else {
        return unknown;
    };

    let Some(commit_date) = get_meta("server-commit-date") else {
        return unknown;
    };

    let commit_dirty = get_meta("server-commit-dirty");

    VersionInfo::Commit(CommitInfo {
        sha: Cow::Owned(commit_sha),
        date: Cow::Owned(commit_date),
        dirty: commit_dirty.is_some(),
    })
}

impl FrontPageView {
    pub fn new(el: Element) -> Self {
        Self {
            el,
            server_version: get_server_version(),
        }
    }
}

#[async_trait(?Send)]
impl View for FrontPageView {
    async fn update(&mut self, _data: &AppData) -> Result<(), Error> {
        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        set_title(&fragments::front_page::title());
        let version = get_version_info!();

        let text = fragments::front_page::page(&self.server_version, Some(&version));
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }

    fn hydrate(&mut self) -> Result<(), Error> {
        let Ok(Some(app_ver)) = self.el.query_selector("#app-version") else {
            return Ok(());
        };

        let version = get_version_info!();
        let text = fragments::front_page::app_version(Some(&version));
        app_ver.set_inner_html(&text.into_string());

        Ok(())
    }
}
