use diesel::{ExpressionMethods as _, QueryDsl, RunQueryDsl as _, TextExpressionMethods as _};

use crate::error::{Error, WithError as _};

use super::{Database, schema};

pub mod models;

use models::Vehicle;

impl Database {
    pub fn get_vehicles(&mut self, train_id: &str) -> Result<Vec<Vehicle>, Error> {
        schema::vehicles::table
            .filter(schema::vehicles::train.eq(train_id))
            .get_results::<Vehicle>(&mut self.conn()?)
            .with_err_msg("could not get vehicles")
    }

    pub fn get_vehicles_by_date(&mut self, date: &str) -> Result<Vec<Vehicle>, Error> {
        schema::vehicles::table
            .filter(schema::vehicles::train.like(format!("{date}%")))
            .get_results::<Vehicle>(&mut self.conn()?)
            .with_err_msg("could not get vehicles")
    }
}
