use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash, Hasher},
    io::{Read, stderr},
    sync::RwLock,
};

use chrono::{Days, Utc};
use common::{paths, settings::Settings};
use rouille::{Request, Response, router};
use rouille_util::{load_file, script, style, try_or_error};

use crate::{
    compat::{JResponse, get_trains_for_date},
    db::Database,
    error::{Error, WithError as _},
};

mod pages;

pub mod v1;

pub fn run_server(bind: &str) -> Result<(), Error> {
    let server = Server::new()?;

    rouille::start_server(bind, move |request| {
        rouille::log(request, stderr(), || server.serve(request))
    });
}

struct Server {
    cache: RwLock<HashMap<String, JResponse>>,
    database: Database,
}

fn calculate_etag(data: &[u8]) -> String {
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

impl Server {
    fn new() -> Result<Self, Error> {
        let db = Database::connect()?;

        let mut cache = HashMap::new();

        let today = Utc::now().date_naive();
        let yesterday = today - Days::new(1);
        let tomorrow = today + Days::new(1);

        for date in [yesterday, today, tomorrow] {
            let trains = get_trains_for_date(&db, &date.to_string())?;
            cache.insert(date.to_string(), trains);
        }

        let server = Self {
            cache: RwLock::new(cache),
            database: db,
        };

        Ok(server)
    }

    fn serve(&self, request: &Request) -> Response {
        let cookies = rouille::input::cookies(request).collect::<HashMap<_, _>>();
        let settings = Settings::from_cookies(cookies);

        router!(request,
            // new frontend
            (GET) ["/"] => pages::front_page(),
            (GET) [paths::search::pat] => pages::search(&self.database, request.get_param("stop")),
            (GET) [paths::departures_empty::pat] => pages::departures(&self.database, String::new()),
            (GET) [paths::departures::pat, stop: String] => pages::departures(&self.database, stop),
            (GET) [paths::train::pat, number: String] => pages::train(&settings, &self.database, None, number),
            (GET) [paths::train_with_date::pat, number: String, date: String] => pages::train(&settings, &self.database, Some(date), number),
            (GET) [paths::settings::pat] => pages::settings(&settings),
            (POST) [paths::settings::pat] => save_settings(&settings, request),

            (GET) ["/css/main.css"] => style!("../static/css/main.css"),
            (GET) ["/css/departures.css"] => style!("../static/css/departures.css"),
            (GET) ["/css/icons.css"] => style!("../static/css/icons.css"),
            (GET) ["/css/navbar.css"] => style!("../static/css/navbar.css"),
            // (GET) ["/css/options.css"] => style!("../static/css/options.css"),
            (GET) ["/css/search.css"] => style!("../static/css/search.css"),
            (GET) ["/css/select.css"] => style!("../static/css/select.css"),
            (GET) ["/css/settings.css"] => style!("../static/css/settings.css"),
            (GET) ["/css/sidebar.css"] => style!("../static/css/sidebar.css"),
            (GET) ["/css/train.css"] => style!("../static/css/train.css"),

            (GET) ["/js/main.js"] => script!("../static/js/main.js"),
            (GET) ["/js/select.js"] => script!("../static/js/select.js"),

            (GET) ["/js/client/client.js"] => script!("../../client/pkg/client.js"),
            (GET) ["/js/client/client_bg.wasm"] => {
                let file = load_file!("../../client/pkg/client_bg.wasm");
                let etag = calculate_etag(&file);

                Response::from_data("application/wasm", file).with_etag(request, etag)
            },

            (GET) ["/js/components/searchBox.js"] => script!("../static/js/components/searchBox.js"),

            (GET) ["/fonts/MaterialIcons.woff2"] => Response::from_data("font/woff2", load_file!("../static/fonts/MaterialIcons.woff2")),

            (GET) ["/favicon.svg"] => Response::from_data("image/svg+xml", load_file!("../static/favicon.svg")),

            // "api"
            (GET) ["/output/{filename}", filename: String] => {
                self.generate_json(filename.strip_suffix(".json").unwrap_or(&filename))
            },

            // api v1
            (GET) [paths::v1_stops_all::pat] => v1::stops::get_all_stops(&self.database),
            (GET) [paths::v1_stops_search::pat, search: String] => v1::stops::get_stops(&self.database, search),

            (GET) [paths::v1_dates::pat] => v1::dates::get_list(&self.database),
            (GET) [paths::v1_dates_date::pat, date: String] => v1::dates::get_trains(&self.database, &date),
            (GET) [paths::v1_dates_date_train::pat, date: String, train: String] => v1::train::get_train_by_date(&self.database, &date, &train),

            (GET) [paths::v1_departures::pat, stop: String] => v1::departures::get(&self.database, &stop),

            (GET) [paths::v1_trains_train::pat, train: String] => v1::train::get_train(&self.database, &train),

            (GET) [paths::v1_trains_train::pat, train: String] => v1::train::get_train(&self.database, &train),

            _ => {
                if request.header("accept").is_some_and(|hdr| hdr.contains("text/html")) {
                    return pages::not_found_page(request.raw_url()).with_status_code(404);
                }

                Response::empty_404()
            }
        )
    }

    fn generate_json(&self, filename: &str) -> Response {
        if let Some(resp) = self.cache.read().unwrap().get(filename) {
            return Response::json(&resp);
        }

        let response = try_or_error!(get_trains_for_date(&self.database, filename));

        Response::json(&response)
    }
}

fn save_settings(old_settings: &Settings, request: &Request) -> Response {
    let mut body = try_or_error!(request.data().with_err_msg("get form data"));
    let mut data = Vec::new();
    try_or_error!(
        body.read_to_end(&mut data)
            .with_err_msg("could not read body")
    );

    let form: HashMap<String, String> = rouille::input::post::form_urlencoded::parse(&data)
        .into_iter()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    let settings = Settings::from_form(&form);
    let old_cookies = old_settings.as_cookies();
    let cookies = settings.as_cookies();

    let mut res = pages::settings(&settings);

    for (name, value) in cookies {
        if old_cookies.get(name) != Some(&value) {
            let header_value = format!("{name}={value}");
            res = res.with_additional_header("Set-Cookie", header_value);
        }
    }

    res
}
