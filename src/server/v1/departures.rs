use std::sync::Mutex;

use common::types::{departure::Departure, stop::Stop};
use jiff::Timestamp;
use rouille::Response;
use rouille_util::try_or_error;

use crate::{
    db::Database,
    error::{Error, WithError, bail},
};

pub fn get_stop(db: &Mutex<Database>, name: &str) -> Result<Stop, Error> {
    let mut db = db.lock().unwrap();
    let mut stops = db.get_stops_by_name(name)?;

    let stop = if let Some(idx) = stops
        .iter()
        .position(|stop| stop.kpd_name == name || stop.plk_name.as_deref() == Some(name))
    {
        stops.remove(idx)
    } else if !stops.is_empty() {
        stops.remove(0)
    } else {
        bail!("stop not found: {name}")
    };

    Ok(Stop {
        id: stop.id,
        name: stop.plk_name.unwrap_or(stop.kpd_name),
    })
}

pub fn get_raw(db: &Mutex<Database>, name: &str) -> Result<Vec<Departure>, Error> {
    let name = name.replace('+', " ");

    let stop = get_stop(db, &name)?;

    get_raw_id(db, stop.id)
}

pub fn get_raw_id(db: &Mutex<Database>, id: i32) -> Result<Vec<Departure>, Error> {
    let now = Timestamp::now()
        .in_tz("Europe/Warsaw")
        .with_err_msg("could not get current time")?;

    let date = now.date().to_string();

    let mut db = db.lock().unwrap();

    let departures = db.get_departures_from_stop(date.clone(), id)?;

    Ok(departures)
}

pub fn get(db: &Mutex<Database>, name: &str) -> Response {
    let departures = try_or_error!(get_raw(db, name));

    Response::json(&departures)
}
