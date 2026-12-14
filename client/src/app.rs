use std::{cell::RefCell, rc::Rc};

use wasm_bindgen::{JsValue, prelude::wasm_bindgen};
use web_sys::{Element, js_sys::futures::spawn_local, window};

thread_local! {
    pub static APP_INSTANCE: Rc<RefCell<App>> = Rc::new(RefCell::new(App::new_auto().unwrap()));
}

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
        app.navigate(path, from_pop_state).await
    }
}

use crate::{
    console,
    error::{Error, WithError as _},
    hydrate::hydrate_app,
    views::{View, new_view},
};

mod data;

pub use data::AppData;

pub struct App {
    el: Element,
    data: AppData,
    view: Box<dyn View>,
}

pub fn navigate(href: String) {
    spawn_local(async move {
        let app = APP_INSTANCE.with(|app| app.clone());
        let mut app = app.borrow_mut();
        if let Err(err) = app.navigate(&href, false).await {
            console::error("could not navigate!");
            console::error(&format!("Error: {err}"));
        };
    });
}

impl App {
    pub fn new(el: Element, init: String) -> Result<Self, Error> {
        let data = AppData::parse(&init)?;

        let mut app = App {
            view: new_view(el.clone(), &data),
            el,
            data: AppData::default(),
        };

        app.set_url(&init)?;
        hydrate_app(&app.el)?;

        Ok(app)
    }

    pub fn new_auto() -> Result<Self, Error> {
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

    pub async fn refresh(&mut self) -> Result<(), Error> {
        self.view.refresh().await?;
        hydrate_app(&self.el)?;
        Ok(())
    }

    /// Change app URL, reloading the view
    pub async fn navigate(&mut self, path: &str, skip_history: bool) -> Result<(), Error> {
        let old_view = self.data.view_name.clone();

        if path.is_empty() {
            return self.refresh().await;
        }

        if path.starts_with('?') {
            self.data.update_query(path)?;
        } else {
            self.set_url(path)?;
        }

        if !skip_history {
            let window = window().with_err_msg("no window")?;
            let history = window.history()?;
            history.push_state_with_url(&JsValue::NULL, "", Some(path))?;
        }

        if self.data.view_name == old_view {
            self.view.update(&self.data).await?;
        } else {
            let el = self.el.clone();
            self.view = new_view(el, &self.data);
            self.view.render().await?;
        }

        hydrate_app(&self.el)?;
        self.data.params.remove("refresh");

        Ok(())
    }
}
