#[derive(PartialEq, Debug, Default)]
pub enum ErrorKind {
    #[default]
    Error,
    IOError,
    NotFound,
}

#[blehrror::make_error(module = crate::error)]
pub struct Error {
    pub kind: ErrorKind,
    pub message: String,
}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self {
            kind: ErrorKind::IOError,
            message: value.to_string(),
        }
    }
}

impl From<Error> for rouille::Response {
    fn from(value: Error) -> Self {
        let code = match value.kind {
            ErrorKind::NotFound => 404,
            _ => 500,
        };

        rouille::Response::text(format!("error: {value}")).with_status_code(code)
    }
}
