use maud::{Markup, html};

use crate::{paths, types::departure::Departure};

pub fn page(deps: &[Departure]) -> Markup {
    html! {
        nav {
            (header())
        }
        article {
            (departures(deps))
        }
    }
}

pub fn header() -> Markup {
    html! {
        nav-main {
            form action="/departures" {
                input type="text" name="stop" placeholder="Search stations...";
            }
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
