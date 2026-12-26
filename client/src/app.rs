use std::{cell::RefCell, collections::HashMap, rc::Rc};

use wasm_bindgen::JsValue;
use web_sys::{Element, js_sys::futures::spawn_local, window};

thread_local! {
    static APP_INSTANCE: Rc<RefCell<App>> = Rc::new(RefCell::new(App::new_auto().unwrap()));
}

pub fn get_app() -> Rc<RefCell<App>> {
    APP_INSTANCE.with(|app| app.clone())
}

use crate::{
    console,
    error::{Error, WithError as _},
    find_main_element,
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

pub fn navigate(href: String, data: Option<HashMap<String, String>>) {
    spawn_local(async move {
        let app = get_app();
        let mut app = app.borrow_mut();
        if let Err(err) = app.navigate(&href, data, NavigateMode::Navigate).await {
            console::error!("could not navigate: {err}");
        } else {
            console::log!("navigated to {href} successfully");
        };
    });
}

pub fn redirect(href: String, data: Option<HashMap<String, String>>) {
    spawn_local(async move {
        let app = get_app();
        let mut app = app.borrow_mut();
        if let Err(err) = app.navigate(&href, data, NavigateMode::Redirect).await {
            console::error!("could not navigate: {err}");
        } else {
            console::log!("navigated to {href} successfully");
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
        let element = find_main_element()?;

        let init = window.location().href().map_err(Error::from)?;

        Self::new(element, init)
    }

    fn set_url(&mut self, path: &str) -> Result<(), JsValue> {
        self.data = AppData::parse(path)?;

        Ok(())
    }

    /// Change app URL, reloading the view
    pub async fn navigate(
        &mut self,
        path: &str,
        data: Option<HashMap<String, String>>,
        mode: NavigateMode,
    ) -> Result<(), Error> {
        let old_view = self.data.view_name.clone();

        if path.starts_with('?') {
            self.data.update_query(path)?;
        } else {
            self.set_url(path)?;
        }

        self.data.data = data;

        console::log!("navigate! '{path}' => {:?}", self.data);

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

        Ok(())
    }
}
