mod models;
mod schema;

use std::collections::{HashMap, HashSet};

use diesel::{
    Connection as _, ExpressionMethods, JoinOnDsl as _, NullableExpressionMethods as _,
    QueryDsl as _, RunQueryDsl, SaveChangesDsl, SqliteConnection, TextExpressionMethods, alias,
};

use crate::{
    db::models::{
        NewRoute, NewStopEvent, NewStopTime, NewVehicle, PlkStop, Route, RouteStop, StopEvent,
        StopTime, Train, TrainRef, Vehicle,
    },
    error::{Error, WithError as _, bail, error},
    kpd::{self, Timetables},
    macros::timed,
    plk::MapObject,
};

pub struct Database {
    conn: SqliteConnection,
}

fn split_u64(v: u64) -> (i32, i32) {
    let hi = (v >> 32) as u32;
    let lo = v as u32;

    (hi as i32, lo as i32)
}

impl Database {
    pub fn connect() -> Result<Self, Error> {
        let database_url =
            std::env::var("DATABASE_URL").with_err_msg("DATABASE_URL must be set")?;
        let conn = SqliteConnection::establish(&database_url)
            .with_err_msg("Error connecting to database")?;
        Ok(Self { conn })
    }

    pub fn insert_stops(&mut self, stops: &HashMap<i32, String>) -> Result<(), Error> {
        let existing = schema::stops::table
            .select(schema::stops::id)
            .get_results::<i32>(&mut self.conn)
            .with_err_msg("could not get stops from db")?
            .into_iter()
            .collect::<HashSet<_>>();

        let stops = stops
            .iter()
            .filter(|(id, _stop)| !existing.contains(id))
            .map(|(id, stop)| models::Stop {
                id: *id,
                name: stop.clone(),
                epa: 0,
                hafas: 0,
            })
            .collect::<Vec<_>>();

        diesel::insert_into(schema::stops::table)
            .values(&stops)
            .execute(&mut self.conn)
            .with_err_msg("could not insert stops")?;

        Ok(())
    }

