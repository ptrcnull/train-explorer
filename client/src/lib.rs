use std::collections::HashMap;

use common::settings::Settings;
use serde::Deserialize;
use wasm_bindgen::prelude::*;
use web_sys::{Element, js_sys::Date, window};

mod adapter;
mod api;
mod app;
mod console;
mod error;
mod hydrate;
mod views;

use crate::{
    error::{Error, WithError as _},
    hydrate::hydrate_app,
};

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

#[derive(Deserialize)]
struct Cookie {
    name: String,
    value: String,
}

pub async fn get_settings() -> Result<Settings, Error> {
    let Some(window) = window() else {
        return Ok(Settings::default());
    };

    let store = window.cookie_store();
    let values = store
        .get_all()
        .await
        .map_err(Error::from)
        .with_err_msg("could not get all cookies")?;

    let cookies: Vec<Cookie> =
        serde_wasm_bindgen::from_value(values).with_err_msg("could not parse")?;

    let cookies = cookies
        .iter()
        .map(|cookie| (cookie.name.as_str(), cookie.value.as_str()))
        .collect::<HashMap<&str, &str>>();

    Ok(Settings::from_cookies(cookies))
}

pub fn find_main_element() -> Result<Element, Error> {
    let window = window().with_err_msg("no window")?;
    let document = window.document().with_err_msg("no document")?;
    let element = document
        .query_selector("main")
        .map_err(Error::from)?
        .with_err_msg("no <main> element")?;
    Ok(element)
}
