use crate::{app::AppData, error::Error, views::View};
use web_sys::Element;

pub struct NotFoundView {
    el: Element,
}

impl NotFoundView {
    pub fn new(el: Element) -> Self {
        Self { el }
    }
}

impl View for NotFoundView {
    async fn update(&mut self, _data: &AppData) -> Result<(), Error> {
        Ok(())
    }

    async fn render(&mut self) -> Result<(), Error> {
        self.el.set_inner_html("Page not found");

        Ok(())
    }
}
