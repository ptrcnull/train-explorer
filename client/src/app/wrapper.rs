use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::{
    app::{NavigateMode, get_app},
    error::{Error, WithError},
};

#[wasm_bindgen]
pub struct AppWrapper;

#[wasm_bindgen]
impl AppWrapper {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Self, JsValue> {
        // make sure app is initialized
        let _ = get_app();

        Ok(Self)
    }

    pub async fn navigate(&mut self, path: &str, from_pop_state: bool) -> Result<(), Error> {
        let app = get_app();
        let mut app = app.try_borrow_mut().with_err_msg("could not borrow app")?;
        let mode = if from_pop_state {
            NavigateMode::Back
        } else {
            NavigateMode::Navigate
        };
        app.navigate(path, None, mode).await
    }

    pub fn get_data(&self) -> Result<JsValue, Error> {
        let app = get_app();
        let app = app.try_borrow().with_err_msg("could not borrow app")?;
        serde_wasm_bindgen::to_value(&app.data).with_err_msg("could not serialize data")
    }
}
