use jiff::{ToSpan, civil::Date};
use maud::{Markup, html};

use crate::{APP_NAME, paths, settings::Settings, types::train::DetailedTrain};

pub fn page(train: &DetailedTrain, settings: &Settings) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (header(train))
        }
        article {
            (train_details(train, settings))
        }
    }
}

pub fn page_search() -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (super::search::header_train(""))
        }
        article {}
    }
}

pub fn page_error(name: &str, error: &str) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            nav-main {
                (name)
            }
        }
        article {
            (error)
        }
    }
}

pub fn header(train: &DetailedTrain) -> Markup {
    html! {
        nav-side {}
        nav-main {
            (&train.category) " " (&train.comm)

            @if let Some(name) = &train.name {
                " " (name)
            }

             " (" (&train.number) ")"
        }
        nav-side {
            a href="" data-action="refresh" {
                span.material-icons { "refresh" }
            }
        }
    }
}

pub fn train_details(train: &DetailedTrain, settings: &Settings) -> Markup {
    let date: Date = train.date.parse().unwrap();
    let prev_date = date - 1.day();
    let next_date = date + 1.day();

    html! {
        controls-row {
            a.material-icons href=(paths::train_with_date::link(&train.comm, &prev_date.to_string())) {
                "chevron_left"
            }
            (&train.date)
            a.material-icons href=(paths::train_with_date::link(&train.comm, &next_date.to_string())) {
                "chevron_right"
            }
        }

        @for stop in &train.stops {
            stop-row .passenger[stop.passenger] {
                stop-times .scheduled {
                    time-arrival {
                        @if settings.show_seconds {
                            (&stop.arrival.time)
                        } @else {
                            (&stop.arrival.time[0..5])
                        }
                    }
                    time-departure {
                        @if settings.show_seconds {
                            (&stop.departure.time)
                        } @else {
                            (&stop.departure.time[0..5])
                        }
                    }
                }
                stop-times .actual {
                    time-arrival {}
                    time-departure {}
                }

                stop-name {
                    a href=(paths::departures::link(&stop.name)) {
                        (&stop.name)
                    }
                }

                stop-platform {
                    stop-platform-current {
                        @if let Some(platform) = &stop.platform {
                            (platform)
                        }
                    }
                    stop-platform-new {
                        @if let Some(platform) = &stop.new_platform {
                            (platform)
                        }
                    }
                }
            }
        }
    }
}

pub fn title(train: &DetailedTrain) -> String {
    format!("{} {} – {APP_NAME}", train.category, train.comm)
}
