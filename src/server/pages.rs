use std::collections::HashMap;

use common::{
    fragments, get_version_info, paths,
    routes::{
        Route, RouteInput, RouteResult, departures::DeparturesRoute, search::SearchRoute,
        train::TrainRoute,
    },
    settings::Settings,
};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use rouille::{Request, Response};

use crate::{db::Database, server::app::App};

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

impl<'a> RouteInput for RequestWrapper<'a> {
    fn get_path(&self) -> Vec<String> {
        self.0
            .url()
            .split('/')
            .skip(2)
            .map(|a| a.to_owned())
            .collect()
    }

    fn get_param(&self, name: &str) -> Option<String> {
        self.0.get_param(name)
    }
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: std::sync::LazyLock<tokio::runtime::Runtime> = std::sync::LazyLock::new(|| {
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("pkpic-spotter-rust-async")
            .build()
            .expect("tokio no spawn :(")
    });
    &RUNTIME
}

fn render_route<R: Route>(db: &Database, request: &Request) -> Response {
    let route = R::new(&RequestWrapper(request));

    let app = App::new(db, request);

    let rt = runtime();
    let res = rt.block_on(async { route.render(&app).await });

    let mut res = match res {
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
    };

    for (header, value) in app.headers.take() {
        res = res.with_additional_header(header, value);
    }

    res
}

pub fn search(db: &Database, request: &Request) -> Response {
    render_route::<SearchRoute>(db, request)
}

pub fn departures(db: &Database, request: &Request) -> Response {
    render_route::<DeparturesRoute>(db, request)
}

pub fn train(db: &Database, request: &Request) -> Response {
    render_route::<TrainRoute>(db, request)
}

pub fn settings(settings: &Settings) -> Response {
    let text = page(
        &fragments::settings::title(),
        fragments::settings::page(settings),
    );
    Response::html(text)
}
