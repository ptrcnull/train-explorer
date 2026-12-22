use common::{
    paths,
    settings::Settings,
    types::{departure::Departure, stop::Stop, train::DetailedTrain},
};
use serde::Deserialize;
use wasm_bindgen::{JsCast as _, prelude::wasm_bindgen};
use web_sys::{Request, RequestInit, RequestMode, Response};

use crate::{
    error::{Error, WithError, bail},
    get_current_date,
};

#[wasm_bindgen]
pub struct ApiClient {
    // cache: HashMap<String, JsValue>,
}

impl ApiClient {
    pub fn new() -> Self {
        Self {}
    }

    async fn get<T: for<'de> Deserialize<'de>>(&self, url: &str) -> Result<T, Error> {
        let opts = RequestInit::new();
        opts.set_method("GET");
        opts.set_mode(RequestMode::Cors);

        let request = Request::new_with_str_and_init(url, &opts)?;

        let window = web_sys::window().unwrap();
        let resp_value = window.fetch_with_request(&request).await?;

        // `resp_value` is a `Response` object.
        assert!(resp_value.is_instance_of::<Response>());
        let resp: Response = resp_value.dyn_into().unwrap();

        match resp.status() {
            200 => {}
            404 => bail!("train not found"),
            status => bail!("unknown error: {status}"),
        }

        // Convert this other `Promise` into a rust `Future`.
        let json = resp.json()?.await?;

        let value = serde_wasm_bindgen::from_value(json).with_err_msg("could not parse value")?;

        Ok(value)
    }
}

impl common::app::App<Error> for ApiClient {
    fn get_today(&self) -> String {
        let date = get_current_date();
        date[0..10].to_owned()
    }

    async fn get_settings(&self) -> Result<Settings, Error> {
        crate::get_settings().await
    }

    async fn stops(&self, search: &str) -> Result<Vec<Stop>, Error> {
        let url = paths::v1_stops_search::link(search);
        self.get(&url).await
    }

    async fn train(&self, date: &str, num: &str) -> Result<DetailedTrain, Error> {
        let url = paths::v1_dates_date_train::link(date, num);
        self.get(&url).await
    }

    async fn train_by_id(&self, id: &str) -> Result<DetailedTrain, Error> {
        let url = paths::v1_trains_train::link(id);
        self.get(&url).await
    }

    async fn departures(&self, stop: &str) -> Result<Vec<Departure>, Error> {
        let url = common::paths::v1_departures::link(stop);
        self.get(&url).await
    }
}
