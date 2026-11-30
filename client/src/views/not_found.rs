use wasm_bindgen::JsValue;
use web_sys::Element;

pub struct NotFoundView {
    el: Element,
}

impl NotFoundView {
    pub fn new(el: Element) -> Self {
        Self { el }
    }

    pub async fn render(&self) -> Result<(), JsValue> {
        self.el.set_inner_html("Page not found");

        Ok(())
    }
}
