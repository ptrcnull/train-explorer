use std::collections::HashMap;

use diesel::RunQueryDsl as _;

use crate::{
    db::{Database, schema},
    error::{Error, WithError as _},
};

use super::models::Stop;

impl Database {
    pub fn get_stops(&mut self) -> Result<HashMap<i32, Stop>, Error> {
        let existing = schema::stops::table
            .load::<Stop>(&mut self.conn)
            .with_err_msg("could not get stops")?
            .into_iter()
            .map(|stop| (stop.id, stop))
            .collect::<HashMap<_, _>>();
        Ok(existing)
    }
}
