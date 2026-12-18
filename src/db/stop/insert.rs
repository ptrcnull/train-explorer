use diesel::{ExpressionMethods as _, RunQueryDsl as _};

use crate::{
    db::{Database, schema},
    error::{Error, WithError as _},
};

use super::models::Stop;

impl Database {
    pub fn save_stops(&mut self, stops: Vec<Stop>) -> Result<(), Error> {
        use diesel::upsert::excluded;
        use schema::stops::*;

        diesel::insert_into(table)
            .values(stops)
            .on_conflict(id)
            .do_update()
            .set((
                epa.eq(excluded(epa)),
                hafas.eq(excluded(hafas)),
                kpd_name.eq(excluded(kpd_name)),
                plk_name.eq(excluded(plk_name)),
            ))
            .execute(&mut self.conn()?)
            .with_err_msg("could not save stops")?;

        Ok(())
    }
}
