use std::collections::HashMap;

use chrono::Utc;
use common::{
    settings::Settings,
    types::{stop::Stop, train::DetailedTrain},
};
use rouille::Request;

use crate::{db::Database, error::Error, server::v1};

pub struct App<'a>(pub &'a Database, pub &'a Request);

impl<'a> common::app::App<Error> for App<'a> {
    fn get_today(&self) -> String {
        let now = Utc::now();

        now.date_naive().to_string()
    }

    async fn get_settings(&self) -> Result<Settings, Error> {
        let cookies = rouille::input::cookies(self.1).collect::<HashMap<_, _>>();
        let settings = Settings::from_cookies(cookies);
        Ok(settings)
    }

    async fn stops(&self, search: &str) -> Result<Vec<Stop>, Error> {
        v1::stops::search_raw(self.0, search)
    }

    async fn train(&self, date: &str, num: &str) -> Result<DetailedTrain, Error> {
        v1::train::find_train(self.0, date, num)
    }

    async fn train_by_id(&self, id: &str) -> Result<DetailedTrain, Error> {
        v1::train::get_train_raw(self.0, id)
    }

    async fn departures(
        &self,
        stop: &str,
    ) -> Result<Vec<common::types::departure::Departure>, Error> {
        v1::departures::get_raw(self.0, stop)
    }
}
