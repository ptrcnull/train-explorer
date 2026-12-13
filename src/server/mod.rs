use std::{
    collections::HashMap,
    io::stderr,
    sync::{Mutex, RwLock},
};

use chrono::{Days, Utc};
use common::paths;
use rouille::{Request, Response, router};
use rouille_util::try_or_error;

mod v1;

use crate::{
    compat::{JResponse, get_trains_for_date},
    db::Database,
    error::Error,
};

pub fn run_server(bind: &str) -> Result<(), Error> {
    let server = Server::new()?;

    rouille::start_server(bind, move |request| {
        rouille::log(request, stderr(), || server.serve(request))
    });
}

struct Server {
    cache: RwLock<HashMap<String, JResponse>>,
    database: Mutex<Database>,
}

impl Server {
    fn new() -> Result<Self, Error> {
        let mut db = Database::connect()?;

        let mut cache = HashMap::new();

        let today = Utc::now().date_naive();
        let yesterday = today - Days::new(1);
        let tomorrow = today + Days::new(1);

        for date in [yesterday, today, tomorrow] {
            let trains = get_trains_for_date(&mut db, &date.to_string())?;
            cache.insert(date.to_string(), trains);
        }

        let server = Self {
            cache: RwLock::new(cache),
            database: Mutex::new(db),
        };

        Ok(server)
    }

    fn serve(&self, request: &Request) -> Response {
        router!(request,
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

            _ => Response::empty_404()
        )
    }

    fn generate_json(&self, filename: &str) -> Response {
        if let Some(resp) = self.cache.read().unwrap().get(filename) {
            return Response::json(&resp);
        }

        let mut db = self.database.lock().unwrap();

        let response = try_or_error!(get_trains_for_date(&mut db, filename));

        Response::json(&response)
    }
}
