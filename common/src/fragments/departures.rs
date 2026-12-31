use jiff::Timestamp;
use maud::{Markup, html};

use crate::{APP_NAME, fragments::search::header_stop, paths, types::departure::Departure};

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

pub fn page_empty() -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (header_stop(""))
        }
        article {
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
        }
    }
}

pub fn page(stop_name: &str, deps: &[Departure]) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (crate::fragments::search::header_stop(stop_name))
        }
        article {
            (departures(deps))
        }
    }
}

pub fn departures(deps: &[Departure]) -> Markup {
    let now = Timestamp::now();
    let current_pos = deps
        .iter()
        .position(|dep| dep.planned.timestamp() > now)
        .unwrap_or_default();
    let start_pos = current_pos.saturating_sub(5);
    let deps = &deps[start_pos..];

    html! {
        @for dep in deps {
            train-row .technical[dep.platform.is_none()] .past[dep.planned.timestamp() < now] {
                train-comm {
                    a href=(paths::train_with_date::link(&dep.comm, &dep.date)) {
                        (&dep.category) " " (&dep.comm)
                    }
                }
                train-heading {
                    train-remarks {
                        @if let Some(name) = &dep.name {
                            (name)
                        }
                    }
                    train-headsign {
                        (&dep.headsign)
                    }
                }
                train-departure {
                    departure-planned {
                        (dep.planned.time())
                    }
                    departure-actual {
                        (dep.actual.as_deref().unwrap_or_default())
                    }
                    departure-platform {
                        @if let Some(platform) = &dep.platform {
                            (platform)
                        }
                    }
                }
            }
        }
    }
}

pub fn title(stop: &str) -> String {
    format!("Departures from {stop} – {APP_NAME}")
}
