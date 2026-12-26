use jiff::{ToSpan, civil::Date};
use maud::{Markup, html};

use crate::{
    APP_NAME, paths,
    settings::Settings,
    types::train::{DetailedTrain, DetailedTrainStop},
};

pub fn page(train: &DetailedTrain, settings: &Settings) -> Markup {
    html! {
        nav {
            (super::navbar::sidebar_button())
            (header(train, settings))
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

fn number_is_comm(number: &str, comm: &str) -> bool {
    if number.contains(comm) {
        return true;
    }

    let trimmed = number.split('/').next().unwrap();
    let num: i32 = trimmed.parse().unwrap_or_default();
    let num_other = if num % 2 == 0 { num + 1 } else { num - 1 };

    comm == num_other.to_string()
}

fn is_name_line(name: &str) -> bool {
    let prefix = name.trim_end_matches(|c: char| c.is_numeric());
    prefix.len() != name.len() && (prefix == "EX" || prefix == "PX" || prefix == "P")
}

pub fn header(train: &DetailedTrain, settings: &Settings) -> Markup {
    let show_number = !number_is_comm(&train.number, &train.comm) && settings.show_alt_number;

    let (name, line) = match train.name.as_deref() {
        Some(name) if let Some(pos) = name.find('(') => {
            let (sname, line) = name.split_at(pos);

            if let Some(line) = line.trim().strip_prefix('(')
                && let Some(line) = line.strip_suffix(')')
            {
                (Some(sname), Some(line))
            } else {
                (Some(name), None)
            }
        }
        Some(name) if is_name_line(name) => (None, Some(name)),
        Some(name) => (Some(name), None),
        None => (None, None),
    };

    html! {
        nav-side {}
        nav-main {
            train-category {
                (&train.category)
            }
            " " (&train.comm)

            @if let Some(line) = line {
                " [" (line) "]"
            }

            @if show_number {
                " (" (&train.number) ")"
            }

            @if let Some(name) = name {
                br;
                train-name { (name) }
            }
        }
        nav-side {
            a href="" data-action="refresh" {
                span.material-icons { "refresh" }
            }
        }
    }
}

fn stop_row(stop: &DetailedTrainStop, settings: &Settings) -> Markup {
    html! {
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
            @if !(!settings.show_technical && !stop.passenger) {
                (stop_row(stop, settings))
            }
        }
    }
}

pub fn title(train: &DetailedTrain) -> String {
    format!("{} {} – {APP_NAME}", train.category, train.comm)
}
