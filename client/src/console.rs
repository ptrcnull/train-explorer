use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console, js_name = "log")]
    pub fn log_raw(s: &str);
    #[wasm_bindgen(js_namespace = console)]
    pub fn warn(s: &str);
    #[wasm_bindgen(js_namespace = console, js_name = "error")]
    pub fn error_raw(s: &str);
}

macro_rules! log {
    ($($arg:tt)*) => {
        crate::console::log_raw(&format!($($arg)*))
    };
}
pub(crate) use log;

macro_rules! error {
    ($($arg:tt)*) => {
        crate::console::error_raw(&format!($($arg)*))
    };
}
pub(crate) use error;
