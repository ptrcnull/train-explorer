use std::sync::Mutex;

use common::types::stop::Stop;
use rouille::Response;
use rouille_util::try_or_error;

use crate::{db::Database, error::Error};

pub fn get_all_stops(db: &Mutex<Database>) -> Response {
    let mut db = db.lock().unwrap();
    let stops = try_or_error!(db.get_all_stops());
    let s_stops = stops
        .into_iter()
        .map(|stop| Stop {
            id: stop.id,
            name: stop.plk_name.unwrap_or(stop.kpd_name),
        })
        .collect::<Vec<_>>();

    Response::json(&s_stops)
}

pub fn search_raw(db: &Mutex<Database>, name: &str) -> Result<Vec<Stop>, Error> {
    let name = name.replace('+', " ");

    let mut db = db.lock().unwrap();
    let stops = db.get_stops_by_name(&name)?;
    let s_stops = stops
        .into_iter()
        .map(|stop| Stop {
            id: stop.id,
            name: stop.plk_name.unwrap_or(stop.kpd_name),
        })
        .collect::<Vec<_>>();

    Ok(s_stops)
}

pub fn get_stops(db: &Mutex<Database>, name: String) -> Response {
    let s_stops = try_or_error!(search_raw(db, &name));

    Response::json(&s_stops)
}
