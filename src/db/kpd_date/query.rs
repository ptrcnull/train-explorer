use diesel::{QueryDsl as _, RunQueryDsl as _};

use crate::db::{Database, schema};
use crate::error::{Error, WithError as _};

use super::models::KpdDate;

impl Database {
    pub fn get_kpd_dates(&mut self) -> Result<Vec<String>, Error> {
        schema::kpd_dates::table
            .select(schema::kpd_dates::columns::id)
            .get_results::<String>(&mut self.conn()?)
            .with_err_msg("could not get kpd dates")
    }

    pub fn save_kpd_date(&mut self, date: &str) -> Result<usize, Error> {
        let d = KpdDate { id: date };

        diesel::insert_into(schema::kpd_dates::table)
            .values(&d)
            .execute(&mut self.conn()?)
            .with_err_msg("could not insert kpd date")
    }
}
