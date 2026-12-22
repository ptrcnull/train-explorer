use std::error::Error;

use crate::{
    api::ApiClient,
    fragments, paths,
    routes::{ParamHolder, Route, RouteResult},
};

#[derive(Default)]
pub struct SearchRoute {
    query: Option<String>,
    stop: Option<String>,
    train: Option<String>,
}

impl Route for SearchRoute {
    fn new(params: &impl ParamHolder) -> Self {
        Self {
            query: params.get_param("query"),
            stop: params.get_param("stop"),
            train: params.get_param("train"),
        }
    }

    async fn render<E: Error>(&self, api: impl ApiClient<E>) -> Result<RouteResult, E> {
        if let Some(train) = &self.train {
            return Ok(RouteResult::Redirect(paths::train::link(train)));
        }

        let stop = if let Some(query) = &self.query {
            if query.chars().all(|c: char| c.is_numeric() || c == '/') {
                return Ok(RouteResult::Redirect(paths::train::link(query)));
            } else {
                query
            }
        } else if let Some(stop) = &self.stop {
            stop
        } else {
            return Ok(RouteResult::Redirect("/".to_owned()));
        };

        let stops = api.stops(stop).await?;

        if stops.len() == 1
            && let Some(stop) = stops.first()
        {
            return Ok(RouteResult::Redirect(paths::departures::link(&stop.name)));
        }

        let title = fragments::search::title(stop);
        let text = fragments::search::page(stop, &stops);

        Ok(RouteResult::Page(title, text))
    }
}
