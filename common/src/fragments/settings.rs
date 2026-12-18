use maud::{Markup, html};

use crate::{APP_NAME, paths, settings::Settings};

pub fn page(settings: &Settings) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            "Settings"
        }
        article {
            section {
                form .settings action=(paths::settings::link()) method="POST" {
                    input-group {
                        label for="show-seconds" { "Show seconds" }
                        input #show-seconds name="show_seconds" type="checkbox" checked[settings.show_seconds] autocomplete="off";
                    }

                    input type="submit" value="Save";
                }
            }
        }
    }
}

pub fn title() -> String {
    format!("Settings – {APP_NAME}")
}
