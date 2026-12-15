use maud::{Markup, html};

use crate::paths;

pub fn page() -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (super::search::header(""))
        }
        article {
            form action=(paths::search::link()) {
                input type="text" name="train" placeholder="Train number";
            }
        }
    }
}

pub fn header() -> Markup {
    html! {
        nav-main {
            "trains.ptrc.gay"
        }
    }
}
