use std::collections::HashMap;

#[derive(Debug)]
pub struct Settings {
    /// Whether to show seconds in the train view
    pub show_seconds: bool,

    /// Whether to show technical stops in the train view
    pub show_technical: bool,
}

fn write_bool(name: &str, setting: bool) -> (&str, String) {
    let value = if setting { "on" } else { "off" };
    (name, value.to_owned())
}

trait SettingsInput {
    fn get_bool(&self, name: &str) -> Option<bool>;
}

struct CookiesInput<'a>(HashMap<&'a str, &'a str>);
struct FormInput<'a>(&'a HashMap<String, String>);

impl<'a> SettingsInput for CookiesInput<'a> {
    fn get_bool(&self, name: &str) -> Option<bool> {
        self.0.get(name).map(|v| *v == "true" || *v == "on")
    }
}

impl<'a> SettingsInput for FormInput<'a> {
    fn get_bool(&self, name: &str) -> Option<bool> {
        let value = self
            .0
            .get(name)
            .map(|v| *v == "true" || *v == "on")
            .unwrap_or(false);

        Some(value)
    }
}

impl Settings {
    pub fn from_form(form: &HashMap<String, String>) -> Self {
        let input = FormInput(form);
        Self::from_input(input)
    }

    pub fn from_cookies(cookies: HashMap<&str, &str>) -> Self {
        let input = CookiesInput(cookies);
        Self::from_input(input)
    }

    fn from_input(input: impl SettingsInput) -> Self {
        Self {
            show_seconds: input.get_bool("show_seconds").unwrap_or(false),
            show_technical: input.get_bool("show_technical").unwrap_or(false),
        }
    }

    pub fn as_cookies(&self) -> HashMap<&str, String> {
        HashMap::from([
            write_bool("show_seconds", self.show_seconds),
            write_bool("show_technical", self.show_technical),
        ])
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_seconds: false,
            show_technical: false,
        }
    }
}
