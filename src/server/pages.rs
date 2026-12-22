use std::collections::HashMap;

use chrono::Utc;
use common::{
    fragments, get_version_info, paths,
    routes::{ParamHolder, Route, RouteResult, search::SearchRoute},
    settings::Settings,
    types::stop::Stop,
};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use rouille::{Request, Response};
use rouille_util::try_or_error;

use crate::{db::Database, error::Error, server::v1};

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

struct RequestWrapper<'a>(&'a Request);

impl<'a> ParamHolder for RequestWrapper<'a> {
    fn get_param(&self, name: &str) -> Option<String> {
        self.0.get_param(name)
    }
}

struct ApiClient<'a>(&'a Database);

impl<'a> common::api::ApiClient<Error> for ApiClient<'a> {
    async fn stops(&self, search: &str) -> Result<Vec<Stop>, Error> {
        v1::stops::search_raw(self.0, search)
    }
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: std::sync::LazyLock<tokio::runtime::Runtime> = std::sync::LazyLock::new(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("itc-tokio-runtime")
            .build()
            .expect("tokio no spawn :(")
    });
    &RUNTIME
}

fn render_route(db: &Database, route: impl Route) -> Response {
    let api = ApiClient(db);

    let rt = runtime();
    let res = rt.block_on(async { route.render(api).await });

    match res {
        Ok(RouteResult::Redirect(href)) => Response::redirect_308(href),
        Ok(RouteResult::Page(title, body)) => {
            let text = page(&title, body);
            Response::html(text)
        }
        Err(err) => {
            let title = fragments::error::title();
            let body = fragments::error::page(&err.to_string());
            let text = page(&title, body);
            Response::html(text)
        }
    }
}

pub fn search(db: &Database, request: &Request) -> Response {
    let params = RequestWrapper(request);
    let route = SearchRoute::new(&params);

    render_route(db, route)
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
