use wasm_bindgen::prelude::*;

mod api;
mod app;
mod error;
mod hydrate;
mod views;

#[wasm_bindgen(start)]
fn run() -> Result<(), JsValue> {
    // // Use `web_sys`'s global `window` function to get a handle on the global
    // // window object.
    // let window = web_sys::window().expect("no global `window` exists");
    // let location = window.location();

    // let app = App::new(location.href().expect("could not get href"));

    // let document = window.document().expect("should have a document on window");
    // let body = document.body().expect("document should have a body");

    // // Manufacture the element we're gonna append
    // let val = document.create_element("p")?;
    // val.set_text_content(Some("Hello from Rust!"));

    // body.append_child(&val)?;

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
