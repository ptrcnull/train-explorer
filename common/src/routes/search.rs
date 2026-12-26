use std::error::Error;

use crate::{
    fragments, paths,
    routes::{Adapter, Route, RouteInput, RouteResult},
};

#[derive(Default)]
pub struct SearchRoute {
    query: Option<String>,
    stop: Option<String>,
    train: Option<String>,
}

fn is_category(cat: &str) -> bool {
    let lower = cat.to_lowercase();

    lower == "ic" || lower == "tlk" || lower == "eic" || lower == "eip" || lower == "ec"
}

fn get_train_number(query: &str) -> Option<&str> {
    let query = query.trim();

    if query.chars().all(|c: char| c.is_numeric() || c == '/') {
        return Some(query);
    }

    if let Some(pos) = query.find(' ') {
        let (left, right) = query.split_at(pos);
        let right = &right[1..];

        if is_category(left)
            && let Some(number) = get_train_number(right)
        {
            return Some(number);
        }
    }

    None
}

impl Route for SearchRoute {
    fn new(params: &impl RouteInput) -> Self {
        Self {
            query: params.get_param("query"),
            stop: params.get_param("stop"),
            train: params.get_param("train"),
        }
    }

    async fn render<E: Error>(&self, adapter: &impl Adapter<E>) -> Result<RouteResult, E> {
        if let Some(train) = &self.train {
            return Ok(RouteResult::Redirect(paths::train::link(train)));
        }

        let stop = if let Some(query) = &self.query {
            if query.is_empty() {
                return Ok(RouteResult::Redirect("/".to_owned()));
            }

            if let Some(num) = get_train_number(query) {
                let today = adapter.get_today();
                let train = adapter.train(&today, num).await;
                if train.is_ok() {
                    return Ok(RouteResult::Redirect(paths::train::link(num)));
                } else {
                    query
                }
            } else {
                query
            }
        } else if let Some(stop) = &self.stop {
            if stop.is_empty() {
                return Ok(RouteResult::Redirect(paths::departures_empty::link()));
            }

            stop
        } else {
            return Ok(RouteResult::Redirect("/".to_owned()));
        };

        let stops = adapter.stops(stop).await?;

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
