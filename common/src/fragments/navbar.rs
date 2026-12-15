use maud::{Markup, html};

pub fn sidebar_button() -> Markup {
    html! {
        label.material-icons id="hamburger-label" {
            input type="checkbox" id="hamburger" autocomplete="off";
            click-target {}
            "menu"
        }
    }
}
