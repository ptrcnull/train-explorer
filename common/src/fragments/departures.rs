use maud::{Markup, html};

use crate::{APP_NAME, paths, types::departure::Departure};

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
    html! {
        @for dep in deps {
            train-row .technical[dep.platform.is_none()] {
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
                        (&dep.planned)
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
