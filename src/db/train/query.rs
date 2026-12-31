use std::collections::{HashMap, HashSet};

use diesel::debug_query;
use diesel::sqlite::Sqlite;
use diesel::{
    BoolExpressionMethods as _, ExpressionMethods as _, JoinOnDsl as _, QueryDsl as _,
    RunQueryDsl as _, alias, deserialize::Queryable,
};

use common::types::departure::Departure;
use common::types::train::{
    DetailedTrain, DetailedTrainStop, DetailedTrainStopTime, Train as CommonTrain,
};
use jiff::civil::{Date, Time};
use jiff::{Timestamp, ToSpan};

use crate::macros::timed;
use crate::{
    db::{Stop, StopTime, Train},
    error::{Error, WithError as _, error},
};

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
    pub fn get_all_dates(&self) -> Result<Vec<String>, Error> {
        schema::trains::table
            .select(schema::trains::date)
            .distinct()
            .get_results::<String>(&mut self.conn()?)
            .with_err_msg("could not get dates")
    }

    pub fn get_trains_on_date(&self, date: &str) -> Result<Vec<CommonTrain>, Error> {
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
            .get_results::<CommonTrainRow>(&mut self.conn()?)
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

    pub fn get_departures_from_stop(&self, date: Date, stop: i32) -> Result<Vec<Departure>, Error> {
        use schema::{route_stops, routes, stop_events, stop_times, stops, trains};

        let dates = &[
            // some fucked up sleepers?
            (date - 2.day()).to_string(),
            (date - 1.day()).to_string(),
            date.to_string(),
            (date + 1.day()).to_string(),
        ];

        let query = trains::table
            .distinct()
            .inner_join(route_stops::table.on(route_stops::route_id.eq(trains::route)))
            .inner_join(
                stop_events::table.on(stop_events::id
                    .eq(route_stops::stop_event)
                    .and(stop_events::stop_id.eq(stop))),
            )
            .filter(trains::date.eq_any(dates))
            // .filter(trains::date.eq(date.to_string()))
            .select((trains::all_columns, stop_events::departure));

        println!("{}", debug_query::<Sqlite, _>(&query));

        let trains = timed!(
            "get trains 1",
            query
                .get_results::<(Train, i32)>(&mut self.conn()?)
                .with_err_msg("could not get trains")?
        );

        let route_ids = trains.iter().map(|t| t.0.route).collect::<HashSet<_>>();

        let headsigns = timed!(
            "get headsigns",
            routes::table
                .filter(routes::id.eq_any(&route_ids))
                .inner_join(
                    route_stops::table.on(route_stops::route_id
                        .eq(routes::id)
                        .and(route_stops::route_lp.eq(routes::last_passenger_stop))),
                )
                .inner_join(stop_events::table.on(stop_events::id.eq(route_stops::stop_event)))
                .inner_join(stops::table.on(stops::id.eq(stop_events::stop_id)))
                .select((routes::id, stops::all_columns))
                .get_results::<(i32, Stop)>(&mut self.conn()?)
                .with_err_msg("could not get stop names")?
                .into_iter()
                .collect::<HashMap<_, _>>()
        );

        let mut routes: HashMap<i32, Vec<StopTime>> = HashMap::new();

        let rows = timed!(
            "get routes with schedules",
            route_stops::table
                .filter(route_stops::route_id.eq_any(&route_ids))
                .inner_join(stop_events::table.on(stop_events::id.eq(route_stops::stop_event)))
                .inner_join(stop_times::table.on(stop_times::id.eq(stop_events::departure)))
                .select((route_stops::route_id, stop_times::all_columns))
                .order_by((route_stops::route_id, route_stops::route_lp))
                .get_results::<(i32, StopTime)>(&mut self.conn()?)
                .with_err_msg("could not get schedules")?
        );

        for row in rows {
            routes.entry(row.0).or_default().push(row.1);
        }

        let mut departures = trains
            .into_iter()
            .map(|(train, event_id)| -> Result<_, Error> {
                let route = routes
                    .get(&train.route)
                    .with_err(|| error!("route not found: {}", train.route))?;

                let mut days = 0;
                let mut last_time = "00:00:00";

                let current = route
                    .iter()
                    .find(|s| {
                        if s.time.as_str() < last_time {
                            days += 1;
                        }
                        last_time = &s.time;
                        s.id == event_id
                    })
                    .with_err_msg("target stop not found")?;

                let name = if train.name.is_empty() {
                    None
                } else {
                    Some(train.name)
                };

                let platform = if let Some(platform) = &current.platform {
                    if let Some(track) = &current.track {
                        Some(format!("{platform} / {track}"))
                    } else {
                        Some(platform.clone())
                    }
                } else {
                    None
                };

                let headsign_stop = headsigns
                    .get(&train.route)
                    .with_err_msg("could not find headsign?")?;
                let headsign = headsign_stop
                    .plk_name
                    .as_deref()
                    .unwrap_or(&headsign_stop.kpd_name);

                let mut date: Date = train.date.parse().with_err_msg("invalid date")?;
                date += days.days();

                let time: Time = current.time.parse().with_err_msg("invalid time")?;
                let datetime = date
                    .to_datetime(time)
                    .in_tz("Europe/Warsaw")
                    .with_err_msg("could not put time in a timezone")?;

                Ok((
                    datetime.timestamp(),
                    Departure {
                        id: train.id,
                        category: train.category,
                        comm: train.comm,
                        number: train.number,
                        name,
                        date: train.date,
                        headsign: headsign.to_owned(),
                        planned: datetime,
                        actual: None,
                        platform,
                    },
                ))
            })
            .collect::<Result<Vec<(Timestamp, Departure)>, Error>>()?;

        departures.sort_by_key(|a| a.0);
        let departures = departures.into_iter().map(|a| a.1).collect();

        Ok(departures)
    }

    pub fn get_detailed_train(&self, train: Train) -> Result<DetailedTrain, Error> {
        use schema::{route_stops, routes, stop_events, stop_times, stops};

        let (st_arr, st_dep) = alias! {
            stop_times as st_arr,
            stop_times as st_dep,
        };

        let rows = routes::table
            .filter(routes::id.eq(train.route))
            .inner_join(route_stops::table.on(route_stops::route_id.eq(routes::id)))
            .inner_join(stop_events::table.on(stop_events::id.eq(route_stops::stop_event)))
            .inner_join(stops::table.on(stops::id.eq(stop_events::stop_id)))
            .inner_join(st_arr.on(st_arr.field(stop_times::id).eq(stop_events::arrival)))
            .inner_join(st_dep.on(st_dep.field(stop_times::id).eq(stop_events::departure)))
            .select((
                route_stops::distance,
                stop_events::passenger,
                stops::all_columns,
                st_arr.fields(stop_times::all_columns),
                st_dep.fields(stop_times::all_columns),
            ))
            .get_results::<DetailedTrainRow>(&mut self.conn()?)
            .with_err_msg("could not execute query")?;

        let train = DetailedTrain {
            id: train.id,
            date: train.date,
            category: train.category,
            comm: train.comm,
            number: train.number,
            name: if train.name.is_empty() {
                None
            } else {
                Some(train.name)
            },
            stops: rows.into_iter().map(DetailedTrainStop::from).collect(),
        };

        Ok(train)
    }

    pub fn get_train_by_id(&self, id: &str) -> Result<Train, Error> {
        use schema::trains;

        let train = trains::table
            .filter(trains::id.eq(id))
            .limit(1)
            .first::<Train>(&mut self.conn()?)
            .map_err(|err| match err {
                diesel::result::Error::NotFound => error!(NotFound, "train not found"),
                _ => error!("could not get train: {err}"),
            })?;

        Ok(train)
    }

    pub fn get_train_by_number(&self, date: &str, num: &str) -> Result<Train, Error> {
        use schema::trains;

        let train = trains::table
            .filter(
                trains::date
                    .eq(date)
                    .and(trains::number.eq(num).or(trains::comm.eq(num))),
            )
            .limit(1)
            .first::<Train>(&mut self.conn()?)
            .map_err(|err| match err {
                diesel::result::Error::NotFound => error!(NotFound, "train not found"),
                _ => error!("could not get train: {err}"),
            })?;

        Ok(train)
    }
}

