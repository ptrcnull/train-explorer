use std::sync::Mutex;

use chrono::Utc;
use common::fragments;
use maud::{DOCTYPE, Markup, html};
use rouille::Response;
use rouille_util::try_or_error;

use crate::{db::Database, server::v1};

fn page(title: &str, markup: Markup) -> Markup {
    html!(
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                title { (title) }
                link rel="stylesheet" href="/css/main.css";
                link rel="stylesheet" href="/css/select.css";
            }
            body {
                (sidebar())
                main {
                    (markup)
                }

                script type="module" src="/js/main.js" {};
            }
        }
    )
}

fn sidebar() -> Markup {
    html! {
        aside {
            sidebar-logo {
                h3 { "trains" }
            }
            sidebar-items {
                a id="sidebarShowDepartures" { "Departures" }
                a id="sidebarTrainByNumber" { "Train by number" }
                a id="sidebarSettings" { "Settings" }
            }
        }
    }
}

pub fn front_page() -> Response {
    let text = page(
        "trains.ptrc.gay",
        html! {
            "front page goes here"
        },
    );
    Response::html(text)
}

pub fn not_found_page() -> Response {
    let text = page(
        "trains.ptrc.gay",
        html! {
            "Page not found"
        },
    );
    Response::html(text)
}

pub fn departures(db: &Mutex<Database>, station: String) -> Response {
    let deps = try_or_error!(v1::departures::get_raw(db, &station));

    let header = fragments::departures::header();
    let main = fragments::departures::departures(&deps);

    let text = page(
        &format!("{station} – trains"),
        html! {
            nav {
                (header)
            }
            article {
                (main)
            }
        },
    );

    Response::html(text)
}

fn get_today() -> String {
    let now = Utc::now();

    now.date_naive().to_string()
}

pub fn train(db: &Mutex<Database>, date: Option<String>, id: String) -> Response {
    let date = date.unwrap_or_else(get_today);

    let train = try_or_error!(v1::train::find_train(db, &date, &id));

    let header = fragments::train::header(&train);
    let main = fragments::train::train_details(&train);

    let text = page(
        &format!("{} – trains", train.comm),
        html! {
            nav {
                (header)
            }
            article {
                (main)
            }
        },
    );

    Response::html(text)
}
