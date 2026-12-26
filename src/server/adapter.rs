use std::{cell::RefCell, collections::HashMap};

use chrono::Utc;
use common::{
    settings::Settings,
    types::{stop::Stop, train::DetailedTrain},
};
use rouille::Request;

use crate::{db::Database, error::Error, server::v1};

pub struct ServerAdapter<'a> {
    db: &'a Database,
    req: &'a Request,
    pub headers: RefCell<Vec<(String, String)>>,
}

impl<'a> ServerAdapter<'a> {
    pub fn new(db: &'a Database, req: &'a Request) -> Self {
        let headers = RefCell::new(vec![]);

        Self { db, req, headers }
    }
}

impl<'a> common::routes::Adapter<Error> for ServerAdapter<'a> {
    fn get_today(&self) -> String {
        let now = Utc::now();

        now.date_naive().to_string()
    }

    async fn get_settings(&self) -> Result<Settings, Error> {
        let cookies = rouille::input::cookies(self.req).collect::<HashMap<_, _>>();
        let settings = Settings::from_cookies(cookies);
        Ok(settings)
    }

    async fn set_settings(&self, settings: &Settings) -> Result<(), Error> {
        let old_settings = self.get_settings().await?;

        let old_cookies = old_settings.as_cookies();
        let cookies = settings.as_cookies();

        for (name, value) in cookies {
            if old_cookies.get(name) != Some(&value) {
                let header_value = format!("{name}={value}");
                self.headers
                    .borrow_mut()
                    .push(("Set-Cookie".to_owned(), header_value));
            }
        }

        Ok(())
    }

    async fn stops(&self, search: &str) -> Result<Vec<Stop>, Error> {
        v1::stops::search_raw(self.db, search)
    }

    async fn train(&self, date: &str, num: &str) -> Result<DetailedTrain, Error> {
        v1::train::find_train(self.db, date, num)
    }

    async fn train_by_id(&self, id: &str) -> Result<DetailedTrain, Error> {
        v1::train::get_train_raw(self.db, id)
    }

    async fn departures(
        &self,
        stop: &str,
    ) -> Result<Vec<common::types::departure::Departure>, Error> {
        v1::departures::get_raw(self.db, stop)
    }
}
