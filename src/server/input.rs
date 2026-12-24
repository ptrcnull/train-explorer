use std::{collections::HashMap, io::Read as _};

use common::routes::RouteInput;
use rouille::Request;

pub struct RequestWrapper<'a>(pub &'a Request);

impl<'a> RouteInput for RequestWrapper<'a> {
    fn get_path(&self) -> Vec<String> {
        self.0
            .url()
            .split('/')
            .skip(2)
            .map(|a| a.to_owned())
            .collect()
    }

    fn get_param(&self, name: &str) -> Option<String> {
        self.0.get_param(name)
    }

    fn get_data(&self) -> Option<HashMap<String, String>> {
        if self.0.method() == "GET" {
            return None;
        }

        if self.0.header("Content-Type") != Some("application/x-www-form-urlencoded") {
            return None;
        }

        let mut body = self.0.data()?;

        let mut data = Vec::new();

        body.read_to_end(&mut data).ok()?;

        let form: HashMap<String, String> = rouille::input::post::form_urlencoded::parse(&data)
            .into_iter()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();

        Some(form)
    }
}
