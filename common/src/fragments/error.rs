use maud::{Markup, html};

use crate::APP_NAME;

pub fn title() -> String {
    format!("Error – {APP_NAME}")
}

pub fn page(error: &str) -> Markup {
    html! {
        nav {}
        article {
            section {
                "Error: " (error)
            }
        }
    }
}
