use std::error::Error;

use crate::{
    fragments,
    routes::{Adapter, Route, RouteResult},
};

#[derive(Default)]
pub struct DeparturesRoute {
    stop: String,
}

impl Route for DeparturesRoute {
    fn new(params: &impl super::RouteInput) -> Self {
        let path = params.get_path();
        let mut stop = path.into_iter().next().unwrap_or_default();
        if stop.contains('+') {
            stop = stop.replace('+', " ");
        }

        Self { stop }
    }

    async fn render<E: Error>(&self, adapter: &impl Adapter<E>) -> Result<RouteResult, E> {
        if self.stop.is_empty() {
            let title = fragments::search::title("");
            let body = fragments::departures::page_empty();
            return Ok(RouteResult::Page(title, body));
        }

        // let stop = try_or_error!(v1::departures::get_stop(db, &station));
        // if stop.name != station && stop.id.to_string() != station {
        //     return Response::redirect_308(paths::departures::link(&stop.name));
        //     // return Response::redirect_308(paths::departures::link(&stop.id.to_string()));
        // }

        let deps = adapter.departures(&self.stop).await?;

        let title = fragments::departures::title(&self.stop);
        let body = fragments::departures::page(&self.stop, &deps);

        Ok(RouteResult::Page(title, body))
    }
}
