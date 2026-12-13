use diesel::{
    BoolExpressionMethods as _, ExpressionMethods as _, JoinOnDsl as _, QueryDsl as _,
    RunQueryDsl as _, alias,
};

use common::types::{departure::Departure, train::Train as CommonTrain};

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

    pub fn get_departures_from_stop(
        &mut self,
        date: String,
        stop: i32,
    ) -> Result<Vec<Departure>, Error> {
        use schema::{route_stops, routes, stop_events, stop_times, stops, trains};

        #[derive(diesel::Queryable)]
        struct RowTrain {
            id: String,
            category: String,
            comm: String,
            number: String,
            name: String,
        }

        #[derive(diesel::Queryable)]
        struct RowStop {
            name: String,
            time: String,
            platform: Option<String>,
            track: Option<String>,
        }

        let (rs_first, rs_last, se_first, se_last, s_first, s_last, st_first, st_last) = alias! {
            route_stops as rs_first,
            route_stops as rs_last,
            stop_events as se_first,
            stop_events as se_last,
            stops as s_first,
            stops as s_last,
            stop_times as st_first,
            stop_times as st_last,
        };

        let rs_first_rid = rs_first.field(route_stops::route_id);
        let rs_first_se = rs_first.field(route_stops::stop_event);

        let rs_last_rid = rs_last.field(route_stops::route_id);
        let rs_last_lp = rs_last.field(route_stops::route_lp);
        let rs_last_se = rs_last.field(route_stops::stop_event);

        let se_first_id = se_first.field(stop_events::id);
        let se_first_sid = se_first.field(stop_events::stop_id);
        let se_first_st = se_first.field(stop_events::departure);

        let se_last_id = se_last.field(stop_events::id);
        let se_last_sid = se_last.field(stop_events::stop_id);
        let se_last_st = se_last.field(stop_events::arrival);

        let s_first_id = s_first.field(stops::id);
        let s_first_name = s_first.field(stops::kpd_name);

        let s_last_id = s_last.field(stops::id);
        let s_last_name = s_last.field(stops::kpd_name);

        let st_first_id = st_first.field(stop_times::id);
        let st_first_time = st_first.field(stop_times::time);
        let st_first_platform = st_first.field(stop_times::platform);
        let st_first_track = st_first.field(stop_times::track);

        let st_last_id = st_last.field(stop_times::id);
        let st_last_time = st_last.field(stop_times::time);
        let st_last_platform = st_last.field(stop_times::platform);
        let st_last_track = st_last.field(stop_times::track);

        let select = (
            (
                trains::id,
                trains::category,
                trains::comm,
                trains::number,
                trains::name,
            ),
            (
                s_first_name,
                st_first_time,
                st_first_platform,
                st_first_track,
            ),
            (s_last_name, st_last_time, st_last_platform, st_last_track),
        );

        let rows = trains::table
            .filter(trains::date.eq(&date))
            .distinct()
            .inner_join(routes::table.on(routes::id.eq(trains::route)))
            .inner_join(rs_first.on(rs_first_rid.eq(trains::route)))
            .inner_join(
                rs_last.on(rs_last_rid
                    .eq(trains::route)
                    .and(rs_last_lp.eq(routes::last_passenger_stop))),
            )
            .inner_join(se_first.on(se_first_id.eq(rs_first_se).and(se_first_sid.eq(stop))))
            .inner_join(se_last.on(se_last_id.eq(rs_last_se)))
            .inner_join(s_first.on(s_first_id.eq(se_first_sid)))
            .inner_join(s_last.on(s_last_id.eq(se_last_sid)))
            .inner_join(st_first.on(st_first_id.eq(se_first_st)))
            .inner_join(st_last.on(st_last_id.eq(se_last_st)))
            .select(select)
            .order_by(st_first_time)
            .get_results::<(RowTrain, RowStop, RowStop)>(&mut self.conn)
            .with_err_msg("could not get trains")?;

        let trains = rows
            .into_iter()
            .map(|(train, first_stop, last_stop)| {
                let name = if train.name.is_empty() {
                    None
                } else {
                    Some(train.name)
                };

                let platform = if let Some(platform) = first_stop.platform {
                    if let Some(track) = first_stop.track {
                        Some(format!("{platform} / {track}"))
                    } else {
                        Some(platform)
                    }
                } else {
                    None
                };

                Departure {
                    id: train.id,
                    category: train.category,
                    comm: train.comm,
                    number: train.number,
                    name,
                    date: date.clone(),
                    headsign: last_stop.name,
                    planned: first_stop.time,
                    actual: None,
                    platform,
                }
            })
            .collect();

        Ok(trains)
    }
}
