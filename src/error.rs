#[blehrror::make_error(module = crate::error)]
pub struct Error {
    pub message: String,
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}

impl From<Error> for rouille::Response {
    fn from(value: Error) -> Self {
        rouille::Response::text(format!("error: {value}")).with_status_code(500)
    }
}