#[derive(Queryable)]
struct DetailedTrainRow {
    distance: i32,
    passenger: bool,
    stop: Stop,
    arrival: StopTime,
    departure: StopTime,
}

impl From<StopTime> for DetailedTrainStopTime {
    fn from(value: StopTime) -> Self {
        Self {
            time: value.time,
            platform: value.platform,
            track: value.track,
        }
    }
}

impl From<DetailedTrainRow> for DetailedTrainStop {
    fn from(value: DetailedTrainRow) -> Self {
        let platform_arr = match (&value.arrival.platform, &value.arrival.track) {
            (Some(pl), Some(tr)) => Some(format!("{pl} / {tr}")),
            (Some(pl), None) => Some(pl.clone()),
            (None, Some(tr)) => Some(format!("??? / {tr}")),
            (None, None) => None,
        };

        let platform_dep = match (&value.departure.platform, &value.departure.track) {
            (Some(pl), Some(tr)) => Some(format!("{pl} / {tr}")),
            (Some(pl), None) => Some(pl.clone()),
            (None, Some(tr)) => Some(format!("??? / {tr}")),
            (None, None) => None,
        };

        let (platform, new_platform) = match (platform_arr, platform_dep) {
            (Some(arr), Some(dep)) if arr == dep => (Some(arr), None),
            (Some(arr), Some(dep)) => (Some(arr), Some(dep)),
            (Some(arr), None) => (Some(arr), None),
            (None, Some(dep)) => (Some(dep), None),
            (None, None) => (None, None),
        };

        DetailedTrainStop {
            id: value.stop.id,
            passenger: value.passenger,
            distance: value.distance,
            name: value.stop.plk_name.unwrap_or(value.stop.kpd_name),
            arrival: DetailedTrainStopTime::from(value.arrival),
            departure: DetailedTrainStopTime::from(value.departure),
            platform,
            new_platform,
        }
    }
}
