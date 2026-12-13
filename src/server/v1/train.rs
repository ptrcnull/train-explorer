use std::sync::Mutex;

use common::types::train::DetailedTrain;
use rouille::Response;
use rouille_util::try_or_error;

use crate::{
    db::{self, Database},
    error::{Error, bail},
};

pub fn get_train_raw(db: &Mutex<Database>, id: &str) -> Result<DetailedTrain, Error> {
    let id = id.replace('_', "/");

    let mut db = db.lock().unwrap();

    let train = db.get_train_by_id(&id)?;

    db.get_detailed_train(train)
}

pub fn get_train(db: &Mutex<Database>, id: &str) -> Response {
    let train = try_or_error!(get_train_raw(db, id));

    Response::json(&train)
}

pub fn find_raw_train(db: &Mutex<Database>, date: &str, num: &str) -> Result<db::Train, Error> {
    let mut db = db.lock().unwrap();

    if num.contains('-')
        && let Ok(train) = db.get_train_by_id(num)
    {
        return Ok(train);
    }

    let mut nums = vec![num.to_owned()];

    if let Ok(num) = num.parse::<i32>() {
        let (num, other) = if num % 2 == 0 {
            (num, num + 1)
        } else {
            (num - 1, num)
        };
        nums.push(format!("{num}/{}", other % 10));
        nums.push(format!("{other}/{}", num % 10));
    }

    for num in nums {
        if let Ok(train) = db.get_train_by_number(date, &num) {
            return Ok(train);
        }
    }

    bail!(NotFound, "train not found: {date}/{num}")
}

pub fn find_train(db: &Mutex<Database>, date: &str, num: &str) -> Result<DetailedTrain, Error> {
    let num = num.replace('_', "/");

    let train = find_raw_train(db, date, &num)?;

    let mut db = db.lock().unwrap();

    db.get_detailed_train(train)
}

pub fn get_train_by_date(db: &Mutex<Database>, date: &str, num: &str) -> Response {
    let train = try_or_error!(find_train(db, date, num));

    Response::json(&train)
}
