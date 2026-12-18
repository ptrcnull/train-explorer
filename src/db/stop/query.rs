use std::collections::HashMap;

use diesel::{BoolExpressionMethods as _, QueryDsl as _, RunQueryDsl as _, TextExpressionMethods};

use crate::{
    db::{Database, schema},
    error::{Error, WithError as _},
};

use super::models::Stop;

impl Database {
    pub fn get_stops(&mut self) -> Result<HashMap<i32, Stop>, Error> {
        let existing = schema::stops::table
            .load::<Stop>(&mut self.conn()?)
            .with_err_msg("could not get stops")?
            .into_iter()
            .map(|stop| (stop.id, stop))
            .collect::<HashMap<_, _>>();
        Ok(existing)
    }

    pub fn get_all_stops(&mut self) -> Result<Vec<Stop>, Error> {
        let res = schema::stops::table
            .load::<Stop>(&mut self.conn()?)
            .with_err_msg("could not get stops")?;

        Ok(res)
    }

    pub fn get_stops_by_name(&mut self, name: &str) -> Result<Vec<Stop>, Error> {
        use schema::stops;

        let pat = format!("%{name}%");

        let res = stops::table
            .filter(stops::kpd_name.like(&pat).or(stops::plk_name.like(&pat)))
            .limit(20)
            .load::<Stop>(&mut self.conn()?)
            .with_err_msg("could not get stops")?;

        Ok(res)
    }
}
