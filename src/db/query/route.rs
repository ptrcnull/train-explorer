use diesel::{
    ExpressionMethods as _, JoinOnDsl as _, NullableExpressionMethods as _, QueryDsl as _,
    RunQueryDsl, alias,
};

use crate::error::{Error, WithError as _, error};

use super::{Database, schema};

impl Database {
    pub fn get_route(&mut self, route_id: i32) -> Result<Vec<RouteItem>, Error> {
        use schema::{route_stops, stop_events, stop_times, stops};

        let (arrival, departure) = alias!(stop_times as arrival, stop_times as departure);

        let arr_id = arrival.field(stop_times::id);
        let dep_id = departure.field(stop_times::id);

        let route: Vec<RouteSelector> = route_stops::table
            .filter(route_stops::route_id.eq(route_id))
            .left_join(stop_events::table.on(stop_events::id.eq(route_stops::stop_event)))
            .left_join(arrival.on(arr_id.eq(stop_events::arrival)))
            .left_join(departure.on(dep_id.eq(stop_events::departure)))
            .left_join(stops::table.on(stops::id.eq(stop_events::stop_id)))
            .select((
                (route_stops::route_lp, route_stops::distance),
                (stop_events::stop_id, stop_events::passenger).nullable(),
                arrival
                    .fields((stop_times::time, stop_times::platform, stop_times::track))
                    .nullable(),
                departure
                    .fields((stop_times::time, stop_times::platform, stop_times::track))
                    .nullable(),
                (stops::kpd_name, stops::plk_name).nullable(),
            ))
            .get_results::<RouteSelector>(&mut self.conn)
            .with_err_msg("could not make database query")?;

        let route = route
            .into_iter()
            .map(RouteItem::try_from)
            .collect::<Result<Vec<_>, Error>>()?;

        Ok(route)
    }
}

type RouteSelector = (
    (i32, i32),
    Option<(i32, bool)>,
    Option<(String, Option<String>, Option<String>)>,
    Option<(String, Option<String>, Option<String>)>,
    Option<(String, Option<String>)>,
);

#[derive(Debug)]
pub struct RouteItem {
    pub lp: i32,
    pub distance: i32,
    pub passenger: bool,
    pub stop_id: i32,
    pub arrival: (String, Option<String>, Option<String>),
    pub departure: (String, Option<String>, Option<String>),
    pub stop_name: String,
}

impl TryFrom<RouteSelector> for RouteItem {
    type Error = Error;

    fn try_from(value: RouteSelector) -> Result<Self, Self::Error> {
        let stop = value.1.with_err_msg("could not find stop id")?;
        let stop_names = value
            .4
            .with_err(|| error!("could not find stop name for id {}", stop.0))?;
        let stop_name = stop_names.1.unwrap_or(stop_names.0);

        Ok(Self {
            lp: value.0.0,
            distance: value.0.1,
            stop_id: stop.0,
            passenger: stop.1,
            arrival: value.2.with_err_msg("could not find arrival")?,
            departure: value.3.with_err_msg("could not find departure")?,
            stop_name,
        })
    }
}
