use std::collections::HashMap;

use wasm_bindgen::{
    JsValue,
    prelude::{Upcast, wasm_bindgen},
};
use web_sys::{Element, Url, UrlSearchParams, window};

use crate::{
    console,
    error::{Error, WithError as _},
    hydrate::hydrate_links,
    views::{View, new_view},
};

mod data;

pub use data::AppData;

#[wasm_bindgen]
pub struct App {
    el: Element,
    data: AppData,
    view: Box<dyn View>,
}


#[wasm_bindgen]
impl App {
    #[wasm_bindgen(constructor)]
    pub fn new(el: Element, init: String) -> Result<Self, JsValue> {
        let data = AppData::parse(&init)?;

        let mut app = App {
            view: new_view(el.clone(), &data),
            el,
            data: AppData::default(),
        };

        app.set_url(&init)?;
        hydrate_links(&app.el)?;

        Ok(app)
    }

    pub fn new_auto() -> Result<Self, JsValue> {
        let window = window().with_err_msg("no window")?;
        let document = window.document().with_err_msg("no document")?;
        let element = document
            .query_selector("main")
            .map_err(Error::from)?
            .with_err_msg("no <main> element")?;

        let init = window.location().href().map_err(Error::from)?;

        Self::new(element, init)
    }

    fn set_url(&mut self, path: &str) -> Result<(), JsValue> {
        self.data = AppData::parse(path)?;

        console::log(&format!("navigate! \"{}\" => {:?}", path, self.data));

        Ok(())
    }

    pub async fn navigate(&mut self, path: &str, from_pop_state: bool) -> Result<(), JsValue> {
        let old_view = self.data.view_name.clone();

        if !path.is_empty() {
            if path.starts_with('?') {
                self.data.update_query(path)?;
            } else {
                self.set_url(path)?;
            }

            if !from_pop_state {
                let window = window().with_err_msg("no window")?;
                let history = window.history()?;
                history.push_state_with_url(&JsValue::NULL, "", Some(path))?;
            }
        } else {
            self.data
                .params
                .insert("refresh".to_owned(), "true".to_owned());
        }

        if self.data.view_name == old_view {
            self.view.update(&self.data).await?;
        } else {
            let el = self.el.clone();
            self.view = new_view(el, &self.data);
            self.view.render().await?;
        }

        hydrate_links(&self.el)?;
        self.data.params.remove("refresh");

        Ok(())
    }
}
