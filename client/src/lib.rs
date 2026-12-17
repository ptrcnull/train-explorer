use std::collections::HashMap;

use wasm_bindgen::prelude::*;
use web_sys::{
    Element,
    js_sys::{Date, JSON},
};

mod api;
mod app;
mod console;
mod error;
mod hydrate;
mod views;

use error::{Error, WithError as _};

use crate::hydrate::hydrate_app;

#[wasm_bindgen(start)]
fn run() -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    let body = document.body().expect("should have body");

    hydrate_app(&body)?;

    Ok(())
}

pub fn set_title(text: &str) {
    let window = web_sys::window().expect("no global `window` exists");
    let document = window.document().expect("should have a document on window");
    let title = document
        .query_selector("title")
        .expect("title should exist")
        .expect("a");

    title.set_inner_html(text);
}

pub fn get_current_date() -> String {
    String::from(Date::new_0().to_json())
}

pub fn get_data(element: &Element) -> Result<Option<HashMap<String, String>>, Error> {
    let Some(script) = element
        .query_selector("script")
        .map_err(Error::from)
        .with_err_msg("could not query selector")?
    else {
        return Ok(None);
    };

    let Some(content) = script.text_content() else {
        return Ok(None);
    };

    let parsed = JSON::parse(&content)
        .map_err(Error::from)
        .with_err_msg("could not parse JSON")?;

    let data =
        serde_wasm_bindgen::from_value(parsed).with_err_msg("could not parse into HashMap")?;

    Ok(Some(data))
}
