use std::{collections::HashMap, sync::RwLock};

use common::{
    paths,
    settings::Settings,
    types::{departure::Departure, stop::Stop, train::DetailedTrain},
};
use serde::Deserialize;
use wasm_bindgen::JsCast as _;
use web_sys::{Element, Request, RequestInit, RequestMode, Response, window};

use crate::{
    error::{Error, WithError as _, bail},
    find_main_element, get_current_date,
};

pub fn client() -> &'static ApiClient {
    static CLIENT: std::sync::LazyLock<ApiClient> = std::sync::LazyLock::new(|| ApiClient::new());
    &CLIENT
}

pub struct ApiClient {
    el: Element,

    cache_train: RwLock<HashMap<(String, String), DetailedTrain>>,
    cache_train_by_id: RwLock<HashMap<String, DetailedTrain>>,
}

impl ApiClient {
    pub fn new() -> Self {
        Self {
            el: find_main_element().unwrap(),
            cache_train: RwLock::new(HashMap::new()),
            cache_train_by_id: RwLock::new(HashMap::new()),
        }
    }

    async fn get<T: for<'de> Deserialize<'de>>(&self, url: &str) -> Result<T, Error> {
        let opts = RequestInit::new();
        opts.set_method("GET");
        opts.set_mode(RequestMode::Cors);

        let request = Request::new_with_str_and_init(url, &opts)?;

        self.lock()?;

        let window = web_sys::window().unwrap();
        let res = window.fetch_with_request(&request).await;

        self.unlock()?;

        let resp_value = res?;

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

    fn lock(&self) -> Result<(), Error> {
        self.el
            .class_list()
            .add_1("disabled")
            .map_err(Error::from)
            .with_err_msg("could not add .disabled")
    }

    fn unlock(&self) -> Result<(), Error> {
        self.el
            .class_list()
            .remove_1("disabled")
            .map_err(Error::from)
            .with_err_msg("could not add .disabled")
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

    async fn set_settings(&self, settings: &Settings) -> Result<(), Error> {
        let cookies = settings.as_cookies();

        for cookie in cookies {
            let store = window()
                .with_err_msg("could not get window")?
                .cookie_store();

            store.set_with_name_and_value(cookie.0, &cookie.1).await?;
        }

        Ok(())
    }

    async fn stops(&self, search: &str) -> Result<Vec<Stop>, Error> {
        let url = paths::v1_stops_search::link(search);
        self.get(&url).await
    }

    async fn train(&self, date: &str, num: &str) -> Result<DetailedTrain, Error> {
        let key = (date.to_owned(), num.to_owned());

        {
            let cache = self.cache_train.read().unwrap();
            if let Some(train) = cache.get(&key) {
                return Ok(train.clone());
            }
        }

        let url = paths::v1_dates_date_train::link(date, num);
        let train: DetailedTrain = self.get(&url).await?;

        {
            let mut cache = self.cache_train.write().unwrap();
            cache.insert(key, train.clone());
        }
        {
            let mut cache = self.cache_train_by_id.write().unwrap();
            cache.insert(train.id.clone(), train.clone());
        }

        Ok(train)
    }

    async fn train_by_id(&self, id: &str) -> Result<DetailedTrain, Error> {
        let key = id.to_owned();

        {
            let cache = self.cache_train_by_id.read().unwrap();
            if let Some(train) = cache.get(&key) {
                return Ok(train.clone());
            }
        }

        let url = paths::v1_trains_train::link(id);
        let train: DetailedTrain = self.get(&url).await?;

        {
            let mut cache = self.cache_train_by_id.write().unwrap();
            cache.insert(key, train.clone());
        }
        {
            let mut cache = self.cache_train.write().unwrap();
            cache.insert((train.date.clone(), train.comm.clone()), train.clone());
        }

        Ok(train)
    }

    async fn departures(&self, stop: &str) -> Result<Vec<Departure>, Error> {
        let url = common::paths::v1_departures::link(stop);
        self.get(&url).await
    }
}
