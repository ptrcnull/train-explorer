use crate::{app::AppData, error::Error, set_title, views::View};
use async_trait::async_trait;
use common::fragments;
use web_sys::Element;

pub struct FrontPageView {
    el: Element,
}

impl FrontPageView {
    pub fn new(el: Element) -> Self {
        Self { el }
    }
}

#[async_trait(?Send)]
impl View for FrontPageView {
    async fn update(&mut self, _data: &AppData) -> Result<(), Error> {
        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        set_title("trains");
        let text = fragments::front_page::page();
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }
}
