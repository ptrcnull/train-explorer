use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::{Element, window};

use crate::{
    error::WithError as _,
    hydrate::hydrate_links,
    views::{departures::DeparturesView, not_found::NotFoundView, train::TrainView},
};

#[wasm_bindgen]
pub struct App {
    el: Element,
    view: String,
    data: Vec<String>,
}

#[wasm_bindgen]
impl App {
    #[wasm_bindgen(constructor)]
    pub fn new(el: Element, init: String) -> Result<Self, JsValue> {
        let mut app = App {
            el,
            view: String::new(),
            data: vec![],
        };

        app.set_url(&init);
        hydrate_links(&app.el)?;

        Ok(app)
    }

    fn set_url(&mut self, path: &str) {
        let skip = if path.starts_with("http") { 3 } else { 1 };

        let mut parts = path.split('/').skip(skip).map(|a| a.to_owned());

        self.view = parts.next().unwrap_or_default();
        self.data = parts.collect();

        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_namespace = console)]
            fn log(s: &str);
        }

        log(&format!(
            "navigate! \"{}\" => {} / {:?}",
            path, self.view, self.data
        ));
    }

    pub async fn navigate(&mut self, path: &str) -> Result<(), JsValue> {
        if !path.is_empty() {
            self.set_url(path);

            let window = window().with_err_msg("no window")?;
            let history = window.history()?;
            history.push_state_with_url(&JsValue::NULL, "", Some(path))?;
        }

        let el = self.el.clone();

        match self.view.as_str() {
            "departures" => {
                let view = DeparturesView::new(el, &self.data);
                view.render().await?;
            }
            "train" => {
                let view = TrainView::new(el, &self.data);
                view.render().await?;
            }
            _ => {
                let view = NotFoundView::new(el);
                view.render().await?;
            }
        }

        hydrate_links(&self.el)?;

        Ok(())
    }
}
