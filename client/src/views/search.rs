use async_trait::async_trait;
use common::{fragments, paths};

use web_sys::Element;

use crate::{
    api::ApiClient,
    app::{AppData, redirect},
    error::Error,
    set_title,
    views::View,
};

pub struct SearchView {
    el: Element,
    query: Option<String>,
    stop: Option<String>,
    train: Option<String>,
}

impl SearchView {
    pub fn new(el: Element, data: &AppData) -> Self {
        let mut view = Self {
            el,
            query: None,
            stop: None,
            train: None,
        };
        view.update_params(data);
        view
    }

    fn update_params(&mut self, data: &AppData) {
        self.stop = data.params.get("stop").cloned();
        self.train = data.params.get("train").cloned();
        self.query = data.params.get("query").cloned();
    }
}

#[async_trait(?Send)]
impl View for SearchView {
    async fn update(&mut self, data: &AppData) -> Result<(), Error> {
        self.update_params(data);
        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        if let Some(train) = &self.train {
            redirect(paths::train::link(train));
            return Ok(());
        }

        let stop = if let Some(query) = &self.query {
            if query.chars().all(|c: char| c.is_numeric() || c == '/') {
                redirect(paths::train::link(query));
                return Ok(());
            } else {
                query
            }
        } else if let Some(stop) = &self.stop {
            stop
        } else {
            redirect("/".to_owned());
            return Ok(());
        };

        set_title(&fragments::search::title(stop));

        self.el.class_list().add_1("disabled")?;

        let api = ApiClient::new();

        let stops = api.stops(stop).await?;

        if stops.len() == 1
            && let Some(stop) = stops.first()
        {
            redirect(paths::departures::link(&stop.name));
            return Ok(());
        }

        let text = fragments::search::page(stop, &stops);

        self.el.class_list().remove_1("disabled")?;
        self.el.set_inner_html(&text.into_string());

        Ok(())
    }
}
