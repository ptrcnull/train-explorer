use maud::{Markup, html};

use crate::{APP_NAME, paths, types::stop::Stop};

pub fn page(search: &str, stops: &[Stop]) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (header(search))
        }
        article {
            @if search.is_empty() {
                "Enter stop name above to search..."
            } @else if stops.is_empty() {
                "No stops found"
            } @else {
                (results(stops))
            }
        }
    }
}

pub fn header(search: &str) -> Markup {
    html! {
        nav-main {
            form action=(paths::search::link()) {
                input type="text" name="stop" placeholder="Search stations/stops..." value=(search);
            }
        }
    }
}

pub fn header_train(search: &str) -> Markup {
    html! {
        nav-main {
            form action=(paths::search::link()) {
                input type="text" name="train" placeholder="Enter train number..." value=(search);
            }
        }
    }
}

pub fn results(stops: &[Stop]) -> Markup {
    html! {
        @for stop in stops {
            search-row {
                a href=(paths::departures::link(&stop.name)) {
                    (stop.name)
                }
            }
        }
    }
}

pub fn title(search: &str) -> String {
    if search.is_empty() {
        format!("Search – {APP_NAME}")
    } else {
        format!("Search: {search} – {APP_NAME}")
    }
}
