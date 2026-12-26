use maud::{Markup, html};

use crate::{APP_NAME, paths, settings::Settings};

fn checkbox(name: &str, label: &str, checked: bool) -> Markup {
    html! {
        input-group {
            label for=(name) { (label) }
            input type="checkbox" id=(name) name=(name) checked[checked] autocomplete="off";
        }
    }
}

pub fn page(settings: &Settings) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            "Settings"
        }
        article {
            section {
                form .settings action=(paths::settings::link()) method="POST" {
                    (checkbox("show_seconds", "Show seconds", settings.show_seconds))
                    (checkbox("show_technical", "Show non-passenger stops in route", settings.show_technical))
                    (checkbox("show_alt_number", "Show alternative train number (if different from commercial one)", settings.show_alt_number))

                    input type="submit" value="Save";
                }
            }
        }
    }
}

pub fn title() -> String {
    format!("Settings – {APP_NAME}")
}
