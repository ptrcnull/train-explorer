use std::error::Error;

use crate::{
    app::App,
    fragments,
    routes::{Route, RouteResult},
};

#[derive(Default)]
pub struct TrainRoute {
    num: String,
    date: Option<String>,
}

impl Route for TrainRoute {
    fn new(params: &impl super::RouteInput) -> Self {
        let path = params.get_path();

        let (num, date) = if let Some(id) = params.get_param("train-id") {
            (id.clone(), None)
        } else {
            let mut path = path.into_iter();
            let first = path.next().unwrap_or_default();
            let second = path.next();

            if first.contains('-') && first.len() == 10 {
                (second.unwrap_or_default(), Some(first))
            } else {
                (first, second)
            }
        };

        Self { num, date }
    }

    async fn render<E: Error>(&self, api: &impl App<E>) -> Result<RouteResult, E> {
        if self.num.is_empty() {
            let title = fragments::search::title("");
            let body = fragments::train::page_search();
            return Ok(RouteResult::Page(title, body));
        }

        let date = self
            .date
            .as_ref()
            .cloned()
            .unwrap_or_else(|| api.get_today());

        let train = if self.num.contains('-') {
            api.train_by_id(&self.num).await
        } else {
            api.train(&date, &self.num).await
        }?;

        let settings = api.get_settings().await?;

        let title = fragments::train::title(&train);
        let body = fragments::train::page(&train, &settings);

        Ok(RouteResult::Page(title, body))
    }
}
