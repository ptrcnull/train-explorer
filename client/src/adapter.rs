use common::{
    routes::Adapter,
    settings::Settings,
    types::{departure::Departure, stop::Stop, train::DetailedTrain},
};
use web_sys::window;

use crate::{
    api::client,
    error::{Error, WithError as _},
    get_current_date,
};

pub struct ClientAdapter;

impl ClientAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Adapter<Error> for ClientAdapter {
    fn get_today(&self) -> String {
        let date = get_current_date();
        date[0..10].to_owned()
    }

    async fn get_settings(&self) -> Result<Settings, Error> {
        crate::get_settings().await
    }

    async fn set_settings(&self, settings: &Settings) -> Result<(), Error> {
        let cookies = settings.as_cookies();

        for cookie in cookies {
            let store = window()
                .with_err_msg("could not get window")?
                .cookie_store();

            let init = web_sys::CookieInit::new(cookie.0, &cookie.1);
            store.set_with_options(&init).await?;
        }

        Ok(())
    }

    async fn stops(&self, search: &str) -> Result<Vec<Stop>, Error> {
        client().stops(search).await
    }

    async fn train(&self, date: &str, num: &str) -> Result<DetailedTrain, Error> {
        client().train(date, num).await
    }

    async fn train_by_id(&self, id: &str) -> Result<DetailedTrain, Error> {
        client().train_by_id(id).await
    }

    async fn departures(&self, stop: &str) -> Result<Vec<Departure>, Error> {
        client().departures(stop).await
    }
}
