use wasm_bindgen::prelude::*;
use web_sys::js_sys::Date;

mod api;
mod app;
mod console;
mod error;
mod hydrate;
mod views;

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
