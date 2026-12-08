use diesel::{ExpressionMethods as _, JoinOnDsl as _, QueryDsl as _, RunQueryDsl as _};

use common::types::train::Train as CommonTrain;

use crate::error::{Error, WithError as _};

use super::super::{Database, schema};

#[derive(diesel::Queryable)]
struct CommonTrainRow {
    id: String,
    category: String,
    comm: String,
    number: String,
    name: String,
    route: i32,
}

impl Database {
    pub fn get_all_dates(&mut self) -> Result<Vec<String>, Error> {
        schema::trains::table
            .select(schema::trains::date)
            .distinct()
            .get_results::<String>(&mut self.conn)
            .with_err_msg("could not get dates")
    }

    pub fn get_trains_on_date(&mut self, date: &str) -> Result<Vec<CommonTrain>, Error> {
        use schema::{routes, trains};

        let select = (
            trains::id,
            trains::category,
            trains::comm,
            trains::number,
            trains::name,
            trains::route,
        );

        let rows = trains::table
            .filter(trains::date.eq(date))
            .distinct()
            .inner_join(routes::table.on(routes::id.eq(trains::route)))
            .select(select)
            .get_results::<CommonTrainRow>(&mut self.conn)
            .with_err_msg("could not get trains")?;

        let mut trains = vec![];

        for row in rows {
            let name = if row.name.is_empty() {
                None
            } else {
                Some(row.name)
            };

            let train = CommonTrain {
                id: row.id,
                category: row.category,
                comm: row.comm,
                number: row.number,
                name,
                route_id: row.route,
            };
            trains.push(train);
        }

        Ok(trains)
    }
}
