use maud::{Markup, html};

use crate::{paths, types::train::DetailedTrain};

pub fn page(train: &DetailedTrain, hide_non_passenger: bool) -> Markup {
    html! {
        nav {
            (header(train, hide_non_passenger))
        }
        article {
            (train_details(train, hide_non_passenger))
        }
    }
}

pub fn header(train: &DetailedTrain, hide_non_passenger: bool) -> Markup {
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
            @if hide_non_passenger {
                a href="?hideNonPassenger=false" {
                    span.material-icons { "visibility_off" }
                }
            } @else {
                a href="?hideNonPassenger=true" {
                    span.material-icons { "visibility" }
                }
            }

            a href="" {
                span.material-icons { "refresh" }
            }
        }
    }
}

pub fn train_details(train: &DetailedTrain, hide_non_passenger: bool) -> Markup {
    html! {
        @for stop in &train.stops {
            @if !(hide_non_passenger && !stop.passenger) {
                stop-row .passenger[stop.passenger] {
                    stop-times .scheduled {
                        time-arrival {
                            (&stop.arrival.time)
                        }
                        time-departure {
                            (&stop.departure.time)
                        }
                    }
                    stop-times .actual {
                        time-arrival {}
                        time-departure {}
                    }

                    stop-name {
                        a href=(paths::stop::link(&stop.name)) {
                            (&stop.name)
                        }
                    }
                }
            }
        }
    }
}
