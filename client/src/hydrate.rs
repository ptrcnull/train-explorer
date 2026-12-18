use wasm_bindgen::{
    JsCast, JsValue,
    prelude::{Closure, Upcast},
};
use web_sys::{
    Element, Event, FormData, HtmlAnchorElement, HtmlFormElement, UrlSearchParams,
    js_sys::futures::spawn_local,
};

use crate::{
    app::{APP_INSTANCE, navigate},
    console,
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
    if ev.default_prevented() {
        return Ok(());
    }

    ev.prevent_default();

    let target: HtmlAnchorElement = get_target(&ev)?;

    let app = APP_INSTANCE.with(|app| app.clone());

    if let Some(action) = target.get_attribute("data-action")
        && action == "refresh"
    {
        spawn_local(async move {
            let mut app = app.borrow_mut();
            if let Err(err) = app.refresh().await {
                console::error!("could not refresh view: {err}");
            }
        });
        return Ok(());
    }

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

fn form_callback(ev: Event) -> Result<(), JsValue> {
    if ev.default_prevented() {
        return Ok(());
    }

    ev.prevent_default();

    let target: HtmlFormElement = get_target(&ev)?;

    let Some(action) = target.get_attribute("action") else {
        return Ok(());
    };

    let method = target
        .get_attribute("method")
        .unwrap_or_else(|| "GET".to_owned());

    let data = FormData::new_with_form(&target)?;
    let params = UrlSearchParams::new_with_str_sequence_sequence(data.upcast())?;
    let params = params.to_string();

    if method == "POST" {
        spawn_local(async move {
            let app = APP_INSTANCE.with(|app| app.clone());
            let mut app = app.borrow_mut();
            console::log!("updating app with: {params}");
            if let Err(err) = app.update_data_with_query(&format!("{params}")).await {
                console::error!("could not update app: {err}");
            };
        });

        return Ok(());
    }

    let href = format!("{action}?{params}");
    navigate(href);

    Ok(())
}

fn hydrate_form(elem: HtmlFormElement) -> Result<(), Error> {
    let callback = Closure::<Callback>::new(form_callback);

    elem.add_event_listener_with_callback("submit", callback.as_ref().unchecked_ref())
        .map_err(Error::from)
        .with_err_msg("could not set callback")?;

    callback.forget();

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

    let forms = el
        .query_selector_all("form")
        .map_err(Error::from)
        .with_err_msg("could not query all <form> elements")?;

    for form in forms.values() {
        let form = form
            .map_err(Error::from)
            .with_err_msg("could not get <form> element")?;

        let elem: HtmlFormElement = form
            .dyn_into()
            .map_err(Error::from)
            .with_err_msg("expected HtmlFormElement, got")?;

        hydrate_form(elem)?;
    }

    Ok(())
}
