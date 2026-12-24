use std::collections::HashMap;

#[derive(Debug)]
pub struct Settings {
    pub show_seconds: bool,
}

pub fn write_bool(name: &str, setting: bool) -> (&str, String) {
    let value = if setting { "on" } else { "off" };
    (name, value.to_owned())
}

impl Settings {
    pub fn from_form(form: &HashMap<String, String>) -> Self {
        Self::from_cookies(
            form.iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect::<HashMap<&str, &str>>(),
        )
    }

    pub fn from_cookies(cookies: HashMap<&str, &str>) -> Self {
        Self {
            show_seconds: cookies
                .get("show_seconds")
                .is_some_and(|v| *v == "true" || *v == "on"),
        }
    }

    pub fn as_cookies(&self) -> HashMap<&str, String> {
        HashMap::from([write_bool("show_seconds", self.show_seconds)])
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_seconds: false,
        }
    }
}
