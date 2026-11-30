use common::fragments;
use wasm_bindgen::JsValue;
use web_sys::Element;

use crate::{api::ApiClient, set_title};

pub struct TrainView {
    el: Element,
    id: String,
}

impl TrainView {
    pub fn new(el: Element, params: &[String]) -> Self {
        Self {
            el,
            id: params.first().cloned().unwrap_or_default(),
        }
    }

    pub async fn render(&self) -> Result<(), JsValue> {
        self.el.class_list().add_1("disabled")?;

        let api = ApiClient::new();

        let train = api.train_by_id(&self.id).await?;

        set_title(&format!("{} – trains.ptrc.gay", train.comm));

        let nav = fragments::train::header(&train);
        let main = fragments::train::train_details(&train);

        self.el.class_list().remove_1("disabled")?;
        self.el.navbar.set_inner_html(&nav.into_string());
        self.el.content.set_inner_html(&main.into_string());

        Ok(())
    }
}
