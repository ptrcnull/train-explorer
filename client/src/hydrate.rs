use wasm_bindgen::{
    JsCast as _, JsValue,
    prelude::{Closure, wasm_bindgen},
};
use web_sys::{Element, Event, HtmlAnchorElement};

use crate::error::{Error, WithError as _, error};

pub fn hydrate_links(el: &Element) -> Result<(), Error> {
    // guhhhh
    #[wasm_bindgen(inline_js = r#"
        export function navigate(href) {
            try {
                app.navigate(href, false)
            } catch (err) {
                console.error(err)
            }
        }
    "#)]
    #[wasm_bindgen]
    extern "C" {
        fn navigate(s: &str);
    }

    let links = el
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
            && (href.starts_with('/') || href.starts_with('?') || href.is_empty())
        {
            elem.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())
                .map_err(Error::from)
                .with_err_msg("could not set callback")?;
        }

        callback.forget();
    }

    Ok(())
}
