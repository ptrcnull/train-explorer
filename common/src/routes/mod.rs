use std::{collections::HashMap, error::Error};

use maud::Markup;

use crate::app::App;

pub mod departures;
pub mod not_found;
pub mod search;
pub mod settings;
pub mod train;

pub trait RouteInput {
    fn get_path(&self) -> Vec<String>;
    fn get_param(&self, name: &str) -> Option<String>;
    fn get_data(&self) -> Option<HashMap<String, String>>;
}

#[allow(async_fn_in_trait)]
pub trait Route: Default {
    fn new(_params: &impl RouteInput) -> Self {
        Default::default()
    }

    async fn render<E: Error>(&self, api: &impl App<E>) -> Result<RouteResult, E>;
}

pub enum RouteResult {
    Redirect(String),
    Page(String, Markup),
}
