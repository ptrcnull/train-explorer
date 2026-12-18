use crate::{app::AppData, error::Error, set_title, views::View};
use async_trait::async_trait;
use common::fragments;
use web_sys::{Element, window};

pub struct FrontPageView {
    el: Element,
    server_version: String,
}

fn get_server_version() -> String {
    let unknown = "unknown".to_owned();

    let Some(window) = window() else {
        return unknown;
    };

    let Some(document) = window.document() else {
        return unknown;
    };

    let Ok(Some(meta)) = document.query_selector("meta[name=server-version]") else {
        return unknown;
    };

    let Some(content) = meta.get_attribute("content") else {
        return unknown;
    };

    content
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
        let text = fragments::front_page::page(&self.server_version, Some(env!("BUILD_COMMIT")));
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }

    fn hydrate(&mut self) -> Result<(), Error> {
        let Ok(Some(versions)) = self.el.query_selector("#versions") else {
            return Ok(());
        };
        let server_ver = get_server_version();

        versions.set_inner_html(
            &fragments::front_page::versions(&server_ver, Some(env!("BUILD_COMMIT"))).into_string(),
        );

        Ok(())
    }
}
