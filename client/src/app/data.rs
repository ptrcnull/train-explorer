use std::collections::HashMap;

use common::routes::RouteInput;
use serde::Serialize;
use wasm_bindgen::{JsValue, prelude::Upcast};
use web_sys::{Element, Url, UrlSearchParams, js_sys::JSON};

use crate::{
    console,
    error::{Error, WithError as _},
};

impl RouteInput for AppData {
    fn get_path(&self) -> Vec<String> {
        self.args.clone()
    }

    fn get_param(&self, name: &str) -> Option<String> {
        self.params.get(name).cloned()
    }

    fn get_data(&self) -> Option<HashMap<String, String>> {
        self.data.clone()
    }
}

#[derive(Debug, Default, Serialize, Clone)]
pub struct AppData {
    pub view_name: String,
    pub args: Vec<String>,
    pub params: HashMap<String, String>,
    pub data: Option<HashMap<String, String>>,
}

impl AppData {
    pub fn parse(path: &str) -> Result<Self, Error> {
        let url = if path.starts_with("http") {
            Url::new(path)
        } else {
            Url::new(&format!("http://localhost{path}"))
        }
        .map_err(Error::from)?;

        let params = UrlSearchParams::new_with_str(&url.search()).map_err(Error::from)?;
        let params_value: JsValue = params.upcast_into();

        let pathname = url.pathname();
        let mut parts_iter = pathname.split('/').skip(1).map(|a| {
            percent_encoding::percent_decode_str(a)
                .decode_utf8_lossy()
                .into_owned()
        });
        let view_name = parts_iter.next().unwrap_or_default();

        let parts = parts_iter.collect();

        Ok(Self {
            view_name,
            args: parts,
            params: serde_wasm_bindgen::from_value(params_value)
                .with_err_msg("could not parse params")?,
            data: None,
        })
    }

    pub fn update_query(&mut self, query: &str) -> Result<(), Error> {
        let params = UrlSearchParams::new_with_str(query).map_err(Error::from)?;
        let params_value: JsValue = params.upcast_into();

        self.params =
            serde_wasm_bindgen::from_value(params_value).with_err_msg("could not parse params")?;

        Ok(())
    }

    pub fn load_server_data(&mut self, element: &Element) {
        let script = match element.query_selector("script") {
            Ok(Some(script)) => script,
            Ok(None) => {
                console::log!("server data not found");
                return;
            }
            Err(err) => {
                console::error!("could not get server data: {err:?}");
                return;
            }
        };

        let Some(content) = script.text_content() else {
            console::warn("server data has no content");
            return;
        };

        let parsed = match JSON::parse(&content) {
            Ok(v) => v,
            Err(err) => {
                console::error!("could not parse server data from JSON: {err:?}");
                return;
            }
        };

        let data = match serde_wasm_bindgen::from_value::<HashMap<String, String>>(parsed) {
            Ok(v) => v,
            Err(err) => {
                console::error!("could not parse server data into HashMap: {err}");
                return;
            }
        };

        console::log!("server data: {data:?}");

        self.params.extend(data);
    }
}
