use maud::{Markup, html};

use crate::{paths, types::train::DetailedTrain};

pub fn page(train: &DetailedTrain) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (header(train))
        }
        article {
            (train_details(train))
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

pub fn train_details(train: &DetailedTrain) -> Markup {
    html! {
        @for stop in &train.stops {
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
