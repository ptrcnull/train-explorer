use common::types::{departure::Departure, stop::Stop, train::DetailedTrain};
use serde::Deserialize;
use wasm_bindgen::{JsCast as _, JsValue, prelude::wasm_bindgen};
use web_sys::{Request, RequestInit, RequestMode, Response, js_sys::futures::JsFuture};

use crate::error::{Error, WithError, bail};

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

        let request = Request::new_with_str_and_init(&url, &opts)?;

        let window = web_sys::window().unwrap();
        let resp_value = JsFuture::from(window.fetch_with_request(&request)).await?;

        // `resp_value` is a `Response` object.
        assert!(resp_value.is_instance_of::<Response>());
        let resp: Response = resp_value.dyn_into().unwrap();

        match resp.status() {
            200 => {}
            404 => bail!("train not found"),
            status => bail!("unknown error: {status}"),
        }

        // Convert this other `Promise` into a rust `Future`.
        let json = JsFuture::from(resp.json()?).await?;

        let value = serde_wasm_bindgen::from_value(json).with_err_msg("could not parse value")?;

        Ok(value)
    }

    pub(crate) async fn stops(&self, search: &str) -> Result<JsValue, JsValue> {
        let url = common::paths::v1_stops_search::link(search);

        let res = self.get::<Vec<Stop>>(&url).await?;

        Ok(serde_wasm_bindgen::to_value(&res)?)
    }

    pub(crate) async fn departures(&self, stop: &str) -> Result<Vec<Departure>, Error> {
        let url = common::paths::v1_departures::link(stop);

        self.get(&url).await
    }

    pub(crate) async fn train(&self, date: &str, num: &str) -> Result<DetailedTrain, Error> {
        let url = common::paths::v1_dates_date_train::link(date, num);

        self.get(&url).await
    }

    pub(crate) async fn train_by_id(&self, id: &str) -> Result<DetailedTrain, Error> {
        let url = common::paths::v1_trains_train::link(id);

        self.get(&url).await
    }
}
