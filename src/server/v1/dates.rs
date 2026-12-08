use std::sync::Mutex;

use rouille::Response;
use rouille_util::try_or_error;

use crate::db::Database;

pub fn get_list(db: &Mutex<Database>) -> Response {
    let mut db = db.lock().unwrap();
    let mut dates = try_or_error!(db.get_all_dates());
    dates.sort();
    Response::json(&dates)
}

pub fn get_trains(db: &Mutex<Database>, date: &str) -> Response {
    let mut db = db.lock().unwrap();
    let mut res = try_or_error!(db.get_trains_on_date(date));
    res.sort_by_key(|a| {
        Some(&a.comm)
            .filter(|a| !a.is_empty())
            .and_then(|a| a.parse().ok())
            .or(Some(&a.number)
                .filter(|a| !a.is_empty())
                .map(|a| {
                    a.chars()
                        .take_while(|a| a.is_ascii_digit())
                        .collect::<String>()
                })
                .and_then(|a| a.parse().ok()))
            .unwrap_or(-1)
    });
    Response::json(&res)
}
