use wasm_bindgen::JsValue;

#[blehrror::make_error(module = crate::error)]
pub struct Error {
    message: String,
}

impl From<JsValue> for Error {
    fn from(value: JsValue) -> Self {
        if let Some(str) = value.as_string() {
            return Error::new(str);
        }
        Error::new(format!("{value:?}"))
    }
}

impl From<Error> for JsValue {
    fn from(value: Error) -> Self {
        JsValue::from_str(&value.to_string())
    }
}
