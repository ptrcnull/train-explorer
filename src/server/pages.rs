use std::collections::HashMap;

use chrono::Utc;
use common::{fragments, get_version_info, paths, settings::Settings};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use rouille::{Request, Response};
use rouille_util::try_or_error;

use crate::{db::Database, server::v1};

fn page_with_data(title: &str, markup: Markup, data: &HashMap<&'static str, &str>) -> Markup {
    let version_info = get_version_info!();

    html!(
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="UTF-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";

                (version_info.meta_headers())

                title { (title) }
                link rel="stylesheet" href="/css/main.css";
                link rel="stylesheet" href="/css/select.css";
                link rel="icon" type="image/svg+xml" href="/favicon.svg";
            }
            body {
                (sidebar())
                main {
                    (markup)

                    @if let Ok(data) = serde_json::to_string(&data) {
                        script type="application/json" {
                            (PreEscaped(data))
                        }
                    }
                }

                script type="module" src="/js/main.js" {};
            }
        }
    )
}

fn page(title: &str, markup: Markup) -> Markup {
    page_with_data(title, markup, &HashMap::new())
}

fn sidebar() -> Markup {
    html! {
        aside {
            sidebar-logo {
                h3 {
                    a href="/" { "trains" }
                }
            }
            sidebar-items {
                a href=(paths::departures_empty::link()) { "Departures" }
                a href=(paths::train::link("")) { "Train by number" }
                a href=(paths::settings::link()) { "Settings" }
            }
        }
    }
}

pub fn front_page() -> Response {
    let version = get_version_info!();
    let text = page(
        &fragments::front_page::title(),
        fragments::front_page::page(&version, None),
    );
    Response::html(text)
}

pub fn not_found_page(path: &str) -> Response {
    let text = page(
        &fragments::not_found::title(),
        fragments::not_found::page(path),
    );
    Response::html(text)
}

pub fn search(db: &Database, request: &Request) -> Response {
    let stop = request.get_param("stop");
    let train = request.get_param("train");
    let query = request.get_param("query");

    if let Some(train) = &train {
        return Response::redirect_308(paths::train::link(train));
    }

    let stop = if let Some(query) = &query {
        if query.chars().all(|c: char| c.is_numeric() || c == '/') {
            return Response::redirect_308(paths::train::link(query));
        } else {
            query
        }
    } else if let Some(stop) = &stop {
        stop
    } else {
        return Response::redirect_308("/");
    };

    let stops = try_or_error!(v1::stops::search_raw(db, &stop));

    if stops.len() == 1 {
        return Response::redirect_308(paths::departures::link(&stops.first().unwrap().name));
    }

    let text = page(
        &fragments::search::title(&stop),
        fragments::search::page(&stop, &stops),
    );

    Response::html(text)
}

pub fn departures(db: &Database, station: String) -> Response {
    if station.is_empty() {
        return Response::html(page(
            &fragments::search::title(""),
            fragments::search::page("", &[]),
        ));
    }

    let station = station.replace('+', " ");

    let stop = try_or_error!(v1::departures::get_stop(db, &station));
    if stop.name != station && stop.id.to_string() != station {
        return Response::redirect_308(paths::departures::link(&stop.name));
        // return Response::redirect_308(paths::departures::link(&stop.id.to_string()));
    }

    let deps = try_or_error!(v1::departures::get_raw(db, &station));

    let text = page(
        &fragments::departures::title(&station),
        fragments::departures::page(&station, &deps),
    );

    Response::html(text)
}

fn get_today() -> String {
    let now = Utc::now();

    now.date_naive().to_string()
}

pub fn train(settings: &Settings, db: &Database, date: Option<String>, num: String) -> Response {
    if num.is_empty() {
        let text = page(
            &fragments::search::title(""),
            fragments::train::page_search(),
        );
        return Response::html(text);
    }

    let date = date.unwrap_or_else(get_today);

    let train = match v1::train::find_train(db, &date, &num) {
        Ok(train) => train,
        Err(err) => {
            let text = page(
                &fragments::error::title(),
                fragments::train::page_error(&num, &err.to_string()),
            );
            return Response::html(text);
        }
    };

    let mut data: HashMap<&str, &str> = HashMap::new();
    data.insert("train-id", &train.id);

    let text = page_with_data(
        &fragments::train::title(&train),
        fragments::train::page(&train, settings),
        &data,
    );

    Response::html(text)
}

pub fn settings(settings: &Settings) -> Response {
    let text = page(
        &fragments::settings::title(),
        fragments::settings::page(settings),
    );
    Response::html(text)
}
