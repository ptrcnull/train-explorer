use maud::{Markup, html};

use crate::{APP_NAME, paths, types::stop::Stop};

const COMMON_STOPS: &[&str] = &[
    // warszawocentryzm <3
    "Warszawa Centralna",
    "Kraków Główny",
    "Wrocław Główny",
    "Poznań Główny",
    "Warszawa Zachodnia",
    "Gdańsk Wrzeszcz",
    "Gdynia Główna",
    "Łódź Widzew",
    "Katowice",
    "Szczecin Główny",
    "Rzeszów Główny",
];

pub fn page(search: &str, stops: &[Stop]) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (header(search))
        }
        article {
            @if search.is_empty() {
                header {
                    h3 { "Common stops:" }
                }
                search-results {
                    @for common in COMMON_STOPS {
                        a href=(paths::departures::link(common)) {
                            (common)
                        }
                    }
                }
            } @else if stops.is_empty() {
                section {
                    "No stops found"
                }
            } @else {
                (results(stops))
            }
        }
    }
}

pub fn header(search: &str) -> Markup {
    make_header(search, "query", "Search stations/stops/trains...")
}

pub fn header_stop(search: &str) -> Markup {
    make_header(search, "stop", "Search stations/stops...")
}

pub fn header_train(search: &str) -> Markup {
    make_header(search, "train", "Enter train number...")
}

fn make_header(search: &str, name: &str, placeholder: &str) -> Markup {
    html! {
        nav-main {
            form action=(paths::search::link()) {
                input type="text" name=(name) placeholder=(placeholder) value=(search) autocomplete="off";
            }
        }
    }
}

pub fn results(stops: &[Stop]) -> Markup {
    html! {
        search-results {
            @for stop in stops {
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
