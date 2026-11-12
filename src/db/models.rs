use diesel::prelude::*;

use crate::kpd;

#[derive(Insertable, Queryable, Selectable, Debug)]
#[diesel(table_name = crate::db::schema::routes)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Route {
    pub id: i32,
    pub hash_lo: i32,
    pub hash_hi: i32,
}

impl PartialEq<NewRoute> for Route {
    fn eq(&self, other: &NewRoute) -> bool {
        self.hash_hi == other.hash_hi && self.hash_lo == other.hash_lo
    }
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::routes)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewRoute {
    pub hash_lo: i32,
    pub hash_hi: i32,
}

#[derive(Insertable, Queryable, Selectable)]
#[diesel(table_name = crate::db::schema::stop_events)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(StopTime, foreign_key = arrival))]
#[diesel(belongs_to(StopTime, foreign_key = departure))]
pub struct StopEvent {
    pub id: i32,
    pub stop_id: i32,
    pub passenger: bool,
    pub arrival: i32,
    pub departure: i32,
}

#[derive(Insertable, Queryable, Selectable, Hash, PartialEq, Eq)]
#[diesel(table_name = crate::db::schema::stop_events)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewStopEvent {
    pub stop_id: i32,
    pub passenger: bool,
    pub arrival: i32,
    pub departure: i32,
}

impl From<&StopEvent> for NewStopEvent {
    fn from(value: &StopEvent) -> Self {
        Self {
            stop_id: value.stop_id,
            passenger: value.passenger,
            arrival: value.arrival,
            departure: value.departure,
        }
    }
}

#[derive(Insertable, Queryable, Selectable, AsChangeset, Identifiable, Debug)]
#[diesel(table_name = crate::db::schema::stops)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Stop {
    pub id: i32,
    pub epa: i32,
    pub hafas: i32,
    pub kpd_name: String,
    pub plk_name: Option<String>,
}

#[derive(Insertable, AsChangeset, Identifiable, Debug)]
#[diesel(table_name = crate::db::schema::stops)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewStop {
    pub id: i32,
    pub epa: Option<i32>,
    pub hafas: Option<i32>,
    pub kpd_name: String,
}

/// this is stupid
fn cmp_ids(a: Option<i32>, b: i32) -> bool {
    if let Some(a) = a { a == b } else { b == 0 }
}

impl PartialEq<&Stop> for NewStop {
    fn eq(&self, other: &&Stop) -> bool {
        self.id == other.id
            && cmp_ids(self.epa, other.epa)
            && cmp_ids(self.hafas, other.hafas)
            && self.kpd_name == other.kpd_name
    }
}

#[derive(Insertable, Queryable, Selectable)]
#[diesel(table_name = crate::db::schema::route_stops)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Route))]
#[diesel(belongs_to(StopEvent, foreign_key = stop_event))]
pub struct RouteStop {
    pub route_id: i32,
    pub route_lp: i32,
    pub distance: i32,
    pub stop_event: i32,
}

#[derive(Insertable, Hash, PartialEq, Eq, Clone, Copy, Debug)]
#[diesel(table_name = crate::db::schema::stop_times)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewStopTime<'a> {
    pub time: &'a str,
    pub platform: Option<&'a str>,
    pub track: Option<&'a str>,
}

impl<'a> From<&'a StopTime> for NewStopTime<'a> {
    fn from(value: &'a StopTime) -> Self {
        Self {
            time: &value.time,
            platform: value.platform.as_deref(),
            track: value.track.as_deref(),
        }
    }
}

impl<'a> From<&'a kpd::Event> for NewStopTime<'a> {
    fn from(value: &'a kpd::Event) -> Self {
        Self {
            time: &value.time,
            platform: value.platform.as_deref(),
            track: value.track.as_deref(),
        }
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::db::schema::stop_times)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct StopTime {
    pub id: i32,

    pub time: String,
    pub platform: Option<String>,
    pub track: Option<String>,
}

#[derive(Insertable, AsChangeset, PartialEq, Eq, Debug)]
#[diesel(table_name = crate::db::schema::trains)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(treat_none_as_default_value = false)]
pub struct TrainRef<'a> {
    pub id: String,
    pub date: &'a str,
    pub number: &'a str,
    pub comm: &'a str,
    pub name: &'a str,
    pub category: &'a str,
    pub route: i32,
}

#[derive(Insertable, Queryable, Selectable, Identifiable, AsChangeset, PartialEq, Eq, Debug)]
#[diesel(table_name = crate::db::schema::trains)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Train {
    pub id: String,
    pub date: String,
    pub number: String,
    pub comm: String,
    pub name: String,
    pub category: String,
    pub route: i32,
}

impl PartialEq<&Train> for TrainRef<'_> {
    fn eq(&self, other: &&Train) -> bool {
        self.id == other.id
            && self.date == other.date
            && self.number == other.number
            && self.comm == other.comm
            && self.name == other.name
            && self.category == other.category
            && self.route == other.route
    }
}

#[derive(Insertable, Queryable, Selectable, Debug)]
#[diesel(table_name = crate::db::schema::vehicles)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Vehicle {
    pub rowid: i32,
    pub train: String,
    pub class: String,
    pub start: i32,
    pub end: i32,
}

#[derive(Insertable, Debug)]
#[diesel(table_name = crate::db::schema::vehicles)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewVehicle<'a> {
    pub train: String,
    pub class: &'a str,
    pub start: i32,
    pub end: i32,
}

impl PartialEq<Vehicle> for NewVehicle<'_> {
    fn eq(&self, other: &Vehicle) -> bool {
        self.train == other.train
            && self.class == other.class
            && self.start == other.start
            && self.end == other.end
    }
}
