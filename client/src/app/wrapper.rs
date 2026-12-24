use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::{
    app::{APP_INSTANCE, NavigateMode},
    error::Error,
};

#[wasm_bindgen]
pub struct AppWrapper;

#[wasm_bindgen]
impl AppWrapper {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<Self, JsValue> {
        let _ = APP_INSTANCE.with(|app| app.clone());

        Ok(Self)
    }

    pub async fn navigate(&mut self, path: &str, from_pop_state: bool) -> Result<(), Error> {
        let app = APP_INSTANCE.with(|app| app.clone());
        let mut app = app.borrow_mut();
        let mode = if from_pop_state {
            NavigateMode::Back
        } else {
            NavigateMode::Navigate
        };
        app.navigate(path, None, mode).await
    }

    pub fn get_data(&self) -> Result<JsValue, serde_wasm_bindgen::Error> {
        let app = APP_INSTANCE.with(|app| app.clone());
        let app = app.borrow();
        serde_wasm_bindgen::to_value(&app.data)
    }
}
