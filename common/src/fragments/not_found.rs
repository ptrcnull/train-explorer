use maud::{Markup, html};

use crate::APP_NAME;

pub fn page(path: &str) -> Markup {
    html! {
        nav {}
        article {
            section {
                "Page not found: " (path)
            }
        }
    }
}

pub fn title() -> String {
    format!("Not found – {APP_NAME}")
}
