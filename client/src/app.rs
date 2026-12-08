use wasm_bindgen::{
    JsCast as _, JsValue,
    prelude::{Closure, wasm_bindgen},
};
use web_sys::{Element, Event, HtmlAnchorElement, window};

use crate::{
    error::{Error, WithError, error},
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
        app.hydrate_links()?;

        Ok(app)
    }

    fn hydrate_links(&self) -> Result<(), Error> {
        // guhhhh
        #[wasm_bindgen(inline_js = r#"
            export function navigate(href) {
                try {
                    app.navigate(href)
                } catch (err) {
                    console.error(err)
                }
            }
        "#)]
        #[wasm_bindgen]
        extern "C" {
            fn navigate(s: &str);
        }

        let links = self
            .el
            .query_selector_all("a[href]")
            .map_err(Error::from)
            .with_err_msg("could not query all <a> elements")?;

        for link in links.values() {
            let link = link
                .map_err(Error::from)
                .with_err_msg("could not get <a> element")?;

            let elem: HtmlAnchorElement = link
                .dyn_into()
                .map_err(Error::from)
                .with_err_msg("link is not an element")?;

            let callback = Closure::<dyn Fn(Event) -> Result<(), JsValue>>::new(
                move |ev: Event| -> Result<(), JsValue> {
                    ev.prevent_default();
                    let target = ev.target().with_err_msg("could not get target")?;

                    let mut target: Element = target
                        .dyn_into()
                        .map_err(|err| error!("target is not an element: {err:?}"))?;

                    while !target.is_instance_of::<HtmlAnchorElement>() {
                        target = target
                            .parent_element()
                            .with_err_msg("top of the tree reached without finding <a>")?;
                    }

                    let elem: HtmlAnchorElement = target
                        .dyn_into()
                        .map_err(|err| error!("target is not an HtmlAnchorElement: {err:?}"))?;

                    let href = elem
                        .get_attribute("href")
                        .with_err_msg("target does not have a href")?;

                    navigate(&href);
                    // app.navigate(&href).unwrap();
                    // app_ref.navigate("/");
                    //
                    Ok(())
                },
            );

            if let Some(href) = elem.get_attribute("href")
                && (href.starts_with('/') || href.is_empty())
            {
                elem.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())
                    .map_err(Error::from)
                    .with_err_msg("could not set callback")?;
            }

            callback.forget();
        }

        Ok(())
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

        self.hydrate_links()?;

        Ok(())
    }
}
