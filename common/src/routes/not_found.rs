use std::error::Error;

use crate::{
    app::App,
    fragments,
    routes::{Route, RouteResult},
};

#[derive(Default)]
pub struct NotFoundRoute(String);

impl Route for NotFoundRoute {
    fn new(params: &impl super::RouteInput) -> Self {
        Self(params.get_path().join("/"))
    }

    async fn render<E: Error>(&self, _api: &impl App<E>) -> Result<RouteResult, E> {
        let title = fragments::not_found::title();
        let body = fragments::not_found::page(&self.0);

        Ok(RouteResult::Page(title, body))
    }
}
