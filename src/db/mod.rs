use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use diesel::{
    ExpressionMethods, RunQueryDsl, SaveChangesDsl, SqliteConnection,
    connection::SimpleConnection as _,
    r2d2::{ConnectionManager, Pool, PooledConnection},
    upsert::excluded,
};

use crate::{
    error::{Error, WithError as _, bail, error},
    kpd::{self, Timetables},
    macros::timed,
    plk::MapObject,
};

mod migrate;
mod schema;

mod kpd_date;
mod route;
mod stop;
mod stop_event;
mod stop_time;
mod train;
mod vehicle;

pub use route::models::{NewRoute, Route, RouteStop};
pub use route::query::RouteItem;
pub use stop::models::Stop;
pub use stop_event::models::{NewStopEvent, StopEvent};
pub use stop_time::models::{NewStopTime, StopTime};
pub use train::models::{Train, TrainRef};
pub use vehicle::models::{NewVehicle, Vehicle};

pub struct Database {
    pool: Pool<ConnectionManager<SqliteConnection>>,
}

fn split_u64(v: u64) -> (i32, i32) {
    let hi = (v >> 32) as u32;
    let lo = v as u32;

    (hi as i32, lo as i32)
}

#[derive(Debug)]
pub struct ConnectionOptions {
    pub enable_wal: bool,
    pub enable_foreign_keys: bool,
    pub busy_timeout: Option<Duration>,
}

impl diesel::r2d2::CustomizeConnection<SqliteConnection, diesel::r2d2::Error>
    for ConnectionOptions
{
    fn on_acquire(&self, conn: &mut SqliteConnection) -> Result<(), diesel::r2d2::Error> {
        (|| {
            if self.enable_wal {
                conn.batch_execute("PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;")?;
            }
            if self.enable_foreign_keys {
                conn.batch_execute("PRAGMA foreign_keys = ON;")?;
            }
            if let Some(d) = self.busy_timeout {
                conn.batch_execute(&format!("PRAGMA busy_timeout = {};", d.as_millis()))?;
            }
            Ok(())
        })()
        .map_err(diesel::r2d2::Error::QueryError)
    }
}

impl Database {
    pub fn connect() -> Result<Self, Error> {
        let database_url =
            std::env::var("DATABASE_URL").with_err_msg("DATABASE_URL must be set")?;

        let pool = Pool::builder()
            .max_size(16)
            .connection_customizer(Box::new(ConnectionOptions {
                enable_wal: true,
                enable_foreign_keys: true,
                busy_timeout: Some(Duration::from_secs(30)),
            }))
            .build(ConnectionManager::<SqliteConnection>::new(&database_url))
            .with_err_msg("meow")?;

        let mut db = Self { pool };

        db.run_migrations()?;

        Ok(db)
    }

    pub fn conn(&self) -> Result<PooledConnection<ConnectionManager<SqliteConnection>>, Error> {
        self.pool.get().with_err_msg("get DB connection from pool")
    }

    pub fn insert_stops(&mut self, stops: &HashMap<i32, kpd::Stop>) -> Result<(), Error> {
        let existing = schema::stops::table
            .load::<Stop>(&mut self.conn()?)
            .with_err_msg("could not get stops from db")?
            .into_iter()
            .map(|stop| (stop.id, stop))
            .collect::<HashMap<_, _>>();

        let mut insert = vec![];
        let mut update = vec![];

        for (id, stop) in stops {
            let new_stop = Stop {
                id: *id,
                epa: stop.epa,
                hafas: stop.hafas,
                kpd_name: stop.name.clone(),
                plk_name: None,
            };

            if let Some(stop) = existing.get(id) {
                if &new_stop != stop {
                    update.push(new_stop);
                }
            } else {
                insert.push(new_stop);
            }
        }

        eprintln!(
            "stops: {} new / {} changed / {} total",
            insert.len(),
            update.len(),
            stops.len()
        );

        if !update.is_empty() {
            timed!("  update stops", {
                self.save_stops(update)?;
            });
        }

        if !insert.is_empty() {
            timed!("  insert stops", {
                self.save_stops(insert)?;
            });
        }

        Ok(())
    }

