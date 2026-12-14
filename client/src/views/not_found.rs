use crate::{app::AppData, error::Error, views::View};
use async_trait::async_trait;
use web_sys::Element;

pub struct NotFoundView {
    el: Element,
}

impl NotFoundView {
    pub fn new(el: Element) -> Self {
        Self { el }
    }
}

#[async_trait(?Send)]
impl View for NotFoundView {
    async fn update(&mut self, _data: &AppData) -> Result<(), Error> {
        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        self.el.set_inner_html("Page not found");

        Ok(())
    }
}
