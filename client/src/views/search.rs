use async_trait::async_trait;
use common::{
    fragments,
    routes::{ParamHolder, Route as _, RouteResult, search::SearchRoute},
};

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

impl ParamHolder for SearchView {
    fn get_param(&self, name: &str) -> Option<String> {
        match name {
            "stop" => self.stop.as_ref().cloned(),
            "train" => self.train.as_ref().cloned(),
            "query" => self.query.as_ref().cloned(),
            _ => None,
        }
    }
}

#[async_trait(?Send)]
impl View for SearchView {
    async fn update(&mut self, data: &AppData) -> Result<(), Error> {
        self.update_params(data);
        self.render().await
    }

    async fn render(&mut self) -> Result<(), Error> {
        let route = SearchRoute::new(self);
        let api = ApiClient::new();

        self.el.class_list().add_1("disabled")?;
        let res = route.render(api).await;
        self.el.class_list().remove_1("disabled")?;

        match res {
            Ok(RouteResult::Redirect(href)) => {
                redirect(href);
            }
            Ok(RouteResult::Page(title, text)) => {
                set_title(&title);
                self.el.set_inner_html(&text.into_string());
            }
            Err(err) => {
                set_title(&fragments::error::title());
                let text = fragments::error::page(&err.to_string());
                self.el.set_inner_html(&text.into_string());
            }
        }

        Ok(())
    }
}