    pub fn insert_stop_times<'a>(
        &self,
        stop_times: HashSet<NewStopTime<'a>>,
    ) -> Result<HashMap<NewStopTime<'a>, i32>, Error> {
        let existing = schema::stop_times::table
            .load::<StopTime>(&mut self.conn()?)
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
            .get_results::<StopTime>(&mut *self.conn()?)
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
            .load::<StopEvent>(&mut self.conn()?)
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
            .get_results::<StopEvent>(&mut *self.conn()?)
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
            .load::<Route>(&mut self.conn()?)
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

                let last_stop = route.0.len() as i32;
                let first_passenger_stop = route
                    .0
                    .iter()
                    .position(|stop| stop.passenger)
                    .unwrap_or_default() as i32;
                let last_passenger_stop = route
                    .0
                    .iter()
                    .enumerate()
                    .filter_map(|(i, stop)| if stop.passenger { Some(i) } else { None })
                    .next_back()
                    .unwrap_or_default() as i32;

                let new_route = NewRoute {
                    hash_hi,
                    hash_lo,
                    last_stop,
                    first_passenger_stop,
                    last_passenger_stop,
                };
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
                .get_results::<Route>(&mut *self.conn()?)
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
                .execute(&mut self.conn()?)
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
            .load::<Train>(&mut self.conn()?)
            .with_err_msg("could not get trains")?
            .into_iter()
            .map(|train| (train.id.clone(), train))
            .collect::<HashMap<_, _>>();

        let mut insert = vec![];
        let mut vehicles_update = HashMap::new();
        let mut vehicles_insert = vec![];
        let mut update = vec![];
        let mut remove = vec![];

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

                let existing_vehicles = self.get_vehicles(&id)?;
                if existing_vehicles.is_empty() {
                    vehicles_insert.extend(new_vehicles);
                } else if new_vehicles != existing_vehicles {
                    vehicles_update.insert(id.clone(), new_vehicles);
                }
            }

            let missing_ids = existing_trains
                .iter()
                .filter(|(id, _train)| id.starts_with(date))
                .filter(|(_id, train)| !tt.trains.contains_key(&train.number))
                .map(|(id, _train)| id)
                .collect::<Vec<_>>();
            remove.extend(missing_ids);
        }

        eprintln!(
            "trains: {} new / {} updated (data) / {} updated (vehicles) / {} removed / {total} total",
            insert.len(),
            update.len(),
            vehicles_update.len(),
            remove.len(),
        );

        if !remove.is_empty() {
            timed!("  remove trains", {
                diesel::delete(schema::trains::table)
                    .filter(schema::trains::id.eq_any(&remove))
                    .execute(&mut self.conn()?)
                    .with_err_msg("could not remove trains")?;

                diesel::delete(schema::vehicles::table)
                    .filter(schema::vehicles::train.eq_any(&remove))
                    .execute(&mut self.conn()?)
                    .with_err_msg("could not remove vehicles")?;
            });
        }

        if !update.is_empty() {
            use schema::trains::*;

            timed!("  update trains", {
                for chunk in update.chunks(10_000) {
                    diesel::insert_into(schema::trains::table)
                        .values(chunk)
                        .on_conflict(schema::trains::id)
                        .do_update()
                        .set((
                            date.eq(excluded(date)),
                            number.eq(excluded(number)),
                            comm.eq(excluded(comm)),
                            name.eq(excluded(name)),
                            category.eq(excluded(category)),
                            route.eq(excluded(route)),
                        ))
                        .execute(&mut self.conn()?)
                        .with_err_msg("could not update trains")?;
                }
            });
        }

        if !vehicles_update.is_empty() {
            timed!("  remove stale vehicles", {
                let trains = vehicles_update.keys().collect::<Vec<_>>();

                diesel::delete(schema::vehicles::table)
                    .filter(schema::vehicles::train.eq_any(&trains))
                    .execute(&mut self.conn()?)
                    .with_err(|| error!("could not remove vehicles"))?;
            });

            timed!("  re-insert updated vehicles", {
                let vehicles = vehicles_update.values().flatten().collect::<Vec<_>>();

                diesel::insert_into(schema::vehicles::table)
                    .values(vehicles)
                    .execute(&mut self.conn()?)
                    .with_err_msg("could not insert vehicles")?;
            });
        }

        if !insert.is_empty() {
            use schema::trains::*;
            timed!("  insert trains", {
                diesel::insert_into(schema::trains::table)
                    .values(&insert)
                    .on_conflict(schema::trains::id)
                    .do_update()
                    .set((
                        date.eq(excluded(date)),
                        number.eq(excluded(number)),
                        comm.eq(excluded(comm)),
                        name.eq(excluded(name)),
                        category.eq(excluded(category)),
                        route.eq(excluded(route)),
                    ))
                    .execute(&mut self.conn()?)
                    .with_err_msg("could not insert trains")?;
            });
        }

        if !vehicles_insert.is_empty() {
            timed!("  insert vehicles", {
                diesel::insert_into(schema::vehicles::table)
                    .values(&vehicles_insert)
                    .execute(&mut self.conn()?)
                    .with_err_msg("could not insert vehicles")?;
            });
        }

        Ok(())
    }

    pub fn insert_kpd(&mut self, tts: &Timetables) -> Result<(), Error> {
        self.insert_stops(&tts.stops)?;
        let routes = self.insert_routes(&tts.routes)?;
        self.insert_trains(tts, &routes)?;

        Ok(())
    }

    pub fn insert_plk_stops(&mut self, stops: HashMap<u32, MapObject>) -> Result<(), Error> {
        let mut existing = schema::stops::table
            .load::<Stop>(&mut self.conn()?)
            .with_err_msg("could not get stops")?
            .into_iter()
            .map(|stop| (stop.id, stop))
            .collect::<HashMap<_, _>>();

        let mut update = vec![];

        for stop in stops.into_values() {
            let id = stop.object_id as i32;
            let name = Some(stop.name);

            if let Some(mut existing) = existing.remove(&id)
                && existing.plk_name != name
            {
                existing.plk_name = name;
                update.push(existing);
            }
        }

        if !update.is_empty() {
            timed!("update plk stops", {
                for stop in update {
                    stop.save_changes::<Stop>(&mut self.conn()?)
                        .with_err_msg("could not update stop plk name")?;
                }
            });
        }

        Ok(())
    }
}
