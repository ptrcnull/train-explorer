use maud::{Markup, html};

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
