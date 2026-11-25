use diesel::{QueryDsl as _, RunQueryDsl as _};

use crate::error::{Error, WithError as _};

use super::super::{Database, schema};

impl Database {
    pub fn get_all_dates(&mut self) -> Result<Vec<String>, Error> {
        schema::trains::table
            .select(schema::trains::date)
            .distinct()
            .get_results::<String>(&mut self.conn)
            .with_err_msg("could not get dates")
    }
}
