use diesel::{ExpressionMethods as _, QueryDsl, RunQueryDsl as _, TextExpressionMethods as _};

use crate::{
    db::models::Vehicle,
    error::{Error, WithError as _},
};

use super::{Database, models::Train, schema};

mod route;

pub use route::RouteItem;

impl Database {
    pub fn get_all_dates(&mut self) -> Result<Vec<String>, Error> {
        schema::trains::table
            .select(schema::trains::date)
            .distinct()
            .get_results::<String>(&mut self.conn)
            .with_err_msg("could not get dates")
    }

    pub fn get_trains(&mut self, date: &str) -> Result<Vec<Train>, Error> {
        schema::trains::table
            .filter(schema::trains::date.eq(date))
            .load::<Train>(&mut self.conn)
            .with_err_msg("could not get trains from database")
    }

    pub fn get_vehicles(&mut self, train_id: &str) -> Result<Vec<Vehicle>, Error> {
        schema::vehicles::table
            .filter(schema::vehicles::train.eq(train_id))
            .get_results::<Vehicle>(&mut self.conn)
            .with_err_msg("could not get vehicles")
    }

    pub fn get_vehicles_by_date(&mut self, date: &str) -> Result<Vec<Vehicle>, Error> {
        schema::vehicles::table
            .filter(schema::vehicles::train.like(format!("{date}%")))
            .get_results::<Vehicle>(&mut self.conn)
            .with_err_msg("could not get vehicles")
    }
}
