use std::collections::HashMap;

use wasm_bindgen::{JsValue, prelude::Upcast};
use web_sys::{Url, UrlSearchParams};

use crate::error::{Error, WithError as _};

#[derive(Debug, Default)]
pub struct AppData {
    pub view_name: String,
    pub args: Vec<String>,
    pub params: HashMap<String, String>,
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
        })
    }

    pub fn update_query(&mut self, query: &str) -> Result<(), Error> {
        let params = UrlSearchParams::new_with_str(query).map_err(Error::from)?;
        let params_value: JsValue = params.upcast_into();

        self.params =
            serde_wasm_bindgen::from_value(params_value).with_err_msg("could not parse params")?;

        Ok(())
    }
}
