


use common::fragments;

use web_sys::Element;

use crate::{api::ApiClient, error::Error, set_title};

pub struct DeparturesView {
    el: Element,
    stop: String,
}

impl DeparturesView {
    pub fn new(el: Element, params: &[String]) -> Self {
        Self {
            el,
            stop: params.first().cloned().unwrap_or_default(),
        }
    }

    pub async fn render(&self) -> Result<(), Error> {
        set_title(&format!("{} – trains.ptrc.gay", self.stop));

        // self.el.set_inner_html("Loading...");
        self.el.class_list().add_1("disabled")?;

        let api = ApiClient::new();

        let deps = api.departures(&self.stop).await?;

        let text = fragments::departures::page(&deps);

        self.el.class_list().remove_1("disabled")?;
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }
}
