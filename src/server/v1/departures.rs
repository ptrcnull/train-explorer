use std::sync::Mutex;

use common::types::departure::Departure;
use jiff::Timestamp;
use rouille::Response;
use rouille_util::try_or_error;

use crate::{
    db::Database,
    error::{Error, WithError, bail},
};

pub fn get_raw(db: &Mutex<Database>, name: &str) -> Result<Vec<Departure>, Error> {
    let name = name.replace('+', " ");
    let now = Timestamp::now()
        .in_tz("Europe/Warsaw")
        .with_err_msg("could not get current time")?;

    let date = now.date().to_string();

    let mut db = db.lock().unwrap();

    let may_stop = db.get_stops_by_name(&name)?;

    let stop = if let Some(stop) = may_stop
        .iter()
        .find(|stop| stop.kpd_name == name && stop.plk_name.as_deref() == Some(&name))
    {
        stop
    } else if let Some(stop) = may_stop.first() {
        stop
    } else {
        bail!("stop does not exist: {name}");
    };

    let departures = db.get_departures_from_stop(date.clone(), stop.id)?;

    Ok(departures)
}

pub fn get(db: &Mutex<Database>, name: &str) -> Response {
    let departures = try_or_error!(get_raw(db, name));

    Response::json(&departures)
}
