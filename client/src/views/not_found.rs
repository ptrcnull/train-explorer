use crate::{app::AppData, error::Error, views::View};
use async_trait::async_trait;
use common::fragments;
use web_sys::Element;

pub struct NotFoundView {
    el: Element,
    view_name: String,
}

impl NotFoundView {
    pub fn new(el: Element, view_name: String) -> Self {
        Self { el, view_name }
    }
}

#[async_trait(?Send)]
impl View for NotFoundView {
    async fn update(&mut self, _data: &AppData) -> Result<(), Error> {
        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        let text = fragments::not_found::page(&self.view_name);
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }
}