    pub fn insert_stop_times<'a>(
        &mut self,
        stop_times: HashSet<NewStopTime<'a>>,
    ) -> Result<HashMap<NewStopTime<'a>, i32>, Error> {
        let existing = schema::stop_times::table
            .load::<StopTime>(&mut self.conn)
            .with_err_msg("could not get stop times")?;

        let existing_map = existing
            .iter()
            .map(|ev| {
                let id = ev.id;
                (NewStopTime::from(ev), id)
            })
            .collect::<HashMap<_, _>>();

        let (known, missing): (Vec<_>, Vec<_>) = stop_times
            .into_iter()
            .partition(|time| existing_map.contains_key(time));

        let mut result = known
            .into_iter()
            .filter_map(|time| {
                let id = existing_map.get(&time)?;
                Some((time, *id))
            })
            .collect::<HashMap<_, _>>();

        let created = diesel::insert_into(schema::stop_times::table)
            .values(&missing)
            .get_results::<StopTime>(&mut self.conn)
            .with_err_msg("could not insert stop times")?;

        for (time_ref, new_time) in missing.into_iter().zip(created) {
            let id = new_time.id;
            result.insert(time_ref, id);
        }

        Ok(result)
    }

    pub fn insert_stop_events(
        &mut self,
        stop_events: HashSet<NewStopEvent>,
    ) -> Result<HashMap<NewStopEvent, i32>, Error> {
        let existing = schema::stop_events::table
            .load::<StopEvent>(&mut self.conn)
            .with_err_msg("could not get stop events")?;

        let mut existing_map = existing
            .iter()
            .map(|ev| (NewStopEvent::from(ev), ev.id))
            .collect::<HashMap<_, _>>();

        let missing = stop_events
            .into_iter()
            .filter(|ev| !existing_map.contains_key(ev))
            .collect::<Vec<_>>();

        let created = diesel::insert_into(schema::stop_events::table)
            .values(&missing)
            .get_results::<StopEvent>(&mut self.conn)
            .with_err_msg("could not insert stop events")?;

        for ev in created {
            let new_event = NewStopEvent::from(&ev);
            existing_map.insert(new_event, ev.id);
        }

        Ok(existing_map)
    }

    pub fn insert_routes(
        &mut self,
        routes: &HashMap<i32, kpd::Route>,
    ) -> Result<HashMap<i32, i32>, Error> {
        let existing = schema::routes::table
            .load::<models::Route>(&mut self.conn)
            .with_err_msg("could not get routes from db")?;

        let existing_set = existing
            .iter()
            .map(|a| ((a.hash_hi, a.hash_lo), a.id))
            .collect::<HashMap<_, _>>();

        let stop_times = routes
            .values()
            .flat_map(|r| &r.0)
            .flat_map(|ts| vec![&ts.arrival, &ts.departure])
            .map(NewStopTime::from)
            .collect::<HashSet<_>>();

        let stop_times_ids = timed!("insert stop times", self.insert_stop_times(stop_times)?);

        let get_stop_event = |ts: &kpd::TrainStop| {
            let arr = NewStopTime::from(&ts.arrival);
            let Some(arr_idx) = stop_times_ids.get(&arr) else {
                bail!("stop time for arrival not found");
            };

            let dep = NewStopTime::from(&ts.departure);
            let Some(dep_idx) = stop_times_ids.get(&dep) else {
                bail!("stop time for departure not found");
            };

            Ok(NewStopEvent {
                stop_id: ts.id,
                passenger: ts.passenger,
                arrival: *arr_idx,
                departure: *dep_idx,
            })
        };

        let stop_events = routes
            .values()
            .flat_map(|r| &r.0)
            .map(get_stop_event)
            .collect::<Result<HashSet<_>, Error>>()?;

        let stop_event_ids = timed!("insert stop events", {
            self.insert_stop_events(stop_events)?
        });

        let mut result = HashMap::new();

        let new_routes = routes
            .iter()
            .filter(|(local_id, route)| {
                let hash = split_u64(route.get_hash());
                if let Some(db_id) = existing_set.get(&hash) {
                    result.insert(**local_id, *db_id);
                    return false;
                }
                true
            })
            .map(|(local_id, route)| -> Result<_, Error> {
                let hash = split_u64(route.get_hash());
                let (hash_hi, hash_lo) = hash;
                let new_route = NewRoute { hash_hi, hash_lo };
                let stops = route
                    .0
                    .iter()
                    .enumerate()
                    .map(|(route_lp, stop)| {
                        let event = get_stop_event(stop)?;
                        let Some(id) = stop_event_ids.get(&event) else {
                            bail!("stop event not found");
                        };

                        Ok(RouteStop {
                            route_id: -1,
                            route_lp: route_lp as i32,
                            stop_event: *id,
                            distance: stop.distance,
                        })
                    })
                    .collect::<Result<Vec<RouteStop>, Error>>()?;

                Ok((*local_id, new_route, stops))
            })
            .collect::<Result<Vec<_>, _>>()?;

        let (new_routes, stops): (Vec<_>, Vec<_>) = new_routes
            .into_iter()
            .map(|(local_id, new_route, stops)| (new_route, (local_id, stops)))
            .unzip();

        let created = timed!("insert routes", {
            diesel::insert_into(schema::routes::table)
                .values(&new_routes)
                .get_results::<Route>(&mut self.conn)
                .with_err_msg("could not insert routes")?
        });

        let stops = created
            .into_iter()
            .zip(stops)
            .flat_map(|(route, (local_id, mut stops))| {
                result.insert(local_id, route.id);

                for stop in &mut stops {
                    stop.route_id = route.id;
                }
                stops
            })
            .collect::<Vec<_>>();

        timed!("insert route stops", {
            diesel::insert_into(schema::route_stops::table)
                .values(&stops)
                .execute(&mut self.conn)
                .with_err_msg("oops!")?;
        });

        Ok(result)
    }

    pub fn insert_trains(
        &mut self,
        tts: &Timetables,
        routes: &HashMap<i32, i32>,
    ) -> Result<(), Error> {
        let existing_trains = schema::trains::table
            .load::<Train>(&mut self.conn)
            .with_err_msg("could not get trains")?
            .into_iter()
            .map(|train| (train.id.clone(), train))
            .collect::<HashMap<_, _>>();

        let mut insert = vec![];
        let mut vehicles_update = HashMap::new();
        let mut vehicles_insert = vec![];
        let mut update = vec![];

        let total: usize = tts.dates.values().map(|tt| tt.trains.len()).sum();

        for (date, tt) in &tts.dates {
            for train in tt.trains.values() {
                let id = format!("{date}/{}", train.id);

                let Some(route_id) = &train.route else {
                    bail!("train without a route: {id}");
                };
                let Some(route_id) = routes.get(route_id) else {
                    bail!("route was not inserted? {route_id}");
                };

                let db_train = TrainRef {
                    id: id.clone(),
                    date,
                    number: &train.id,
                    comm: &train.comm,
                    name: &train.name,
                    category: &train.category,
                    route: *route_id,
                };
                let new_vehicles = train
                    .vehicles
                    .iter()
                    .map(|v| NewVehicle {
                        train: id.clone(),
                        class: &v.class,
                        start: v.from as i32,
                        end: v.to as i32,
                    })
                    .collect::<Vec<_>>();

                if let Some(existing) = existing_trains.get(&id) {
                    if db_train != existing {
                        update.push(db_train);
                    }

                    let existing_vehicles = self.get_vehicles(&id)?;
                    if new_vehicles != existing_vehicles {
                        vehicles_update.insert(id.clone(), new_vehicles);
                    }

                    continue;
                }

                insert.push(db_train);
                vehicles_insert.extend(new_vehicles);
            }
        }

        eprintln!("trains with data updates: {} / {total}", update.len());
        timed!("update trains", {
            for train in update {
                diesel::update(schema::trains::table)
                    .filter(schema::trains::id.eq(&train.id))
                    .set(&train)
                    .execute(&mut self.conn)
                    .with_err_msg("could not update train")?;
            }
        });

        eprintln!(
            "trains with vehicles updates: {} / {total}",
            vehicles_update.len()
        );
        timed!("re-insert vehicles", {
            for (train, vehicles) in vehicles_update {
                diesel::delete(schema::vehicles::table)
                    .filter(schema::vehicles::train.eq(&train))
                    .execute(&mut self.conn)
                    .with_err(|| error!("could not remove vehicles of train {train}"))?;
                diesel::insert_into(schema::vehicles::table)
                    .values(&vehicles)
                    .execute(&mut self.conn)
                    .with_err_msg("could not insert vehicles")?;
            }
        });

        eprintln!("new trains: {} / {total}", insert.len());
        timed!("insert trains", {
            diesel::insert_into(schema::trains::table)
                .values(&insert)
                .execute(&mut self.conn)
                .with_err_msg("could not insert trains")?;
        });
        timed!("insert vehicles", {
            diesel::insert_into(schema::vehicles::table)
                .values(&vehicles_insert)
                .execute(&mut self.conn)
                .with_err_msg("could not insert trains")?;
        });

        Ok(())
    }

    pub fn insert_kpd(&mut self, tts: &Timetables) -> Result<(), Error> {
        timed!("insert stops", self.insert_stops(&tts.stops)?);
        let routes = self.insert_routes(&tts.routes)?;
        self.insert_trains(tts, &routes)?;

        Ok(())
    }

    pub fn insert_plk_stops(&mut self, stops: HashMap<u32, MapObject>) -> Result<(), Error> {
        let mut existing = schema::plk_stations::table
            .load::<PlkStop>(&mut self.conn)
            .with_err_msg("could not get plk stations")?
            .into_iter()
            .map(|stop| (stop.id, stop))
            .collect::<HashMap<_, _>>();

        let mut insert = vec![];
        let mut update = vec![];

        for stop in stops.into_values() {
            let id = stop.object_id as i32;
            if let Some(mut existing) = existing.remove(&id) {
                if existing.name != stop.name {
                    existing.name = stop.name;
                    update.push(existing);
                }
            } else {
                insert.push(PlkStop {
                    id,
                    name: stop.name,
                });
            }
        }

        if !update.is_empty() {
            timed!("update plk stops", {
                for stop in update {
                    stop.save_changes::<PlkStop>(&mut self.conn)
                        .with_err_msg("could not update stop name")?;
                }
            });
        }

        if !insert.is_empty() {
            timed!("insert new plk stops", {
                diesel::insert_into(schema::plk_stations::table)
                    .values(&insert)
                    .execute(&mut self.conn)
                    .with_err_msg("could not insert plk stations")?;
            });
        }

        Ok(())
    }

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
                stops::name.nullable(),
            ))
            .get_results::<RouteSelector>(&mut self.conn)
            .with_err_msg("could not make database query")?;

        let route = route
            .into_iter()
            .map(RouteItem::try_from)
            .collect::<Result<Vec<_>, Error>>()?;

        Ok(route)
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

type RouteSelector = (
    (i32, i32),
    Option<(i32, bool)>,
    Option<(String, Option<String>, Option<String>)>,
    Option<(String, Option<String>, Option<String>)>,
    Option<String>,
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
        Ok(Self {
            lp: value.0.0,
            distance: value.0.1,
            stop_id: stop.0,
            passenger: stop.1,
            arrival: value.2.with_err_msg("could not find arrival")?,
            departure: value.3.with_err_msg("could not find departure")?,
            stop_name: value
                .4
                .with_err(|| error!("could not find stop name for id {}", stop.0))?,
        })
    }
}
