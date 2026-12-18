use async_trait::async_trait;
use common::fragments;

use web_sys::Element;

use crate::{api::ApiClient, app::AppData, error::Error, set_title, views::View};

pub struct DeparturesView {
    el: Element,
    stop: String,
}

impl DeparturesView {
    pub fn new(el: Element, data: &AppData) -> Self {
        Self {
            el,
            stop: data.args.first().cloned().unwrap_or_default(),
        }
    }
}

#[async_trait(?Send)]
impl View for DeparturesView {
    async fn update(&mut self, data: &AppData) -> Result<(), Error> {
        self.stop = data.args.first().cloned().unwrap_or_default();
        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        if self.stop.is_empty() {
            set_title(&fragments::search::title(""));
            let text = fragments::search::page("", &[]);
            self.el.set_inner_html(&text.into_string());
            return Ok(());
        }

        set_title(&fragments::departures::title(&self.stop));

        // self.el.set_inner_html("Loading...");
        self.el.class_list().add_1("disabled")?;

        let api = ApiClient::new();

        let deps = api.departures(&self.stop).await?;

        let text = fragments::departures::page(&self.stop, &deps);

        self.el.class_list().remove_1("disabled")?;
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }
}
