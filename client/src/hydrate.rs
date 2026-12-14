use wasm_bindgen::{JsCast, JsValue, prelude::Closure};
use web_sys::{Element, Event, HtmlAnchorElement};

use crate::{
    app::navigate,
    error::{Error, WithError as _, error},
};

type Callback = dyn Fn(Event) -> Result<(), JsValue>;

fn get_target<T: JsCast>(ev: &Event) -> Result<T, Error> {
    let target = ev.target().with_err_msg("could not get target")?;

    let mut target: Element = target
        .dyn_into()
        .map_err(|err| error!("target is not an element: {err:?}"))?;

    while !target.is_instance_of::<T>() {
        target = target
            .parent_element()
            .with_err_msg("top of the tree reached without finding <a>")?;
    }

    let elem: T = target
        .dyn_into()
        .map_err(|err| error!("expected {}, got {err:?}", std::any::type_name::<T>()))?;

    Ok(elem)
}

fn link_callback(ev: Event) -> Result<(), JsValue> {
    ev.prevent_default();

    let target: HtmlAnchorElement = get_target(&ev)?;

    let href = target
        .get_attribute("href")
        .with_err_msg("target does not have a href")?;

    navigate(href);

    Ok(())
}

fn hydrate_link(elem: HtmlAnchorElement) -> Result<(), Error> {
    let Some(href) = elem.get_attribute("href") else {
        return Ok(());
    };

    if href.starts_with('/') || href.starts_with('?') || href.is_empty() {
        let callback = Closure::<Callback>::new(link_callback);

        elem.add_event_listener_with_callback("click", callback.as_ref().unchecked_ref())
            .map_err(Error::from)
            .with_err_msg("could not set callback")?;

        callback.forget();
    }

    Ok(())
}

pub fn hydrate_app(el: &Element) -> Result<(), Error> {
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
            .with_err_msg("expected HtmlAnchorElement, got")?;

        hydrate_link(elem)?;
    }

    Ok(())
}
