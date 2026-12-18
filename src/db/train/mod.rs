use diesel::{ExpressionMethods as _, QueryDsl, RunQueryDsl as _};

use crate::error::{Error, WithError as _};

use super::{Database, schema};

pub mod models;
mod query;

use models::Train;

impl Database {
    pub fn get_trains(&mut self, date: &str) -> Result<Vec<Train>, Error> {
        schema::trains::table
            .filter(schema::trains::date.eq(date))
            .load::<Train>(&mut self.conn()?)
            .with_err_msg("could not get trains from database")
    }
}
