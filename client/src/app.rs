use std::{cell::RefCell, rc::Rc};

use wasm_bindgen::JsValue;
use web_sys::{Element, js_sys::futures::spawn_local, window};

thread_local! {
    pub static APP_INSTANCE: Rc<RefCell<App>> = Rc::new(RefCell::new(App::new_auto().unwrap()));
}

use crate::{
    console,
    error::{Error, WithError as _},
    hydrate::hydrate_app,
    views::{View, new_view},
};

mod data;
mod wrapper;

pub use data::AppData;

pub struct App {
    view: Box<dyn View>,
    el: Element,

    pub data: AppData,
}

#[derive(PartialEq, Eq)]
pub enum NavigateMode {
    Navigate,
    Redirect,
    Back,
}

pub fn navigate(href: String) {
    spawn_local(async move {
        let app = APP_INSTANCE.with(|app| app.clone());
        let mut app = app.borrow_mut();
        if let Err(err) = app.navigate(&href, NavigateMode::Navigate).await {
            console::error!("could not navigate: {err}");
        };
    });
}

pub fn redirect(href: String) {
    spawn_local(async move {
        let app = APP_INSTANCE.with(|app| app.clone());
        let mut app = app.borrow_mut();
        if let Err(err) = app.navigate(&href, NavigateMode::Redirect).await {
            console::error!("could not navigate: {err}");
        };
    });
}

impl App {
    pub fn new(el: Element, init: String) -> Result<Self, Error> {
        let mut data = AppData::parse(&init)?;
        data.load_server_data(&el);

        let mut app = App {
            view: new_view(el.clone(), &data),
            el,
            data,
        };

        app.set_url(&init)?;
        hydrate_app(&app.el)?;
        app.view.hydrate()?;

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

        console::log!("navigate! '{path}' => {:?}", self.data);

        Ok(())
    }

    pub async fn refresh(&mut self) -> Result<(), Error> {
        self.view.refresh().await?;
        hydrate_app(&self.el)?;

        Ok(())
    }

    pub async fn update_data_with_query(&mut self, query: &str) -> Result<(), Error> {
        self.data.update_query(query)?;
        self.view.update(&self.data).await?;
        hydrate_app(&self.el)?;

        Ok(())
    }

    /// Change app URL, reloading the view
    pub async fn navigate(&mut self, path: &str, mode: NavigateMode) -> Result<(), Error> {
        let old_view = self.data.view_name.clone();

        if path.is_empty() {
            return self.refresh().await;
        }

        if path.starts_with('?') {
            self.data.update_query(path)?;
        } else {
            self.set_url(path)?;
        }

        let window = window().with_err_msg("no window")?;
        let history = window.history()?;

        match mode {
            NavigateMode::Navigate => {
                history.push_state_with_url(&JsValue::NULL, "", Some(path))?;
            }
            NavigateMode::Redirect => {
                history.replace_state_with_url(&JsValue::NULL, "", Some(path))?;
            }
            NavigateMode::Back => {}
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
