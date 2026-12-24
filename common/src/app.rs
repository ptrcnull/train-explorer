use std::error::Error;

use crate::{
    settings::Settings,
    types::{departure::Departure, stop::Stop, train::DetailedTrain},
};

#[allow(async_fn_in_trait)]
pub trait App<E: Error> {
    fn get_today(&self) -> String;
    async fn get_settings(&self) -> Result<Settings, E>;
    async fn set_settings(&self, settings: &Settings) -> Result<(), E>;

    async fn stops(&self, search: &str) -> Result<Vec<Stop>, E>;
    async fn train(&self, date: &str, num: &str) -> Result<DetailedTrain, E>;
    async fn train_by_id(&self, id: &str) -> Result<DetailedTrain, E>;
    async fn departures(&self, stop: &str) -> Result<Vec<Departure>, E>;
}
