use std::error::Error;

use maud::Markup;

use crate::api::ApiClient;

pub mod search;

pub trait ParamHolder {
    fn get_param(&self, name: &str) -> Option<String>;
}

#[allow(async_fn_in_trait)]
pub trait Route: Default {
    fn new(_params: &impl ParamHolder) -> Self {
        Default::default()
    }

    async fn render<E: Error>(&self, api: impl ApiClient<E>) -> Result<RouteResult, E>;
}

pub enum RouteResult {
    Redirect(String),
    Page(String, Markup),
}
