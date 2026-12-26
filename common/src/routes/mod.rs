use std::{collections::HashMap, error::Error};

use maud::Markup;

use crate::{
    settings::Settings,
    types::{departure::Departure, stop::Stop, train::DetailedTrain},
};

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

    async fn render<E: Error>(&self, adapter: &impl Adapter<E>) -> Result<RouteResult, E>;
}

pub enum RouteResult {
    Redirect(String),
    Page(String, Markup),
}

#[allow(async_fn_in_trait)]
pub trait Adapter<E: Error> {
    fn get_today(&self) -> String;
    async fn get_settings(&self) -> Result<Settings, E>;
    async fn set_settings(&self, settings: &Settings) -> Result<(), E>;

    async fn stops(&self, search: &str) -> Result<Vec<Stop>, E>;
    async fn train(&self, date: &str, num: &str) -> Result<DetailedTrain, E>;
    async fn train_by_id(&self, id: &str) -> Result<DetailedTrain, E>;
    async fn departures(&self, stop: &str) -> Result<Vec<Departure>, E>;
}
