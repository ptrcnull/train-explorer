use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    pub fn log(s: &str);
    #[wasm_bindgen(js_namespace = console)]
    pub fn warn(s: &str);
    #[wasm_bindgen(js_namespace = console, js_name = "error")]
    pub fn error_raw(s: &str);
}

macro_rules! error {
    ($($arg:tt)*) => {
        crate::console::error_raw(&format!($($arg)*))
    };
}
pub(crate) use error;
